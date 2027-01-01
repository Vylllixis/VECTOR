//! Stockage local versionné : profils, historique et paramètres. Écritures atomiques.
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use vector_core::profile::{builtin_profiles, valid_id, NATIVE_ID};
use vector_core::Profile;

pub const HISTORY: usize = 20;
pub const MAX_PROFILES: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub active_profile: String,
    pub compare_profile: Option<String>,
    pub rate_hz: u32,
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
            accent: "#54D6FF".into(),
            motion: "system".into(),
            sidebar_collapsed: false,
            logging: false,
            auto_profiles: false,
            rules: Vec::new(),
            pad_3d: false,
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
        if self.rules.len() > 50
            || self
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
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Écrit à côté puis renomme : une coupure laisse l'ancien ou le nouveau fichier, jamais un mélange.
pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    let run = || -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    };
    run().map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Enregistrement impossible : {e}")
    })
}

/// Lit un texte. Un fichier tenu un instant par un autre programme (antivirus, synchronisation) est relu :
/// le croire absent ou abîmé ferait perdre son contenu au prochain enregistrement.
pub(crate) fn read_text(path: &Path) -> std::io::Result<String> {
    let mut tries = 0;
    loop {
        match fs::read_to_string(path) {
            Err(e)
                if tries < 10
                    && !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::InvalidData) =>
            {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            r => return r,
        }
    }
}

impl Store {
    pub fn open(root: &Path) -> Result<Self, String> {
        for d in ["profils", "historique", "exports"] {
            fs::create_dir_all(root.join(d))
                .map_err(|e| format!("Dossier de données inaccessible : {e}"))?;
        }
        let mut s = Self {
            root: root.into(),
            settings: Settings::default(),
            profiles: Vec::new(),
            warnings: Vec::new(),
            unread: Vec::new(),
        };
        let path = root.join("parametres.json");
        match read_text(&path) {
            Ok(text) => match serde_json::from_str::<Settings>(&text)
                .map_err(|e| e.to_string())
                .and_then(|v| v.validate().map(|()| v))
            {
                Ok(v) => s.settings = v,
                Err(_) => {
                    s.quarantine(&path, "Les paramètres étaient illisibles");
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) if e.kind() == ErrorKind::InvalidData => {
                s.quarantine(&path, "Les paramètres étaient illisibles");
            }
            // Démarrer quand même remplacerait les réglages par les valeurs par défaut.
            Err(e) => {
                return Err(format!(
                    "Vos réglages sont bloqués par un autre programme ou inaccessibles ({e}). Ils n’ont pas été modifiés. Fichier : {}",
                    path.display()
                ))
            }
        }
        s.load_profiles()?;
        if s.get(&s.settings.active_profile).is_none() {
            s.settings.active_profile = NATIVE_ID.into();
        }
        if s.session_flag().exists() {
            s.warnings.push("VECTOR s’est fermé alors que la sortie était active. La manette virtuelle a été retirée par Windows et l’application redémarre en lecture seule. Si un masquage HidHide était configuré, consultez la restauration dans Diagnostic.".into());
            let _ = fs::remove_file(s.session_flag());
        }
        Ok(s)
    }

    /// Met de côté un fichier illisible au lieu de le supprimer.
    fn quarantine(&mut self, path: &Path, what: &str) -> bool {
        let name = format!(
            "{}.illisible-{}",
            path.file_name().unwrap_or_default().to_string_lossy(),
            now_ms()
        );
        let kept = fs::rename(path, path.with_file_name(&name)).is_ok();
        self.warnings.push(if kept {
            format!("{what} : fichier conservé sous « {name} », valeurs par défaut appliquées.")
        } else {
            format!(
                "{what} : fichier bloqué ou protégé, laissé tel quel et ignoré pour cette session."
            )
        });
        kept
    }

    fn load_profiles(&mut self) -> Result<(), String> {
        let mut all = builtin_profiles();
        // Sans cette liste, un profil modifié passerait pour absent et finirait remplacé.
        let mut files: Vec<PathBuf> = fs::read_dir(self.root.join("profils"))
            .map_err(|e| format!("Dossier des profils inaccessible : {e}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .collect();
        files.sort();
        let id = |f: &Path| {
            f.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        };
        self.unread = files.iter().skip(MAX_PROFILES).map(|f| id(f)).collect();
        for f in files.into_iter().take(MAX_PROFILES) {
            let text = fs::metadata(&f)
                .ok()
                .filter(|m| m.len() <= vector_core::profile::MAX_JSON as u64)
                .and_then(|_| read_text(&f).ok());
            if text.as_deref().is_some_and(Profile::is_newer) {
                // Rien à réparer : il reviendra avec une version à jour.
                self.warnings.push(format!(
                    "Profil « {} » ignoré : il vient d’une version plus récente de VECTOR. Son fichier est conservé.",
                    id(&f)
                ));
                self.unread.push(id(&f));
                continue;
            }
            match text.and_then(|t| Profile::from_json(&t).ok()) {
                Some(p) if !p.is_locked() && f.file_stem().is_some_and(|s| s == p.id.as_str()) => {
                    match all.iter_mut().find(|q| q.id == p.id) {
                        Some(q) => *q = p,
                        None => all.push(p),
                    }
                }
                _ => {
                    if !self.quarantine(&f, &format!("Profil « {} » illisible", id(&f))) {
                        self.unread.push(id(&f));
                    }
                }
            }
        }
        self.profiles = all;
        Ok(())
    }

    /// Dossier des données, et celui des fichiers exportés.
    pub fn folder(&self) -> &Path {
        &self.root
    }
    pub fn exports(&self) -> PathBuf {
        self.root.join("exports")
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
        write_atomic(
            &self.root.join("parametres.json"),
            &serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?,
        )?;
        self.settings = s;
        Ok(())
    }

    pub fn save(&mut self, mut p: Profile) -> Result<Profile, String> {
        p.name = p.name.trim().into();
        p.validate().map_err(|e| e.join("\n"))?;
        if p.is_locked() {
            return Err("Le profil Native est verrouillé. Dupliquez-le pour le modifier.".into());
        }
        let old = self.get(&p.id).cloned();
        if let Some(o) = &old {
            p.builtin = o.builtin;
            self.archive(o)?;
        }
        p.updated_at = now_ms();
        let path = self.path(&p.id)?;
        let aside = self.set_aside(&p.id, &path)?;
        if let Err(e) = write_atomic(&path, &p.to_json()) {
            if let Some(a) = aside {
                let _ = fs::rename(a, &path); // rien n'a été enregistré : le fichier reprend sa place
            }
            return Err(e);
        }
        self.unread.retain(|u| !u.eq_ignore_ascii_case(&p.id));
        if let Some(a) = aside {
            self.warnings.push(format!(
                "Une autre version de « {} », non chargée au démarrage, est conservée sous « {} ».",
                p.name,
                a.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
        match self.profiles.iter_mut().find(|q| q.id == p.id) {
            Some(q) => *q = p.clone(),
            None => self.profiles.push(p.clone()),
        }
        Ok(p)
    }

    /// Range à part un fichier présent mais non chargé, avant d'écrire sous le même nom.
    fn set_aside(&self, id: &str, from: &Path) -> Result<Option<PathBuf>, String> {
        // Windows ne distingue pas les majuscules dans un nom de fichier.
        if !self.unread.iter().any(|u| u.eq_ignore_ascii_case(id)) || !from.exists() {
            return Ok(None);
        }
        let to = from.with_file_name(format!("{id}.json.ecarte-{}", now_ms()));
        fs::rename(from, &to).map_err(|e| {
            format!("Une version de ce profil n’a pas pu être lue au démarrage et reste bloquée. Rien n’a été enregistré, pour ne pas la remplacer : {e}")
        })?;
        Ok(Some(to))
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
        let mut at = now_ms();
        while dir.join(format!("{at}.json")).exists() {
            at += 1;
        }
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
        self.add(p, Some(name))
    }

    pub fn import(&mut self, text: &str) -> Result<Profile, String> {
        let p = Profile::from_json(text).map_err(|e| e.join("\n"))?;
        self.add(p, None)
    }

    fn add(&mut self, mut p: Profile, name: Option<&str>) -> Result<Profile, String> {
        if self.profiles.len() >= MAX_PROFILES {
            return Err("Nombre maximal de profils atteint.".into());
        }
        if let Some(n) = name {
            p.name = n.trim().into();
        }
        p.id = self.fresh_id(&p.name);
        p.builtin = false;
        self.save(p)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let p = self.get(id).cloned().ok_or("Profil introuvable.")?;
        if p.builtin || p.is_locked() {
            return Err("Les profils fournis ne peuvent pas être supprimés.".into());
        }
        // L'historique garde la dernière version : une suppression reste récupérable à la main.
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
        if let Err(e) = fs::remove_file(file) {
            let _ = self.save_settings(before);
            return Err(format!("Suppression impossible : {e}"));
        }
        self.profiles.retain(|q| q.id != id);
        Ok(())
    }

    pub fn export(&self, id: &str) -> Result<PathBuf, String> {
        let p = self.get(id).ok_or("Profil introuvable.")?;
        let f = self.root.join("exports").join(format!("{id}.vector.json"));
        write_atomic(&f, &p.to_json())?;
        Ok(f)
    }

    pub fn export_text(&self, name: &str, text: &str) -> Result<PathBuf, String> {
        let f = self.root.join("exports").join(name);
        write_atomic(&f, text)?;
        Ok(f)
    }

    fn draft_path(&self) -> PathBuf {
        self.root.join("brouillon.json")
    }
    /// Écrit ou efface la copie de secours des réglages non enregistrés : elle survit à un plantage ou à
    /// l'arrêt de Windows. Fournie sous forme de fonction : l'écriture ne bloque pas le reste des données.
    pub fn draft_writer(&self) -> impl Fn(Option<&Profile>) -> Result<(), String> + Send + 'static {
        let path = self.draft_path();
        move |p| match p {
            Some(p) => write_atomic(&path, &p.to_json()),
            None => match fs::remove_file(&path) {
                Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            },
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
        if let Some(mut p) = found.filter(|p| p.id == self.active().id) {
            if !self.differs(&p) {
                let _ = fs::remove_file(&path); // déjà enregistré
                return None;
            }
            // Une autre date : le profil a été enregistré depuis, par une version qui ignorait cette copie.
            // Si le profil lui-même n'a pas pu être chargé, cette copie est au contraire le plus sûr.
            if p.updated_at == self.active().updated_at || self.unread.contains(&p.id) {
                p.updated_at = self.active().updated_at;
                return Some(p);
            }
        }
        let name = format!("brouillon.json.ecarte-{}", now_ms());
        if fs::rename(&path, path.with_file_name(&name)).is_ok() {
            self.warnings.push(format!(
                "Des réglages non enregistrés n’ont pas pu être repris. Ils sont conservés sous « {name} »."
            ));
        }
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
