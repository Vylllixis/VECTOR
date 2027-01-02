//! Stockage local versionné : profils, historique et paramètres. Écritures atomiques.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use vector_core::profile::{builtin_profiles, valid_id, NATIVE_ID};
use vector_core::Profile;

pub const HISTORY: usize = 20;
pub const MAX_PROFILES: usize = 200;
/// Le premier est celui de départ ; « system » suit Windows.
pub const THEMES: [&str; 7] = [
    "vector", "black", "graphite", "violet", "light", "sand", "system",
];

// Fichiers de profil en cause au démarrage, par ce qu'il y a à en faire.
const LATER: &str = "Bloqués, à retrouver en relançant VECTOR";
const NEWER: &str = "Trop récents, à retrouver en mettant VECTOR à jour";
const ADDED: &str = "Copies ajoutées à vos profils ou déjà présentes";
const BACK: &str = "Abîmés, revenus à leur version précédente";
const BAD: &str = "Abîmés, mis de côté";
const STUCK: &str = "Laissés tels quels";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub active_profile: String,
    pub compare_profile: Option<String>,
    pub rate_hz: u32,
    /// Un des `THEMES`. Les couleurs sont dans `ui/src/lib/themes.json`.
    pub theme: String,
    pub accent: String,
    /// "system", "full" ou "reduced".
    pub motion: String,
    pub sidebar_collapsed: bool,
    pub logging: bool,
    pub auto_profiles: bool,
    /// Règles : premier exécutable en cours d'exécution trouvé, dans l'ordre.
    pub rules: Vec<Rule>,
    /// Vue 3D de la manette : coûteuse, donc activée seulement à la demande.
    pub pad_3d: bool,
    /// Cacher la vraie manette aux jeux pendant la sortie, si HidHide est installé.
    pub hide_pad: bool,
    /// Renvoyer à la vraie manette les vibrations du jeu pendant la sortie.
    pub rumble: bool,
    /// Demander à GitHub, au démarrage, s'il existe une version plus récente.
    pub updates: bool,
    /// Dernière version dont les nouveautés ont été vues. Vide dans un fichier écrit avant la 0.10 : VECTOR vient d'être mis à jour.
    #[serde(default)]
    pub seen_version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub exe: String,
    pub profile: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            active_profile: NATIVE_ID.into(),
            compare_profile: None,
            rate_hz: 1000,
            theme: THEMES[0].into(),
            accent: "#54D6FF".into(),
            motion: "system".into(),
            sidebar_collapsed: false,
            logging: false,
            auto_profiles: false,
            rules: Vec::new(),
            pad_3d: false,
            hide_pad: true,
            rumble: true,
            updates: true,
            seen_version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        let hex = self.accent.len() == 7
            && self.accent.starts_with('#')
            && self.accent[1..].bytes().all(|b| b.is_ascii_hexdigit());
        if !hex {
            return Err("Couleur d’accent invalide.".into());
        }
        if self.seen_version.len() > 20 {
            return Err("Version vue invalide.".into());
        }
        if !THEMES.contains(&self.theme.as_str()) {
            return Err("Thème inconnu.".into());
        }
        if !crate::engine::RATES.contains(&self.rate_hz) {
            return Err("Fréquence de lecture non prise en charge.".into());
        }
        if !["system", "full", "reduced"].contains(&self.motion.as_str()) {
            return Err("Réglage d’animation invalide.".into());
        }
        let name = |s: &str| {
            (5..=100).contains(&s.len())
                && s.to_lowercase().ends_with(".exe")
                && !s.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        };
        if self.rules.len() > 50 {
            return Err("50 programmes associés au maximum : retirez-en un d’abord.".into());
        }
        if self
            .rules
            .iter()
            .any(|r| !name(&r.exe) || !valid_id(&r.profile))
        {
            return Err(
                "Règle invalide : indiquez un nom d’exécutable sans chemin, par exemple jeu.exe."
                    .into(),
            );
        }
        Ok(())
    }
}

const FULL: &str = "200 profils au maximum : supprimez-en un d’abord.";

/// Profil supprimé, encore dans l'historique. `saved_at` : date de la version gardée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deleted {
    pub id: String,
    pub name: String,
    pub saved_at: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Revision {
    pub rev: String,
    pub saved_at: u64,
}

pub struct Store {
    root: PathBuf,
    pub settings: Settings,
    pub profiles: Vec<Profile>,
    /// Messages à montrer : fichier corrompu ou mis de côté, fermeture inattendue.
    pub warnings: Vec<String>,
    /// Profils présents sur le disque mais non chargés : leur fichier ne doit jamais être remplacé.
    unread: Vec<String>,
    /// Dernier contenu lu ou écrit de chaque fichier : un autre contenu vient d'ailleurs et se garde.
    known: HashMap<PathBuf, String>,
    /// Profil actif choisi, mais non chargé cette fois : Native le remplace sans faire oublier ce choix.
    wanted: Option<String>,
    /// Profils repris de l'historique : plus anciens que leur brouillon, qui reste le plus sûr.
    rescued: Vec<String>,
    /// Une copie de secours n'a pas pu être lue : la mettre de côté avant d'en écrire une autre.
    draft_held: Arc<AtomicBool>,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// ERROR_SHARING_VIOLATION : fichier ouvert par un autre programme.
const SHARED: i32 = 32;

/// Écrit à côté puis renomme : une coupure laisse l'ancien ou le nouveau fichier, jamais un mélange.
pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    let run = || -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        // Un antivirus tient parfois un instant le fichier à remplacer.
        let mut tries = 0;
        loop {
            match fs::rename(&tmp, path) {
                Err(e)
                    if tries < 4
                        && (e.kind() == ErrorKind::PermissionDenied
                            || e.raw_os_error() == Some(SHARED)) =>
                {
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                r => return r,
            }
        }
    };
    run().map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!(
            "Enregistrement impossible de « {} ». Le disque est peut-être plein, ou un autre programme bloque ce fichier. Détail : {e}",
            path.file_name().unwrap_or_default().to_string_lossy()
        )
    })
}

fn stem(f: &Path) -> String {
    f.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// « Nom (2) », raccourci s'il le faut pour tenir dans 60 caractères.
pub(crate) fn numbered(name: &str, i: u32) -> String {
    let end = format!(" ({i})");
    let keep: String = name.chars().take(60 - end.len()).collect();
    format!("{}{end}", keep.trim_end())
}

/// Renomme un fichier pour le garder sans le charger. Renvoie son nouveau nom, ou rien s'il est bloqué.
fn set_apart(path: &Path, why: &str) -> Option<String> {
    let name = format!(
        "{}.{why}-{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        now_ms()
    );
    fs::rename(path, path.with_file_name(&name))
        .ok()
        .map(|()| name)
}

/// Paramètres lus champ par champ : une valeur fautive ne fait pas perdre les autres.
/// Renvoie aussi le nom des champs revenus à leur valeur par défaut.
fn read_settings(text: &str) -> Option<(Settings, Vec<&'static str>)> {
    let check = |v: serde_json::Value| {
        serde_json::from_value::<Settings>(v)
            .ok()
            .filter(|s| s.validate().is_ok())
    };
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    if let Some(s) = check(v.clone()) {
        return Some((s, Vec::new()));
    }
    let mut good = serde_json::to_value(Settings::default()).ok()?;
    let mut bad = Vec::new();
    if v.get("seenVersion").is_none() {
        good["seenVersion"] = "".into();
    }
    for (key, val) in v.as_object()? {
        if good.get(key).is_none() {
            continue;
        }
        let before = good[key].take();
        // Les règles se trient une à une.
        let list = val.as_array().filter(|_| key == "rules");
        if let Some(list) = list {
            let mut kept = Vec::new();
            for r in list {
                kept.push(r.clone());
                good[key] = kept.clone().into();
                if check(good.clone()).is_none() {
                    kept.pop();
                }
            }
            if kept.len() < list.len() {
                bad.push("des règles d’activation, les autres sont gardées");
            }
            good[key] = kept.into();
            continue;
        }
        good[key] = val.clone();
        if check(good.clone()).is_none() {
            good[key] = before;
            bad.push(match key.as_str() {
                "activeProfile" => "profil actif",
                "compareProfile" => "profil B",
                "rateHz" => "fréquence de lecture",
                "theme" => "thème",
                "accent" => "couleur",
                "motion" => "animations",
                "rules" => "règles d’activation",
                _ => "option d’affichage",
            });
        }
    }
    Some((check(good)?, bad))
}

/// Lit un texte. Un fichier tenu un instant par un autre programme (antivirus, synchronisation) est relu :
/// le croire absent ou abîmé ferait perdre son contenu au prochain enregistrement.
pub(crate) fn read_text(path: &Path) -> std::io::Result<String> {
    read_tries(path, &mut 10)
}
/// Même lecture, avec une réserve d'attentes de 100 ms à partager entre plusieurs fichiers.
fn read_tries(path: &Path, left: &mut u32) -> std::io::Result<String> {
    loop {
        match fs::read_to_string(path) {
            Err(e)
                if *left > 0
                    && !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) =>
            {
                *left -= 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            r => return r,
        }
    }
}

/// Emplacement tel qu'affiché : sans le nom d'utilisateur, car ces messages finissent dans des captures.
fn shown(name: &str) -> String {
    format!("%LOCALAPPDATA%\\VECTOR\\{name}")
}

/// État des données, en nombres seulement : ni nom de profil, ni chemin.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub profiles: usize,
    /// Profils présents sur le disque, mais pas chargés à ce lancement.
    pub unread: usize,
    /// Fichiers mis de côté parce qu'ils étaient illisibles ou remplacés.
    pub set_aside: usize,
}

impl Store {
    pub fn health(&self) -> Health {
        let apart = |d: PathBuf| {
            fs::read_dir(d).map_or(0, |r| {
                r.flatten()
                    .filter(|f| {
                        let n = f.file_name();
                        let n = n.to_string_lossy();
                        n.contains(".ecarte-") || n.contains(".illisible-")
                    })
                    .count()
            })
        };
        Health {
            profiles: self.profiles.len(),
            unread: self.unread.len(),
            set_aside: apart(self.root.clone()) + apart(self.root.join("profils")),
        }
    }

    pub fn open(root: &Path) -> Result<Self, String> {
        for d in ["profils", "historique", "exports"] {
            fs::create_dir_all(root.join(d))
                .map_err(|e| format!("Le dossier de données est inaccessible. Vérifiez que « {} » est un dossier où vous pouvez écrire. Détail : {e}", shown(d)))?;
        }
        let mut s = Self {
            root: root.into(),
            settings: Settings::default(),
            profiles: Vec::new(),
            warnings: Vec::new(),
            unread: Vec::new(),
            known: HashMap::new(),
            wanted: None,
            rescued: Vec::new(),
            draft_held: Arc::default(),
        };
        let path = root.join("parametres.json");
        match read_text(&path) {
            Ok(text) => match read_settings(&text) {
                Some((v, bad)) => {
                    s.settings = v;
                    if bad.is_empty() {
                        s.known.insert(path, text);
                    } else {
                        s.repair(&path, text, &bad);
                    }
                }
                None => s.quarantine(&path),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) if e.kind() == ErrorKind::InvalidData => {
                s.quarantine(&path);
            }
            // Démarrer quand même remplacerait les réglages par les valeurs par défaut.
            Err(e) => {
                return Err(format!(
                    "Vos réglages sont bloqués par un autre programme ou inaccessibles ({e}). Ils n’ont pas été modifiés. Fichier : {}",
                    shown("parametres.json")
                ))
            }
        }
        s.load_profiles()?;
        if s.get(&s.settings.active_profile).is_none() {
            let id = std::mem::replace(&mut s.settings.active_profile, NATIVE_ID.into());
            if s.unread.contains(&id) {
                // Son fichier est là : le choix de la personne n'est pas oublié.
                s.warnings.push(format!(
                    "Votre profil actif « {id} » n’a pas pu être chargé : Native est utilisé en attendant. Il redeviendra actif au prochain lancement s’il est lisible."
                ));
                s.wanted = Some(id);
            } else {
                s.warnings.push(format!(
                    "Votre profil actif « {id} » n’existe plus : Native est maintenant actif."
                ));
                let _ = s.save_settings(s.settings.clone()); // sinon ce message reviendrait à chaque lancement
            }
        }
        if s.session_flag().exists() {
            s.warnings.push("VECTOR s’est fermé alors que la sortie était active. Windows retire normalement la manette virtuelle, et l’application redémarre en lecture seule. Si elle avait caché votre manette, elle la rend maintenant. Si votre manette reste invisible : Diagnostic, « Prérequis et activation de la sortie », « Guide de la sortie », partie Restaurer.".into());
            let _ = fs::remove_file(s.session_flag());
        }
        Ok(s)
    }

    /// Met de côté des paramètres illisibles au lieu de les supprimer.
    fn quarantine(&mut self, path: &Path) {
        let what = "Les paramètres étaient illisibles : valeurs par défaut appliquées";
        self.warnings.push(match set_apart(path, "illisible") {
            Some(name) => format!("{what}, fichier conservé sous « {name} »."),
            None => format!("{what}, fichier bloqué laissé tel quel."),
        });
    }

    /// Écrit les paramètres réparés, après une copie de l'original.
    fn repair(&mut self, path: &Path, text: String, bad: &[&str]) {
        let name = format!("parametres.json.illisible-{}", now_ms());
        let what = format!(
            "Certains paramètres étaient invalides et ont été retirés ou remis à leur valeur par défaut : {}.",
            bad.join(", ")
        );
        // Sans copie, le fichier reste inconnu : il sera mis de côté avant la première écriture.
        if fs::copy(path, path.with_file_name(&name)).is_ok() {
            self.known.insert(path.into(), text);
            if let Ok(t) = serde_json::to_string_pretty(&self.settings) {
                let _ = self.put(path, &t);
            }
            self.warnings
                .push(format!("{what} L’original est conservé sous « {name} »."));
        } else {
            self.warnings.push(what);
        }
    }

    /// Range à part un fichier présent dont le contenu n'est pas celui que VECTOR connaît : non chargé au
    /// démarrage, ou modifié depuis par un autre programme.
    fn set_aside(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        let blocked = |e| {
            format!("Ce fichier a changé en dehors de VECTOR, ou n’a pas pu être lu, et sa version reste bloquée par un autre programme. Rien n’a été changé, pour ne pas la perdre. Détail : {e}")
        };
        match read_tries(path, &mut 3) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) if e.kind() != ErrorKind::InvalidData => return Err(blocked(e)),
            Ok(t) if self.known.get(path) == Some(&t) => return Ok(None),
            _ => {}
        }
        let to = path.with_file_name(format!("{}.json.ecarte-{}", stem(path), now_ms()));
        fs::rename(path, &to).map_err(blocked)?;
        Ok(Some(to))
    }
    fn say_aside(&mut self, what: &str, aside: Option<PathBuf>) {
        if let Some(a) = aside {
            self.warnings.push(format!(
                "{what} avait changé en dehors de VECTOR, ou n’avait pas été chargé. Cette autre version est conservée sous « {} ».",
                a.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
    }

    /// Seule écriture des profils et des paramètres : jamais par-dessus un contenu venu d'ailleurs.
    /// Renvoie le fichier mis de côté, s'il y en a un.
    fn put(&mut self, path: &Path, text: &str) -> Result<Option<PathBuf>, String> {
        let aside = self.set_aside(path)?;
        if let Err(e) = write_atomic(path, text) {
            if let Some(a) = aside {
                let _ = fs::rename(a, path); // rien n'a été enregistré : le fichier reprend sa place
            }
            return Err(e);
        }
        self.known.insert(path.into(), text.into());
        Ok(aside)
    }

    fn load_profiles(&mut self) -> Result<(), String> {
        self.profiles = builtin_profiles();
        // Sans cette liste, un profil modifié passerait pour absent et finirait remplacé.
        let mut files: Vec<PathBuf> = fs::read_dir(self.root.join("profils"))
            .map_err(|e| format!("Dossier des profils inaccessible : {e}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        let extra = files.split_off(files.len().min(MAX_PROFILES));
        self.unread = extra.iter().map(|f| stem(f)).collect();
        // Attente partagée : cent fichiers bloqués ne doivent pas retarder la fenêtre de cent secondes.
        let mut tries = 20;
        let (mut notes, mut misplaced, mut broken) = (Vec::new(), Vec::new(), Vec::new());
        for f in files {
            let id = stem(&f);
            let small = fs::metadata(&f).map_or(true, |m| {
                m.is_file() && m.len() <= vector_core::profile::MAX_JSON as u64
            });
            let read = if small {
                read_tries(&f, &mut tries)
            } else {
                Ok(String::new())
            };
            let text = match read {
                Ok(t) => t,
                Err(e) if e.kind() == ErrorKind::InvalidData => String::new(),
                // Inaccessible n'est pas abîmé : il reviendra au prochain lancement.
                Err(_) => {
                    notes.push((LATER, id.clone(), format!("Profil « {id} » bloqué par un autre programme ou inaccessible : fichier laissé tel quel. Relancez VECTOR pour le retrouver.")));
                    self.unread.push(id);
                    continue;
                }
            };
            if Profile::is_newer(&text) {
                // Rien à réparer : il reviendra avec une version à jour.
                notes.push((NEWER, id.clone(), format!("Profil « {id} » ignoré : il vient d’une version plus récente de VECTOR. Son fichier est conservé, mettez VECTOR à jour pour le retrouver.")));
                self.unread.push(id);
                continue;
            }
            match Profile::from_json(&text) {
                Ok(p) if !p.is_locked() && p.id.eq_ignore_ascii_case(&id) => {
                    let path = self.path(&p.id)?;
                    self.known.insert(path, text);
                    self.put_in_list(p);
                }
                Ok(p) => misplaced.push((f, p)),
                Err(_) => broken.push(f),
            }
        }
        for (f, p) in misplaced {
            let id = stem(&f);
            let (kind, text) = self.adopt(&f, p).map_or_else(
                |e| {
                    self.unread.push(id.clone());
                    (STUCK, format!("Le fichier « {id} » n’a pas pu être ajouté à vos profils, et reste tel quel. {e}"))
                },
                |t| (ADDED, t),
            );
            notes.push((kind, id, text));
        }
        for f in broken {
            let id = stem(&f);
            let (kind, text) = self.rescue(&f, &id);
            notes.push((kind, id, text));
        }
        if notes.len() > 2 {
            // Un message par fichier chasserait les autres : regroupés par ce qu'il y a à faire.
            let mut text = format!(
                "{} fichiers de profil demandent votre attention. Aucun n’est effacé.",
                notes.len()
            );
            for kind in [LATER, NEWER, ADDED, BACK, BAD, STUCK] {
                let all: Vec<_> = notes
                    .iter()
                    .filter(|n| n.0 == kind)
                    .map(|n| n.1.as_str())
                    .collect();
                if !all.is_empty() {
                    let more = if all.len() > 6 { "…" } else { "" };
                    text += &format!(" {kind} : {}{more}.", all[..all.len().min(6)].join(", "));
                }
            }
            self.warnings.push(text);
        } else {
            self.warnings.extend(notes.into_iter().map(|n| n.2));
        }
        if !extra.is_empty() {
            self.warnings.push(format!(
                "{} profils ne sont pas chargés : VECTOR en accepte {MAX_PROFILES}. Leurs fichiers sont conservés.",
                extra.len()
            ));
        }
        Ok(())
    }

    fn put_in_list(&mut self, p: Profile) {
        match self.profiles.iter_mut().find(|q| q.id == p.id) {
            Some(q) => *q = p,
            None => self.profiles.push(p),
        }
    }

    /// Profil valide rangé sous un autre nom que le sien : copie faite à la main, ou conflit de synchronisation.
    /// Il rejoint la liste sous un nom libre, et l'original est conservé.
    fn adopt(&mut self, f: &Path, mut p: Profile) -> Result<String, String> {
        let same = |q: &Profile| {
            q.left == p.left
                && q.right == p.right
                && q.lt == p.lt
                && q.rt == p.rt
                && q.name == p.name
                && q.buttons == p.buttons
        };
        let from = stem(f);
        let away = f.with_file_name(format!("{from}.json.ecarte-{}", now_ms()));
        let moved = || fs::rename(f, &away).map_err(|e| e.to_string());
        let kept = away.file_name().unwrap_or_default().to_string_lossy();
        if let Some(q) = self.get(&p.id).filter(|q| same(q)) {
            let name = q.name.clone();
            moved()?;
            return Ok(format!("Le fichier « {from} » répète le profil « {name} » : il est conservé sous « {kept} »."));
        }
        if self.profiles.len() >= MAX_PROFILES {
            return Err(FULL.into());
        }
        p.name = self.free_name(&p.name, "");
        p.id = self.fresh_id(&p.name);
        p.builtin = false;
        let path = self.path(&p.id)?;
        self.put(&path, &p.to_json())?;
        if let Err(e) = moved() {
            // Gardé aux deux endroits, il reviendrait en double à chaque lancement.
            let _ = fs::remove_file(&path);
            self.known.remove(&path);
            return Err(e);
        }
        let text = format!("Le fichier « {from} » a été ajouté à vos profils sous le nom « {} ». L’original est conservé sous « {kept} ».", p.name);
        self.put_in_list(p);
        Ok(text)
    }

    /// Profil abîmé : mis de côté, puis remplacé par sa dernière version saine de l'historique.
    fn rescue(&mut self, f: &Path, id: &str) -> (&'static str, String) {
        let Some(name) = set_apart(f, "illisible") else {
            self.unread.push(id.into());
            return (STUCK, format!("Profil « {id} » illisible : fichier bloqué ou protégé, laissé tel quel et ignoré pour cette session."));
        };
        let old = self.history(id).ok().and_then(|revs| {
            revs.iter()
                .find_map(|r| self.revision(id, &r.rev).ok())
                .filter(|p| p.id == id && !p.is_locked())
        });
        let Some(p) = old else {
            return (BAD, format!("Profil « {id} » illisible, aucune version précédente à reprendre : fichier conservé sous « {name} »."));
        };
        let what = format!(
            "Profil « {} » illisible : sa version précédente a été reprise de l’historique.",
            p.name
        );
        let done = self.path(id).and_then(|path| self.put(&path, &p.to_json()));
        self.rescued.push(id.into());
        self.put_in_list(p);
        if done.is_ok() {
            return (
                BACK,
                format!("{what} Le fichier abîmé est conservé sous « {name} »."),
            );
        }
        // Le fichier abîmé reprend sa place : sans lui, le prochain lancement ne retenterait rien.
        let _ = fs::rename(f.with_file_name(&name), f);
        (BACK, format!("{what} Elle n’a pas pu être écrite sur le disque : VECTOR réessaiera au prochain lancement."))
    }

    /// Dossier des données, et celui des fichiers exportés.
    pub fn folder(&self) -> &Path {
        &self.root
    }
    /// Recréé s'il a été effacé pendant que VECTOR tourne. Un échec se dira à l'écriture.
    pub fn exports(&self) -> PathBuf {
        let dir = self.root.join("exports");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    pub fn get(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }
    pub fn active(&self) -> &Profile {
        self.get(&self.settings.active_profile)
            .unwrap_or(&self.profiles[0])
    }
    fn path(&self, id: &str) -> Result<PathBuf, String> {
        if valid_id(id) {
            Ok(self.root.join("profils").join(format!("{id}.json")))
        } else {
            Err("Identifiant de profil invalide.".into())
        }
    }
    fn history_dir(&self, id: &str) -> Result<PathBuf, String> {
        if valid_id(id) {
            Ok(self.root.join("historique").join(id))
        } else {
            Err("Identifiant de profil invalide.".into())
        }
    }

    pub fn save_settings(&mut self, s: Settings) -> Result<(), String> {
        s.validate()?;
        let mut disk = s.clone();
        if let Some(id) = self
            .wanted
            .as_ref()
            .filter(|_| s.active_profile == NATIVE_ID)
        {
            disk.active_profile.clone_from(id);
        }
        let text = serde_json::to_string_pretty(&disk).map_err(|e| e.to_string())?;
        let aside = self.put(&self.root.join("parametres.json"), &text)?;
        self.say_aside("Le fichier des paramètres", aside);
        self.settings = s;
        Ok(())
    }
    /// Choix explicite d'un profil : il remplace aussi celui qui n'avait pas pu être chargé.
    pub fn choose(&mut self, id: &str) -> Result<(), String> {
        let before = self.wanted.take();
        let mut s = self.settings.clone();
        s.active_profile = id.into();
        self.save_settings(s).inspect_err(|_| self.wanted = before)
    }

    /// Le profil B devient actif et l'actif devient B, en une seule écriture : jamais l'un sans l'autre.
    pub fn swap(&mut self) -> Result<Profile, String> {
        const NONE: &str = "Choisissez d’abord un profil B : page Profils, « Essayer en B ».";
        let now = self.settings.active_profile.clone();
        let b = self.settings.compare_profile.as_ref();
        let b = b.filter(|b| **b != now).and_then(|b| self.get(b));
        let b = b.cloned().ok_or(NONE)?;
        let before = self.wanted.take();
        let mut s = self.settings.clone();
        s.active_profile.clone_from(&b.id);
        s.compare_profile = Some(now);
        self.save_settings(s)
            .inspect_err(|_| self.wanted = before)?;
        Ok(b)
    }

    pub fn save(&mut self, mut p: Profile) -> Result<Profile, String> {
        p.name = p.name.trim().into();
        p.validate().map_err(|e| e.join("\n"))?;
        if p.is_locked() {
            return Err("Le profil Native est verrouillé. Dupliquez-le pour le modifier.".into());
        }
        let old = self.get(&p.id).cloned();
        if let Some(o) = &old {
            if o.name != p.name {
                p.name = self.free_name(&p.name, &p.id);
            }
            p.builtin = o.builtin;
            self.archive(o)?;
        }
        p.updated_at = now_ms();
        let path = self.path(&p.id)?;
        let aside = self.put(&path, &p.to_json())?;
        self.unread.retain(|u| !u.eq_ignore_ascii_case(&p.id));
        self.say_aside(&format!("Le profil « {} »", p.name), aside);
        self.put_in_list(p.clone());
        Ok(p)
    }

    fn archive(&self, p: &Profile) -> Result<(), String> {
        let dir = self.history_dir(&p.id)?;
        fs::create_dir_all(&dir).map_err(|e| format!("Historique inaccessible : {e}"))?;
        // Après un enregistrement refusé, cette version y est déjà : la répéter chasserait les anciennes.
        if let Some(last) = self.history(&p.id)?.first() {
            let text = fs::read_to_string(dir.join(format!("{}.json", last.rev)));
            if text.is_ok_and(|t| t == p.to_json()) {
                return Ok(());
            }
        }
        // Toujours après la dernière version : si l'heure du PC recule, celle-ci passerait sinon pour la plus
        // ancienne et serait effacée aussitôt.
        let last = self.history(&p.id)?.first().map_or(0, |r| r.saved_at);
        let at = now_ms().max(last.saturating_add(1));
        write_atomic(&dir.join(format!("{at}.json")), &p.to_json())?;
        let revs = self.history(&p.id)?;
        for r in revs.iter().skip(HISTORY) {
            let _ = fs::remove_file(dir.join(format!("{}.json", r.rev)));
        }
        Ok(())
    }

    /// Révisions, de la plus récente à la plus ancienne.
    pub fn history(&self, id: &str) -> Result<Vec<Revision>, String> {
        let mut v: Vec<Revision> = fs::read_dir(self.history_dir(id)?)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let rev = e.path().file_stem()?.to_str()?.to_string();
                Some(Revision {
                    saved_at: rev.parse().ok()?,
                    rev,
                })
            })
            .collect();
        v.sort_by_key(|r| std::cmp::Reverse(r.saved_at));
        Ok(v)
    }

    /// Dernière version saine gardée dans l'historique.
    fn last_kept(&self, id: &str) -> Option<(u64, Profile)> {
        let revs = self.history(id).ok()?;
        revs.iter()
            .find_map(|r| Some((r.saved_at, self.revision(id, &r.rev).ok()?)))
    }

    /// Profils supprimés que l'historique garde encore, du plus récent au plus ancien.
    pub fn deleted(&self) -> Vec<Deleted> {
        let dirs = fs::read_dir(self.root.join("historique"));
        let mut v: Vec<Deleted> = dirs
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let id = e.file_name().to_str()?.to_string();
                // Un fichier présent mais pas chargé (bloqué, plus récent) n'est pas un profil supprimé.
                if self.get(&id).is_some() || self.path(&id).ok()?.exists() {
                    return None;
                }
                let (saved_at, p) = self.last_kept(&id)?;
                let name = p.name;
                Some(Deleted { id, name, saved_at })
            })
            .collect();
        v.sort_by_key(|d| std::cmp::Reverse(d.saved_at));
        v
    }

    /// Remet un profil supprimé dans la liste, avec son historique. Il ne devient pas actif.
    pub fn undelete(&mut self, id: &str) -> Result<Profile, String> {
        if self.get(id).is_some() || self.path(id)?.exists() {
            return Err("Ce profil est déjà là.".into());
        }
        if self.profiles.len() >= MAX_PROFILES {
            return Err(FULL.into());
        }
        let (_, mut p) = self
            .last_kept(id)
            .ok_or("Ce profil n’est plus dans l’historique.")?;
        p.id = id.into();
        p.builtin = false;
        p.name = self.free_name(&p.name, id);
        self.save(p)
    }

    pub fn revision(&self, id: &str, rev: &str) -> Result<Profile, String> {
        if rev.is_empty() || !rev.bytes().all(|b| b.is_ascii_digit()) {
            return Err("Révision invalide.".into());
        }
        let text = fs::read_to_string(self.history_dir(id)?.join(format!("{rev}.json")))
            .map_err(|_| "Révision introuvable.".to_string())?;
        Profile::from_json(&text).map_err(|e| e.join("\n"))
    }

    pub fn restore(&mut self, id: &str, rev: &str) -> Result<Profile, String> {
        let mut p = self.revision(id, rev)?;
        p.id = id.into();
        self.save(p)
    }

    /// Remet un profil fourni à son état d'origine (l'état courant part dans l'historique).
    pub fn reset_builtin(&mut self, id: &str) -> Result<Profile, String> {
        let p = builtin_profiles()
            .into_iter()
            .find(|p| p.id == id)
            .ok_or("Ce profil n’est pas fourni avec VECTOR.")?;
        self.save(p)
    }

    fn fresh_id(&self, name: &str) -> String {
        let base: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let base = base
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        // Noms réservés par Windows : « nul.json » n'est pas un vrai fichier.
        let reserved = ["con", "prn", "aux", "nul"].contains(&base.as_str())
            || (base.len() == 4
                && (base.starts_with("com") || base.starts_with("lpt"))
                && base.ends_with(|c: char| c.is_ascii_digit()));
        let base = if reserved {
            format!("profil-{base}")
        } else {
            base
        };
        let base: String = if base.is_empty() {
            "profil".into()
        } else {
            base.chars().take(40).collect()
        };
        (1..)
            .map(|i| {
                if i == 1 {
                    base.clone()
                } else {
                    format!("{base}-{i}")
                }
            })
            // Un historique orphelin appartient à un profil supprimé : ne pas en hériter.
            // Un fichier présent mais non chargé ne doit pas être écrasé.
            .find(|id| {
                self.get(id).is_none()
                    && !self.root.join("historique").join(id).exists()
                    && !self
                        .root
                        .join("profils")
                        .join(format!("{id}.json"))
                        .exists()
            })
            .unwrap_or(base)
    }

    pub fn create(&mut self, from: &str, name: &str) -> Result<Profile, String> {
        let p = self
            .get(from)
            .cloned()
            .ok_or("Profil source introuvable.")?;
        self.add(p, &self.free_name(name.trim(), ""))
    }

    /// Enregistre des réglages en cours comme nouveau profil, en une seule fois : rien ne reste à moitié créé.
    pub fn save_as(&mut self, p: Profile, name: &str) -> Result<Profile, String> {
        let name = self.free_name(name.trim(), "");
        self.add(p, &name)
    }

    pub fn import(&mut self, text: &str) -> Result<Profile, String> {
        let p = Profile::from_json(text).map_err(|e| e.join("\n"))?;
        let name = self.free_name(&p.name, "");
        self.add(p, &name)
    }

    /// Ajoute un profil retrouvé, sous son nom exact : une reprise recommencée doit le reconnaître.
    pub(crate) fn recover(&mut self, p: Profile) -> Result<Profile, String> {
        let name = p.name.clone();
        self.add(p, &name)
    }

    /// « Nom », puis « Nom (2) » : deux profils de même nom seraient impossibles à distinguer dans la liste.
    /// Le profil `own` ne se gêne pas lui-même.
    fn free_name(&self, name: &str, own: &str) -> String {
        let taken = |n: &str| {
            self.profiles
                .iter()
                .any(|p| p.id != own && p.name.to_lowercase() == n.to_lowercase())
        };
        if !taken(name) {
            return name.into();
        }
        (2..)
            .map(|i| numbered(name, i))
            .find(|n| !taken(n))
            .unwrap_or_else(|| name.into())
    }

    fn add(&mut self, mut p: Profile, name: &str) -> Result<Profile, String> {
        if self.profiles.len() >= MAX_PROFILES {
            return Err(FULL.into());
        }
        p.name = name.trim().into();
        p.id = self.fresh_id(&p.name);
        p.builtin = false;
        self.save(p)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let p = self.get(id).cloned().ok_or("Profil introuvable.")?;
        if p.builtin || p.is_locked() {
            return Err("Les profils fournis ne peuvent pas être supprimés.".into());
        }
        // L'historique garde la dernière version : une suppression reste récupérable, par `undelete`.
        self.archive(&p)?;
        let mut s = self.settings.clone();
        if s.active_profile == id {
            s.active_profile = NATIVE_ID.into();
        }
        if s.compare_profile.as_deref() == Some(id) {
            s.compare_profile = None;
        }
        s.rules.retain(|r| r.profile != id);
        // Une coupure entre les deux laisse au pire un profil présent mais inactif.
        let file = self.path(id)?;
        let before = self.settings.clone();
        self.save_settings(s)?;
        let gone = self.set_aside(&file).and_then(|aside| match aside {
            None => match fs::remove_file(&file) {
                Err(e) if e.kind() != ErrorKind::NotFound => {
                    Err(format!("Suppression impossible : {e}"))
                }
                _ => Ok(None),
            },
            a => Ok(a),
        });
        match gone {
            Ok(aside) => self.say_aside(&format!("Le profil « {} »", p.name), aside),
            Err(e) => {
                let _ = self.save_settings(before);
                return Err(e);
            }
        }
        self.known.remove(&file);
        self.profiles.retain(|q| q.id != id);
        Ok(())
    }

    pub fn export(&self, id: &str) -> Result<PathBuf, String> {
        let p = self.get(id).ok_or("Profil introuvable.")?;
        let text = p.to_json();
        // Un export sert parfois de sauvegarde : le suivant ne le remplace pas.
        let f = (1..)
            .map(|i| match i {
                1 => format!("{id}.vector.json"),
                i => format!("{id}-export{i}.vector.json"),
            })
            .map(|n| self.exports().join(n))
            .find(|f| !f.exists() || fs::read_to_string(f).is_ok_and(|t| t == text))
            .ok_or("Export impossible.")?;
        write_atomic(&f, &text)?;
        Ok(f)
    }

    pub fn export_text(&self, name: &str, text: &str) -> Result<PathBuf, String> {
        let f = self.exports().join(name);
        write_atomic(&f, text)?;
        Ok(f)
    }

    /// Dernière place de la vue compacte, telle que l'application l'a écrite.
    pub fn mini_place(&self) -> Option<String> {
        fs::read_to_string(self.root.join("compacte.json")).ok()
    }
    pub fn keep_mini_place(&self, text: &str) -> Result<(), String> {
        write_atomic(&self.root.join("compacte.json"), text)
    }

    fn draft_path(&self) -> PathBuf {
        self.root.join("brouillon.json")
    }
    /// Écrit ou efface la copie de secours des réglages non enregistrés : elle survit à un plantage ou à
    /// l'arrêt de Windows. Fournie sous forme de fonction : l'écriture ne bloque pas le reste des données.
    pub fn draft_writer(&self) -> impl Fn(Option<&Profile>) -> Result<(), String> + Send + 'static {
        let path = self.draft_path();
        let held = self.draft_held.clone();
        move |p| {
            if held.load(Ordering::Relaxed) {
                if path.exists() && set_apart(&path, "ecarte").is_none() {
                    return Err(
                        "Une ancienne copie de secours est bloquée par un autre programme.".into(),
                    );
                }
                held.store(false, Ordering::Relaxed);
            }
            match p {
                Some(p) => write_atomic(&path, &p.to_json()),
                None => match fs::remove_file(&path) {
                    Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
                    _ => Ok(()),
                },
            }
        }
    }
    /// Vrai si `p` porte d'autres réglages que le profil actif enregistré. La date ne compte pas.
    pub fn differs(&self, p: &Profile) -> bool {
        let mut a = self.active().clone();
        a.updated_at = p.updated_at;
        a != *p
    }
    /// Brouillon laissé par un arrêt brutal. Une copie inutilisable est mise de côté, jamais effacée.
    pub fn take_draft(&mut self) -> Option<Profile> {
        let path = self.draft_path();
        let found = match read_text(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return None,
            r => r.ok().and_then(|t| Profile::from_json(&t).ok()),
        };
        if found
            .as_ref()
            .is_some_and(|p| self.wanted.as_ref() == Some(&p.id))
        {
            // Son profil reviendra peut-être au prochain lancement : il l'attend, sauf nouveau brouillon d'ici là.
            self.draft_held.store(true, Ordering::Relaxed);
            return None;
        }
        if let Some(mut p) = found.filter(|p| p.id == self.active().id) {
            if !self.differs(&p) {
                let _ = fs::remove_file(&path); // déjà enregistré
                return None;
            }
            // Une autre date : le profil a été enregistré depuis, par une version qui ignorait cette copie.
            // Si le profil lui-même n'a pas pu être chargé, cette copie est au contraire le plus sûr.
            if p.updated_at == self.active().updated_at
                || self.unread.contains(&p.id)
                || self.rescued.contains(&p.id)
            {
                p.updated_at = self.active().updated_at;
                return Some(p);
            }
        }
        self.warnings.push(if let Some(name) = set_apart(&path, "ecarte") {
            format!("Des réglages non enregistrés n’ont pas pu être repris. Ils sont conservés sous « {name} ».")
        } else {
            self.draft_held.store(true, Ordering::Relaxed);
            "Des réglages non enregistrés n’ont pas pu être repris : leur fichier « brouillon.json » est bloqué par un autre programme. Il sera conservé à part.".into()
        });
        None
    }

    fn session_flag(&self) -> PathBuf {
        self.root.join("sortie-active")
    }
    /// Témoin présent tant que la sortie est active, pour détecter un plantage au lancement suivant.
    /// Fourni sous forme de fonction : le moteur le tient à jour lui-même, quel que soit le motif d'arrêt.
    pub fn output_marker(&self) -> impl Fn(bool) + Send + 'static {
        let f = self.session_flag();
        move |on| {
            let _ = if on {
                fs::write(&f, "1")
            } else {
                fs::remove_file(&f)
            };
        }
    }

    /// Journal local facultatif, limité à 512 Ko.
    pub fn log(&self, line: &str) {
        if !self.settings.logging {
            return;
        }
        let f = self.root.join("vector.log");
        if fs::metadata(&f).is_ok_and(|m| m.len() > 512 * 1024) {
            let _ = fs::rename(&f, self.root.join("vector.ancien.log"));
        }
        if let Ok(mut h) = fs::OpenOptions::new().create(true).append(true).open(&f) {
            let _ = writeln!(h, "{} {line}", now_ms());
        }
    }
}
