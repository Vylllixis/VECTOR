#![windows_subsystem = "windows"]
#![deny(clippy::undocumented_unsafe_blocks)]
//! Application de bureau : relie l'interface au moteur. Aucune logique de calcul ici.
mod commands;
mod mini;
mod theme;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::Thread;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use vector_core::Profile;
use vector_engine::arret;
use vector_engine::maj::{self, Release, Source};
use vector_engine::masquage::{Hiding, Masked};
use vector_engine::reprise::take_over;
use vector_engine::store::Store;
use vector_engine::win::{
    error_box, running_executables, session_on_screen, MessageThread, SingleInstance, ThisPc,
    WINDOW_CLASS,
};
use vector_engine::{engine::Mode, vigem::Vigem, xinput::XInput, Engine};

type DraftWriter = Box<dyn Fn(Option<&Profile>) -> Result<(), String> + Send>;

/// Dernier brouillon valide, et l'état de sa copie de secours.
#[derive(Default)]
pub struct Draft {
    profile: Option<Profile>,
    /// La copie sur disque n'est plus à jour.
    pending: bool,
    /// Échecs d'écriture de suite.
    failed: u32,
}

/// Mise à jour trouvée, puis en cours de téléchargement.
pub struct Update {
    /// Absent pendant un essai, qui ne se connecte à rien sauf à son propre serveur local.
    pub source: Option<Source>,
    pub dir: PathBuf,
    pub found: Mutex<Option<Release>>,
    pub running: AtomicBool,
    pub cancelled: AtomicBool,
}

pub struct App {
    pub hiding: Arc<Hiding>,
    pub engine: Engine,
    pub store: Mutex<Store>,
    pub messages: MessageThread,
    /// Un brouillon non enregistré bloque le changement automatique de profil.
    pub dirty: AtomicBool,
    pub draft: Mutex<Draft>,
    /// Écriture de la copie de secours. Ce verrou se prend avant celui du brouillon.
    pub copy: Mutex<DraftWriter>,
    /// Confirmation de fermeture en attente : une seconde demande ferme sans condition.
    pub closing: AtomicBool,
    pub update: Update,
    /// Dernier contrôle de la manette virtuelle, pour le diagnostic.
    pub echo: Mutex<Option<commands::EchoNote>>,
    /// Fil d'arrière-plan, réveillé quand la copie de secours ne doit plus exister.
    worker: Arc<OnceLock<Thread>>,
    /// Échange de profils demandé par Ctrl+Alt+F11, fait par ce fil : celui des messages n'attend jamais le disque.
    swap: Arc<AtomicBool>,
}
impl App {
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn draft(&self) -> MutexGuard<'_, Draft> {
        self.draft.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn current_draft(&self) -> Option<Profile> {
        self.draft().profile.clone()
    }
    pub fn set_draft(&self, p: Option<Profile>) {
        let mut d = self.draft();
        if d.profile != p {
            // Un brouillon abandonné reviendrait après un arrêt brutal : sa copie n'attend pas deux secondes.
            let gone = p.is_none();
            d.profile = p;
            d.pending = true;
            if let Some(t) = self.worker.get().filter(|_| gone) {
                t.unpark();
            }
        }
    }
    /// Plus rien à enregistrer.
    pub fn clean(&self) {
        self.dirty.store(false, Ordering::Relaxed);
        self.set_draft(None);
    }
    /// Met la copie de secours à jour si besoin. Appelé toutes les deux secondes, jamais par le moteur.
    fn flush_draft(&self) {
        // Une écriture à la fois : la dernière porte toujours le dernier état.
        let write = self.copy.lock().unwrap_or_else(|e| e.into_inner());
        let p = {
            let mut d = self.draft();
            if !std::mem::take(&mut d.pending) {
                return;
            }
            d.profile.clone()
        };
        let r = write(p.as_ref());
        let failed = {
            let mut d = self.draft();
            d.pending |= r.is_err(); // nouvel essai au passage suivant
            d.failed = if r.is_err() { d.failed + 1 } else { 0 };
            d.failed
        };
        let Err(e) = r else { return };
        // Trois échecs de suite, soit quelques secondes : ce n'est plus un blocage passager.
        if failed == 3 && p.is_some() {
            self.engine.notify("warn", format!("Vos réglages non enregistrés ne sont plus protégés contre un arrêt brutal. Enregistrez votre profil. {e}"));
        }
        if failed == 1 {
            self.store()
                .log(&format!("copie de secours impossible : {e}"));
        }
    }
}

/// %LOCALAPPDATA%\VECTOR, ou le dossier d'essai imposé par `VECTOR_DATA`. Jamais à côté de l'exécutable :
/// une mise à jour ou une désinstallation ne doit pas pouvoir toucher aux données.
fn open_store() -> Result<(Store, PathBuf), String> {
    let forced = std::env::var_os("VECTOR_DATA").map(PathBuf::from);
    let trial = forced.is_some();
    let dir = forced
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("VECTOR")))
        .ok_or("Aucun dossier de données disponible.")?;
    // Avant la 0.3.0, un dossier `data` voisin de l'exécutable contenait les données.
    let old = std::env::current_exe()
        .ok()
        .filter(|_| !trial)
        .and_then(|p| Some(p.parent()?.join("data")));
    let taken = old.map_or_else(Vec::new, |o| take_over(&o, &dir));
    let mut store = Store::open(&dir)?;
    store.warnings.extend(taken);
    Ok((store, dir))
}

/// WebView2 contacte Microsoft de lui-même. L'affichage n'a besoin d'aucun réseau : ces services sont coupés
/// et toute résolution de nom échoue. Les trois premières fonctions sont celles que wry désactive par
/// défaut, valeur que cet appel remplace ; les suivantes chargent le compte Microsoft (OneAuth) quelques
/// secondes après la réduction de la fenêtre et ouvraient une connexion.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,\
    msLazyLoadOneAuthInWebView,msLoadOneAuthInBackground,msOneAuthWAM,msForceOneAuthWAM,\
    msSingleSignOnOSForPrimaryAccountIsShared \
    --disable-background-networking --disable-component-update --disable-domain-reliability \
    --disable-sync --no-pings --host-resolver-rules=\"MAP * ~NOTFOUND\"";

const STUCK: &str = "Votre manette est encore cachée aux jeux : HidHide est occupé. Fermez « HidHide Configuration Client » : VECTOR la rendra aussitôt.";

/// Ctrl+Alt+F11 : le profil B devient actif et l'actif devient B. En jeu, seule la vibration confirme.
fn swap_profiles(handle: &tauri::AppHandle, app: &App) {
    match commands::swap_if_clean(app) {
        Ok(name) => {
            // Une manette sans vibration n'empêche rien.
            let _ = app.engine.vibrate(0.5, 0.5, 150);
            app.engine.notify(
                "ok", // une confirmation remplace la précédente : les échanges répétés ne s'empilent pas
                format!("Profil actif : « {name} ». Ctrl+Alt+F11 pour revenir au précédent."),
            );
            let _ = handle.emit("profile-changed", ());
        }
        Err(e) => app
            .engine
            .notify("warn", format!("Ctrl+Alt+F11 : profil inchangé. {e}")),
    }
}

/// Toutes les deux secondes : copie de secours du brouillon, puis profils associés à un programme.
fn background(handle: &tauri::AppHandle, last: &mut Option<(String, String)>, seen: &mut u64) {
    let app = handle.state::<Arc<App>>();
    let _ = app.worker.set(std::thread::current());
    let mut stuck = false;
    loop {
        std::thread::park_timeout(Duration::from_secs(2));
        if app.swap.swap(false, Ordering::Acquire) {
            swap_profiles(handle, &app);
        }
        app.flush_draft();
        // HidHide était occupé à l'arrêt de la sortie : la manette est rendue dès que possible.
        let given = app.hiding.repair();
        if !given && !stuck {
            app.engine.notify("warn", STUCK);
        }
        stuck = !given;
        if app.engine.mode() == Mode::Output && !session_on_screen() {
            app.engine.session_away();
        }
        for w in std::mem::take(&mut app.store().warnings) {
            app.engine.notify("warn", w);
        }
        // Une sortie coupée sans que la personne l'ait demandé se retrouve dans le journal, s'il est actif.
        for n in app.engine.notices(*seen) {
            *seen = n.id;
            if n.stopped {
                app.store().log(&format!("sortie coupée : {}", n.text));
            }
        }
        let (on, rules) = {
            let s = app.store();
            (s.settings.auto_profiles, s.settings.rules.clone())
        };
        if !on || rules.is_empty() {
            *last = None;
            continue;
        }
        let running = running_executables();
        let hit = rules
            .into_iter()
            .find(|r| running.contains(&r.exe.to_lowercase()))
            .map(|r| (r.exe, r.profile));
        // Agir seulement au lancement du programme : un choix manuel ultérieur est respecté.
        if hit == *last {
            continue;
        }
        // Noté avant d'agir : même après une erreur interne, la règle n'est pas rejouée.
        last.clone_from(&hit);
        if let Some((exe, id)) = &hit {
            let done = commands::activate_if_clean(&app, id);
            if let Ok(false) = done {
                // Pas de changement différé : il surprendrait en pleine partie, juste après un enregistrement.
                app.engine.notify("warn", format!("{exe} détecté : profil inchangé, car des réglages ne sont pas enregistrés. Choisissez son profil en haut de la fenêtre si besoin."));
            }
            match done {
                Ok(false) => {}
                Ok(true) => {
                    // Sans ce rappel, on croirait ses réglages actifs en jeu.
                    let idle = if app.engine.mode() == Mode::Output {
                        ""
                    } else {
                        " La sortie est inactive : le jeu ne reçoit pas ces réglages."
                    };
                    app.engine.notify(
                        "info",
                        format!("{exe} détecté : profil associé activé.{idle}"),
                    );
                    let _ = handle.emit("profile-changed", id);
                }
                Err(e) => app.engine.notify(
                    "error",
                    format!("{exe} détecté, mais son profil n’a pas pu être activé. {e}"),
                ),
            }
        }
    }
}

/// Aucune interface possible : le moteur est arrêté proprement et la cause est expliquée.
fn no_window(app: &App, trial: bool, e: &dyn std::fmt::Display) -> ! {
    app.engine.shutdown();
    if !trial {
        error_box(TITLE, &format!("VECTOR ne peut pas afficher sa fenêtre.\n\nVérifiez que « Microsoft Edge WebView2 Runtime » est présent dans les applications installées. S’il manque, relancez l’installateur de VECTOR en étant connecté à Internet. Vérifiez aussi qu’il reste de la place sur le disque et que le dossier %LOCALAPPDATA%\\VECTOR est accessible, puis relancez VECTOR.\n\nDétail : {e}"));
    }
    eprintln!("Interface indisponible : {e}");
    std::process::exit(2);
}

const TITLE: &str = "VECTOR";

fn main() {
    // Un dossier de données imposé désigne un essai : il ne doit ni bloquer ni réveiller le VECTOR
    // que l'utilisateur a ouvert.
    let trial = std::env::var_os("VECTOR_DATA").is_some();
    let Some(_instance) = SingleInstance::acquire(TITLE, trial) else {
        return;
    };
    let (mut store, dir) = match open_store() {
        Ok(v) => v,
        Err(e) => {
            // Sans interface ni console, seule une boîte Windows peut expliquer l'échec.
            if !trial {
                error_box(TITLE, &format!("VECTOR ne peut pas démarrer.\n\n{e}"));
            }
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    if arret::take(&dir) {
        store.warnings.push("VECTOR a rencontré une erreur interne lors de sa dernière utilisation. Si cela se répète, page Diagnostic : Exporter, puis Le signaler.".into());
    }
    arret::watch(&dir, env!("CARGO_PKG_VERSION"));
    let hiding = Arc::new(Hiding::new(
        dir.join("masquage.json"),
        store.settings.hide_pad,
        Box::new(ThisPc { trial }),
    ));
    hiding.repair();
    let look = store.settings.theme.clone();
    let output = Masked {
        inner: Vigem::default(),
        hiding: hiding.clone(),
    };
    let engine = Engine::start(
        Box::new(XInput),
        Box::new(output),
        store.active(),
        store.settings.rate_hz,
    );
    let _ = engine.set_rumble(store.settings.rumble);
    let kept = store.take_draft();
    for w in std::mem::take(&mut store.warnings) {
        engine.notify("warn", w);
    }
    if let Err(e) = engine.on_output(store.output_marker()) {
        engine.notify("error", e);
    }
    let worker = Arc::new(OnceLock::<Thread>::new());
    let swap = Arc::new(AtomicBool::new(false));
    let (w, s) = (worker.clone(), swap.clone());
    let messages = MessageThread::start(engine.emergency_handle(), move || {
        s.store(true, Ordering::Release);
        if let Some(t) = w.get() {
            t.unpark();
        }
    });
    store.log("démarrage");
    // VECTOR est relancé par l'installateur, qui occupe encore son fichier un instant.
    let old = dir.join("maj");
    std::thread::spawn(move || {
        for _ in 0..10 {
            maj::clean(&old);
            if !old.exists() {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    let app = Arc::new(App {
        hiding,
        engine,
        copy: Mutex::new(Box::new(store.draft_writer())),
        store: Mutex::new(store),
        messages,
        // L'interface le signale une fois prête : d'ici là, fermer garde simplement la copie.
        dirty: AtomicBool::new(false),
        draft: Mutex::new(Draft {
            profile: kept,
            ..Draft::default()
        }),
        closing: AtomicBool::new(false),
        echo: Mutex::new(None),
        update: Update {
            source: if trial {
                let port = std::env::var("VECTOR_MAJ").ok();
                port.and_then(|p| p.parse().ok()).map(Source::local)
            } else {
                Some(Source::github())
            },
            dir: dir.join("maj"),
            found: Mutex::default(),
            running: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
        },
        worker,
        swap,
    });
    let shared = app.clone();
    let (owner, late) = (app.clone(), app.clone());

    let built = tauri::Builder::default()
        .manage(app)
        .invoke_handler(commands::handler())
        .on_window_event(|w, e| match e {
            // WebView2 continue de dessiner une fenêtre réduite : l'interface doit être prévenue.
            tauri::WindowEvent::Resized(_) => {
                let _ = w.emit("minimized", w.is_minimized().unwrap_or(false));
            }
            tauri::WindowEvent::ThemeChanged(_) => {
                let look = w.state::<Arc<App>>().store().settings.theme.clone();
                if let Some(w) = w.get_webview_window(w.label()) {
                    theme::ground(&w, &look);
                }
            }
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let app = w.state::<Arc<App>>();
                app.store().log("fermeture demandée");
                // Fermée depuis la vue compacte : sa place est gardée comme au retour à la fenêtre complète.
                let left = w.get_webview_window(w.label()).and_then(|w| mini::leaving(&w));
                if let Some(left) = left {
                    let _ = app.store().keep_mini_place(&left);
                }
                if app.dirty.load(Ordering::Relaxed) && !app.closing.swap(true, Ordering::Relaxed) {
                    api.prevent_close();
                    let _ = w.unminimize();
                    let _ = w.emit("confirm-close", ());
                }
            }
            // Avant la destruction de l'affichage, qui peut traîner : aucune sortie sans fenêtre pour l'arrêter.
            tauri::WindowEvent::Destroyed => {
                let app = w.state::<Arc<App>>();
                app.engine.shutdown();
                app.store().log("fenêtre fermée, moteur arrêté");
            }
            _ => {}
        })
        .setup(move |t| {
            // La fenêtre est créée ici pour ranger les données WebView2 avec celles de l'application.
            // Une erreur renvoyée à Tauri ici finirait en arrêt brutal, sans explication.
            let window = WebviewWindowBuilder::new(t, "main", WebviewUrl::default())
                .title(TITLE)
                .window_classname(WINDOW_CLASS)
                .inner_size(1360.0, 860.0)
                .min_inner_size(mini::MIN.0, mini::MIN.1)
                // Petit écran ou forte mise à l'échelle : la barre de titre doit rester accessible.
                .prevent_overflow()
                .center()
                .theme(theme::of(&look, false).0)
                .background_color(theme::of(&look, false).1)
                .data_directory(dir.join("webview"))
                .additional_browser_args(BROWSER_ARGS)
                // Ctrl + molette, Ctrl + « + », « − » et 0 : indispensable pour une vue basse.
                .zoom_hotkeys_enabled(true)
                .on_navigation(|u| {
                    u.host_str().is_some_and(|h| h == "tauri.localhost") || u.scheme() == "tauri"
                })
                .build();
            match window {
                Ok(w) if look == "system" => theme::apply(&w, &look),
                Ok(_) => {}
                Err(e) => no_window(&owner, trial, &e),
            }
            let h = t.handle().clone();
            let thread = std::thread::Builder::new()
                .name("vector-profils".into())
                .spawn(move || {
                    // Ce fil protège le brouillon et coupe la sortie d'une session quittée : une erreur
                    // interne ne doit pas l'arrêter en silence. L'état gardé évite de rejouer une règle.
                    let (mut last, mut seen) = (None, 0);
                    let app = h.state::<Arc<App>>();
                    let mut failed = 0;
                    while failed < 5 {
                        let start = Instant::now();
                        let run = || background(&h, &mut last, &mut seen);
                        let _ = catch_unwind(AssertUnwindSafe(run));
                        // Des erreurs isolées, espacées de plusieurs heures, ne s'additionnent pas.
                        let long = start.elapsed() > Duration::from_secs(600);
                        failed = if long { 1 } else { failed + 1 };
                        {
                            // Une copie de secours interrompue est à refaire.
                            let mut d = app.draft();
                            d.pending |= d.profile.is_some();
                        }
                        std::thread::sleep(Duration::from_secs(2));
                    }
                    app.engine.notify("error", "La protection de vos réglages non enregistrés et les profils automatiques se sont arrêtés sur une erreur interne. Enregistrez votre profil, puis redémarrez VECTOR.");
                    // Le plus important continue : aucune sortie dans une session que personne ne voit.
                    loop {
                        std::thread::sleep(Duration::from_secs(2));
                        app.hiding.repair();
                        if app.engine.mode() == Mode::Output && !session_on_screen() {
                            app.engine.session_away();
                        }
                    }
                });
            if let Err(e) = thread {
                no_window(&owner, trial, &e);
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    match built {
        Ok(a) => a.run(move |_, e| {
            if let tauri::RunEvent::Exit = e {
                shared.engine.shutdown();
                shared.flush_draft();
                // Dernière chance de rendre la manette avant le prochain lancement.
                for _ in 0..10 {
                    if shared.hiding.repair() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                let s = shared.store();
                s.log("arrêt");
            }
        }),
        Err(e) => no_window(&late, trial, &e),
    }
}
