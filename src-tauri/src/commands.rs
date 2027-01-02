//! Commandes exposées à l'interface. Toute donnée reçue est validée avant usage.
use crate::{App, Update};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use std::sync::{Arc, MutexGuard};
use tauri::ipc::Invoke;
use tauri::{Emitter, State};
use vector_core::calib::{Report, Step};
use vector_core::measure::Measures;
use vector_core::pipeline::{response_at, response_map, Contours, StickPipeline};
use vector_core::sim::Signal;
use vector_core::{curve::CompiledCurve, Curve, Profile, StickConfig, TriggerConfig, Vec2};
use vector_engine::arret::{self, Crash};
use vector_engine::engine::{Activation, Cut, EngineStats, Frame, Notice, Side};
use vector_engine::io::SlotInfo;
use vector_engine::maj::{self, Release, Source};
use vector_engine::masquage::HideState;
use vector_engine::sauvegarde::Restored;
use vector_engine::store::{now_ms, Deleted, Health, Revision, Settings, Store};
use vector_engine::suivi;
use vector_engine::win::{
    game_devices, open_in_windows, service_state, windows_version, GameDevice, ReportStats,
    ServiceState,
};
use vector_engine::Mode;

type A<'a> = State<'a, Arc<App>>;
type R<T> = Result<T, String>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    version: &'static str,
    settings: Settings,
    profiles: Vec<Profile>,
    hotkey: bool,
    default_stick: StickConfig,
    default_trigger: TriggerConfig,
    /// Réglages non enregistrés, retrouvés après un arrêt brutal.
    draft: Option<Profile>,
}

#[tauri::command]
fn boot(app: A) -> Boot {
    let s = app.store();
    Boot {
        version: env!("CARGO_PKG_VERSION"),
        settings: s.settings.clone(),
        profiles: s.profiles.clone(),
        hotkey: app.messages.hotkey_ready(),
        default_stick: StickConfig::default(),
        default_trigger: TriggerConfig::default(),
        draft: app.current_draft(),
    }
}

#[tauri::command]
fn frame(app: A, side: Side, since: u64, max: usize) -> Frame {
    app.engine.frame(side, since, max)
}
#[tauri::command]
fn notices(app: A, after: u64) -> Vec<Notice> {
    app.engine.notices(after)
}
#[tauri::command]
fn density(app: A, side: Side) -> (Vec<u32>, Vec<u32>) {
    app.engine.density(side)
}
#[tauri::command]
fn stats(app: A) -> EngineStats {
    app.engine.stats()
}
#[tauri::command]
fn reset_stats(app: A) {
    app.engine.reset_stats();
}
/// Programmes ouverts, pour choisir au lieu de taper. Rien n'est gardé.
#[tauri::command(async)]
fn programs() -> Vec<String> {
    vector_engine::win::windowed_programs()
}
#[tauri::command(async)]
fn battery(app: A) -> R<Option<u8>> {
    app.engine.battery()
}
#[tauri::command]
fn presses(app: A) -> [vector_core::presses::Press; 14] {
    app.engine.presses()
}
#[tauri::command]
fn reset_presses(app: A) {
    app.engine.reset_presses();
}
#[tauri::command]
fn observe_reports(app: A, on: bool) {
    app.messages.observe(on);
}
#[tauri::command]
fn report_stats(app: A) -> ReportStats {
    app.messages.stats()
}

#[tauri::command(async)]
fn set_mode(app: A, mode: Mode) -> R<()> {
    let r = app.engine.set_mode(mode);
    let s = app.store();
    s.log(&format!(
        "mode {mode:?} : {}",
        r.as_ref().err().map_or("ok", |e| e.as_str())
    ));
    r
}
#[tauri::command]
fn emergency_stop(app: A) {
    app.engine.emergency_stop();
}
/// Réponse à la demande de confirmation envoyée quand un brouillon n'est pas enregistré.
#[tauri::command]
fn answer_close(app: A, handle: tauri::AppHandle, quit: bool) {
    if quit {
        app.clean();
        handle.exit(0);
    } else {
        app.closing.store(false, Ordering::Relaxed);
    }
}
#[tauri::command]
fn set_signal(app: A, signal: Signal, seed: u64) -> R<()> {
    app.engine.set_signal(signal, seed)
}
#[tauri::command]
fn select_slot(app: A, slot: Option<u32>) -> R<()> {
    app.engine.select_slot(slot)
}

/// Applique un brouillon au moteur sans l'enregistrer.
#[tauri::command]
fn apply_draft(app: A, profile: Profile, dirty: bool) -> Result<(), Vec<String>> {
    // Avant la validation : un brouillon invalide est aussi un travail à protéger.
    app.dirty.store(dirty, Ordering::Relaxed);
    profile.validate()?;
    {
        // L'écoute du profil B passe aussi par ici, même quand B est la version enregistrée du profil
        // actif : elle ne remplace pas le brouillon.
        let s = app.store();
        if profile.id == s.active().id {
            if !dirty {
                app.set_draft(None);
            } else if s.differs(&profile) {
                app.set_draft(Some(profile.clone()));
            }
        }
    }
    app.engine.set_profile(&profile).map_err(|e| vec![e])
}

#[derive(Serialize)]
pub struct StickPreview {
    contours: Contours,
    curve: Vec<[f64; 2]>,
    /// Sortie d'un stick à butée ronde poussé à fond en haut à droite.
    corner: Vec2,
    errors: Vec<String>,
    warnings: Vec<String>,
}

fn sampled(c: &Curve) -> Vec<[f64; 2]> {
    let k = CompiledCurve::new(c);
    (0..=200)
        .map(|i| f64::from(i) / 200.0)
        .map(|x| [x, k.eval(x)])
        .collect()
}

#[tauri::command]
fn preview_stick(config: StickConfig) -> StickPreview {
    let mut errors = Vec::new();
    config.validate("Stick", &mut errors);
    StickPreview {
        contours: StickPipeline::new(&config).contours(360),
        curve: sampled(&config.curve),
        corner: response_at(
            &config,
            Vec2::new(
                std::f64::consts::FRAC_1_SQRT_2,
                std::f64::consts::FRAC_1_SQRT_2,
            ),
        ),
        warnings: config.warnings(),
        errors,
    }
}
/// Côté de la grille de la carte de réponse.
const MAP_N: usize = 321;

/// Carte de réponse en binaire : 3 entiers i16 petit-boutistes par point (X, Y, saturation).
#[tauri::command(async)]
fn response(config: StickConfig) -> R<tauri::ipc::Response> {
    let mut errors = Vec::new();
    config.validate("Stick", &mut errors);
    if let Some(e) = errors.into_iter().next() {
        return Err(e);
    }
    let bytes = response_map(&config, MAP_N)
        .into_iter()
        .flat_map(|(v, sat)| {
            let q = |a: f64| (a * 32767.0).round() as i16;
            [q(v.x), q(v.y), i16::from(sat)]
        })
        .flat_map(i16::to_le_bytes)
        .collect::<Vec<u8>>();
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
fn preview_curve(curve: Curve) -> (Vec<[f64; 2]>, Vec<String>) {
    (sampled(&curve), curve.warnings())
}

/// Activation automatique : faux, sans rien changer, si des réglages ne sont pas enregistrés.
/// Vérifié sous le même verrou que l'activation.
pub fn activate_if_clean(app: &App, id: &str) -> R<bool> {
    let s = app.store();
    if app.dirty.load(Ordering::Relaxed) || app.current_draft().is_some() {
        return Ok(false);
    }
    activate_locked(app, s, id).map(|_| true)
}
/// Échange le profil actif et le profil B. Renvoie le nom du nouveau profil actif.
pub fn swap_if_clean(app: &App) -> R<String> {
    let mut s = app.store();
    if app.dirty.load(Ordering::Relaxed) || app.current_draft().is_some() {
        return Err("Des réglages ne sont pas enregistrés.".into());
    }
    let p = s.swap()?;
    app.clean();
    app.engine.set_profile(&p)?;
    Ok(p.name)
}
fn activate_locked(app: &App, mut s: MutexGuard<'_, Store>, id: &str) -> R<Profile> {
    let p = s.get(id).cloned().ok_or("Profil introuvable.")?;
    s.choose(id)?;
    app.clean();
    app.engine.set_profile(&p)?;
    Ok(p)
}
#[tauri::command]
fn activate(app: A, id: String) -> R<Profile> {
    activate_locked(&app, app.store(), &id)
}
#[tauri::command]
fn profiles(app: A) -> Vec<Profile> {
    app.store().profiles.clone()
}
#[tauri::command]
fn save_profile(app: A, profile: Profile) -> R<Profile> {
    let mut s = app.store();
    let p = s.save(profile)?;
    if s.settings.active_profile == p.id {
        app.clean();
        app.engine.set_profile(&p)?;
    }
    Ok(p)
}
#[tauri::command]
fn create_profile(app: A, from: String, name: String) -> R<Profile> {
    app.store().create(&from, &name)
}
#[tauri::command]
fn save_as(app: A, profile: Profile, name: String) -> R<Profile> {
    app.store().save_as(profile, &name)
}
#[tauri::command]
fn delete_profile(app: A, id: String) -> R<()> {
    let mut s = app.store();
    let was = s.settings.active_profile == id;
    s.delete(&id)?;
    if was {
        app.clean();
        app.engine.set_profile(s.active())?;
    }
    Ok(())
}
#[tauri::command]
fn profile_history(app: A, id: String) -> R<Vec<Revision>> {
    app.store().history(&id)
}
/// Lecture seule : montrer ce qu'une version changerait avant de la restaurer.
#[tauri::command]
fn profile_revision(app: A, id: String, rev: String) -> R<Profile> {
    app.store().revision(&id, &rev)
}
#[tauri::command]
fn restore_profile(app: A, id: String, rev: String) -> R<Profile> {
    let mut s = app.store();
    let p = s.restore(&id, &rev)?;
    if s.settings.active_profile == id {
        app.engine.set_profile(&p)?;
    }
    Ok(p)
}
#[tauri::command(async)]
fn deleted_profiles(app: A) -> Vec<Deleted> {
    app.store().deleted()
}
#[tauri::command]
fn undelete_profile(app: A, id: String) -> R<Profile> {
    app.store().undelete(&id)
}
#[tauri::command]
fn reset_builtin(app: A, id: String) -> R<Profile> {
    let mut s = app.store();
    let p = s.reset_builtin(&id)?;
    if s.settings.active_profile == id {
        app.engine.set_profile(&p)?;
    }
    Ok(p)
}
#[tauri::command]
fn import_profile(app: A, text: String) -> R<Profile> {
    app.store().import(&text)
}
#[tauri::command]
fn export_profile(app: A, id: String) -> R<String> {
    app.store().export(&id).map(|p| short(&p))
}
#[tauri::command(async)]
fn backup(app: A) -> R<(String, usize)> {
    app.store().backup().map(|b| (short(&b.path), b.missing))
}
#[tauri::command(async)]
fn restore_backup(app: A, text: String) -> R<Restored> {
    app.store().restore_backup(&text)
}

/// Chemin relatif au dossier de données : aucun nom d'utilisateur dans l'interface ou les captures.
fn short(p: &std::path::Path) -> String {
    let mut c: Vec<_> = p
        .components()
        .rev()
        .take(2)
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    c.reverse();
    c.join("\\")
}

#[tauri::command]
fn save_settings(app: A, window: tauri::WebviewWindow, mut settings: Settings) -> R<()> {
    // D'abord l'écriture : un refus ne doit pas laisser le moteur à une fréquence que rien n'affiche.
    let rate = settings.rate_hz;
    let hide = settings.hide_pad;
    let rumble = settings.rumble;
    let look = settings.theme.clone();
    let before = {
        let mut s = app.store();
        let before = s.settings.theme.clone();
        // Le profil actif ne change que par `activate` : l'interface peut avoir un changement automatique de retard.
        settings.active_profile = s.settings.active_profile.clone();
        s.save_settings(settings)?;
        before
    };
    if before != look {
        crate::theme::apply(&window, &look);
    }
    app.hiding.wanted.store(hide, Ordering::Relaxed);
    app.engine.set_rumble(rumble)?;
    app.engine.set_rate(rate)
}

/// Vue compacte, gardée devant les autres fenêtres, ou retour à la fenêtre complète.
#[tauri::command(async)]
fn set_mini(app: A, window: tauri::WebviewWindow, on: bool) -> R<()> {
    let place = app.store().mini_place();
    if let Some(left) = crate::mini::set(&window, on, place.as_deref())? {
        // Un simple confort : un échec ici ne mérite pas de message.
        let _ = app.store().keep_mini_place(&left);
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    slots: Vec<SlotInfo>,
    devices: Vec<GameDevice>,
    vigem: ServiceState,
    hidhide: ServiceState,
    hiding: HideState,
    hotkey: bool,
    swap: bool,
}
#[tauri::command(async)]
fn system_info(app: A) -> R<SystemInfo> {
    Ok(SystemInfo {
        slots: app.engine.slots()?,
        devices: game_devices(),
        vigem: service_state("ViGEmBus"),
        hidhide: service_state("HidHide"),
        hiding: app.hiding.state(),
        hotkey: app.messages.hotkey_ready(),
        swap: app.messages.swap_ready(),
    })
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Echo {
    Ok,
    Absent,
    Differs,
}
/// Ce que Windows montrait sur la manette virtuelle, comparé à ce que VECTOR envoyait.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EchoNote {
    state: Echo,
    /// Plus grand écart entre les axes, de 0 à 2.
    gap: Option<f64>,
    at_ms: u64,
}
#[tauri::command]
fn note_echo(app: A, state: Echo, gap: Option<f64>) {
    let at_ms = now_ms();
    *app.echo.lock().unwrap_or_else(|e| e.into_inner()) = Some(EchoNote { state, gap, at_ms });
}

#[tauri::command(async)]
fn export_diagnostic(app: A) -> R<String> {
    let text = diagnostic_text(app.clone())?;
    let p = app.store().export_text("diagnostic.json", &text)?;
    Ok(short(&p))
}

/// Le même contenu que le fichier, pour le coller dans un message.
#[tauri::command(async)]
fn diagnostic_text(app: A) -> R<String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Pad {
        connected: bool,
        slot: Option<u32>,
        virtual_slot: Option<u32>,
        aside: Option<u32>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Diag {
        version: &'static str,
        about: &'static str,
        windows: String,
        webview: Option<String>,
        mode: Mode,
        halted: bool,
        /// Rien si le moteur n'a pas répondu : c'est justement là que le reste est utile.
        slots: Option<Vec<SlotInfo>>,
        pad: Pad,
        devices: Vec<GameDevice>,
        vigem: ServiceState,
        hidhide: ServiceState,
        hide_pad: bool,
        hiding: HideState,
        hotkey: bool,
        activation: Option<Activation>,
        /// Rien si la fenêtre de la sortie n'a pas contrôlé la manette virtuelle depuis le lancement.
        last_echo: Option<EchoNote>,
        last_cut: Option<Cut>,
        last_crash: Option<Crash>,
        /// Faux : elle date d'un lancement précédent, parfois ancien.
        crash_this_run: bool,
        exported_at_ms: u64,
        rate_hz: u32,
        auto_profiles: bool,
        data: Health,
        stats: EngineStats,
        reports: ReportStats,
    }
    // Emplacements comptés à partir de 1, comme à l'écran et dans les réponses du pilote.
    let one = |s: Option<u32>| s.map(|s| s + 1);
    let f = app.engine.frame(Side::Left, u64::MAX, 1);
    let slots = app.engine.slots().ok().map(|mut v| {
        v.iter_mut().for_each(|s| s.slot += 1);
        v
    });
    let (rate_hz, auto_profiles, data, last_crash) = {
        let s = app.store();
        let crash = arret::last(s.folder());
        (
            s.settings.rate_hz,
            s.settings.auto_profiles,
            s.health(),
            crash,
        )
    };
    let d = Diag {
        version: env!("CARGO_PKG_VERSION"),
        about: "Emplacements comptés à partir de 1. Aucun nom d'utilisateur, de profil ou de programme.",
        windows: windows_version(),
        webview: tauri::webview_version().ok(),
        mode: f.mode,
        halted: f.halted,
        slots,
        pad: Pad {
            // La manette simulée n'est pas une manette branchée.
            connected: f.connected && f.mode != Mode::Simulation,
            slot: one(f.slot),
            virtual_slot: one(f.virtual_slot),
            aside: one(f.aside),
        },
        devices: game_devices(),
        vigem: service_state("ViGEmBus"),
        hidhide: service_state("HidHide"),
        hide_pad: app.hiding.wanted.load(Ordering::Relaxed),
        hiding: app.hiding.state(),
        hotkey: app.messages.hotkey_ready(),
        activation: app.engine.activation().map(|mut a| {
            (a.input, a.found) = (one(a.input), one(a.found));
            a
        }),
        last_echo: app.echo.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        last_cut: app.engine.last_cut(),
        crash_this_run: last_crash.as_ref().is_some_and(|c| c.1),
        last_crash: last_crash.map(|c| c.0),
        exported_at_ms: now_ms(),
        rate_hz,
        auto_profiles,
        data,
        stats: app.engine.stats(),
        reports: app.messages.stats(),
    };
    serde_json::to_string_pretty(&d).map_err(|e| e.to_string())
}

/// Version plus récente, si GitHub en annonce une. Rien ne se télécharge ici.
#[tauri::command(async)]
fn check_update(app: A) -> R<Option<Release>> {
    let Some(from) = &app.update.source else {
        return Ok(None);
    };
    let r = maj::check(from, env!("CARGO_PKG_VERSION"))?;
    *app.update.found.lock().unwrap_or_else(|e| e.into_inner()) = r.clone();
    Ok(r)
}

/// Une mise à jour ferme VECTOR : jamais pendant une partie, ni avec des réglages à perdre.
fn may_update(app: &App) -> R<()> {
    update_allowed(app.engine.mode(), app.dirty.load(Ordering::Relaxed))
}
fn update_allowed(mode: Mode, dirty: bool) -> R<()> {
    if mode == Mode::Output {
        return Err(
            "Arrêtez d’abord la sortie vers les jeux : la mise à jour ferme VECTOR.".into(),
        );
    }
    if dirty {
        return Err(
            "Enregistrez ou annulez d’abord vos réglages en cours : la mise à jour ferme VECTOR."
                .into(),
        );
    }
    Ok(())
}

/// L'installateur vise l'installation enregistrée, pas une copie lancée d'ailleurs.
fn installed() -> bool {
    std::env::current_exe().is_ok_and(|p| p.with_file_name("uninstall.exe").exists())
}

/// Une version trouvée au démarrage a pu être retirée ou remplacée depuis : on n'installe que celle d'aujourd'hui,
/// et jamais une autre que celle acceptée. Sans réponse, le téléchargement dira lui-même ce qui ne va pas.
fn still_latest(u: &Update, from: &Source, asked: &Release, go: &dyn Fn() -> bool) -> R<Release> {
    let now = match maj::check_while(from, env!("CARGO_PKG_VERSION"), &mut || go()) {
        Err(e) if !go() => return Err(e),
        Err(_) => return Ok(asked.clone()),
        Ok(now) => now,
    };
    *u.found.lock().unwrap_or_else(|e| e.into_inner()) = now.clone();
    match now {
        Some(r) if r.version == asked.version => Ok(r),
        Some(r) => Err(format!("VECTOR {} a remplacé la {} entre-temps. Rien n’a été installé : cliquez de nouveau sur Mettre à jour pour l’accepter.", r.version, asked.version)),
        None => Err(format!("VECTOR {} a été retiré de GitHub. Rien n’a été installé, votre version reste en place.", asked.version)),
    }
}
/// Dernière version trouvée, sans rien demander à GitHub.
#[tauri::command]
fn found_update(app: A) -> Option<Release> {
    let found = app.update.found.lock();
    found.unwrap_or_else(|e| e.into_inner()).clone()
}

/// Télécharge, vérifie, lance l'installateur puis ferme VECTOR. L'installateur le relance.
/// Vrai si VECTOR se ferme ; faux pendant un essai, qui n'installe rien.
#[tauri::command(async)]
fn install_update(app: A, handle: tauri::AppHandle) -> R<bool> {
    let trial = std::env::var_os("VECTOR_DATA").is_some();
    let u = &app.update;
    let found = u.found.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (Some(from), Some(release)) = (&u.source, found) else {
        return Err("Aucune mise à jour n’a été trouvée.".into());
    };
    may_update(&app)?;
    if !trial && !installed() {
        return Err("Cette copie de VECTOR n’est pas celle qui est installée : passez par la page des versions.".into());
    }
    if u.running.swap(true, Ordering::AcqRel) {
        return Err("La mise à jour est déjà en cours.".into());
    }
    u.cancelled.store(false, Ordering::Release);
    let going = || !u.cancelled.load(Ordering::Acquire);
    let mut shown = None;
    let r = still_latest(u, from, &release, &going)
        .and_then(|release| {
            maj::download(from, &release, &u.dir, &mut |n| {
                let percent = n * 100 / release.size;
                if shown.replace(percent) != Some(percent) {
                    let _ = handle.emit("update-progress", percent);
                }
                going()
            })
        })
        // La situation a pu changer pendant le téléchargement.
        .and_then(|f| may_update(&app).map(|()| f))
        .and_then(|f| {
            if u.cancelled.load(Ordering::Acquire) {
                return Err("Mise à jour annulée.".into());
            }
            if trial {
                return Ok(false);
            }
            // /P : sans question ; /UPDATE : garde raccourcis et données ; /R : relance VECTOR.
            std::process::Command::new(&f)
                .args(["/P", "/UPDATE", "/R"])
                .current_dir(&u.dir)
                .spawn()
                .map_err(|e| format!("Windows n’a pas pu lancer l’installateur. {e}"))?;
            app.store()
                .log(&format!("mise à jour vers {}", release.version));
            handle.exit(0);
            Ok(true)
        });
    // VECTOR se ferme : un second clic ne doit rien relancer.
    if r != Ok(true) {
        u.running.store(false, Ordering::Release);
    }
    r
}
#[tauri::command]
fn cancel_update(app: A) {
    app.update.cancelled.store(true, Ordering::Release);
}

/// Seules cibles que l'interface peut faire ouvrir : elle n'envoie jamais d'adresse ni de chemin.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    Help,
    OutputGuide,
    Troubleshooting,
    Report,
    Releases,
    Vigem,
    Hidhide,
    Data,
    Exports,
}

#[tauri::command(async)]
fn open(app: A, target: Target) -> R<()> {
    let folder = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let t = match target {
        Target::Help => concat!(env!("CARGO_PKG_HOMEPAGE"), "#readme").into(),
        Target::OutputGuide => {
            concat!(env!("CARGO_PKG_HOMEPAGE"), "/blob/main/docs/sortie.md").into()
        }
        Target::Troubleshooting => {
            concat!(env!("CARGO_PKG_HOMEPAGE"), "/blob/main/docs/depannage.md").into()
        }
        Target::Report => concat!(env!("CARGO_PKG_HOMEPAGE"), "/issues/new/choose").into(),
        Target::Releases => concat!(env!("CARGO_PKG_HOMEPAGE"), "/releases/latest").into(),
        Target::Hidhide => "https://github.com/nefarius/HidHide/releases/latest".into(),
        Target::Vigem => "https://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0".to_string(),
        Target::Data => folder(app.store().folder()),
        Target::Exports => folder(&app.store().exports()),
    };
    open_in_windows(&t)
}

#[tauri::command]
fn calib_begin(app: A) {
    app.engine.calib_begin();
}
#[tauri::command]
fn calib_step(app: A, side: Side, step: Step) {
    app.engine.calib_step(side, step);
}
#[tauri::command]
fn stop_recording(app: A) {
    app.engine.stop_recording();
}
#[tauri::command(async)]
fn calib_report(app: A, base: StickConfig) -> R<Report> {
    app.engine.calib_report(&base)
}
#[tauri::command(async)]
fn calibrations(app: A) -> R<Vec<suivi::Entry>> {
    suivi::list(app.store().folder())
}
/// Garde la calibration qui vient de finir. Les valeurs viennent du moteur, et une simulation est refusée.
#[tauri::command(async)]
fn keep_calibration(app: A, side: Side, pad: String) -> R<Vec<suivi::Entry>> {
    if app.engine.mode() == Mode::Simulation {
        return Err("Une simulation n’entre pas dans le suivi.".into());
    }
    let r = app.engine.calib_report(&StickConfig::default())?;
    suivi::add(app.store().folder(), suivi::Entry::new(side, &pad, &r))
}
#[tauri::command(async)]
fn clear_calibrations(app: A) -> R<()> {
    suivi::clear(app.store().folder())
}
#[tauri::command]
fn measure_begin(app: A, side: Side) {
    app.engine.measure_begin(side);
}
#[tauri::command(async)]
fn measure_end(app: A) -> Measures {
    app.engine.measure_end()
}
#[tauri::command(async)]
fn vibrate(app: A, low: f64, high: f64, ms: u64) -> R<bool> {
    app.engine.vibrate(low, high, ms)
}

pub fn handler() -> impl Fn(Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        boot,
        frame,
        notices,
        density,
        stats,
        reset_stats,
        presses,
        battery,
        programs,
        reset_presses,
        observe_reports,
        report_stats,
        set_mode,
        emergency_stop,
        answer_close,
        set_signal,
        select_slot,
        apply_draft,
        preview_stick,
        preview_curve,
        response,
        activate,
        profiles,
        save_profile,
        create_profile,
        save_as,
        delete_profile,
        profile_history,
        profile_revision,
        restore_profile,
        deleted_profiles,
        undelete_profile,
        reset_builtin,
        import_profile,
        export_profile,
        backup,
        restore_backup,
        save_settings,
        system_info,
        set_mini,
        note_echo,
        export_diagnostic,
        diagnostic_text,
        check_update,
        install_update,
        found_update,
        cancel_update,
        open,
        calib_begin,
        calib_step,
        stop_recording,
        calib_report,
        calibrations,
        keep_calibration,
        clear_calibrations,
        measure_begin,
        measure_end,
        vibrate
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mise_a_jour_jamais_en_partie_ni_avec_des_reglages_en_cours() {
        for m in [Mode::Analysis, Mode::Preview, Mode::Simulation] {
            assert!(update_allowed(m, false).is_ok());
            assert!(update_allowed(m, true).is_err());
        }
        assert!(update_allowed(Mode::Output, false).is_err());
    }
}
