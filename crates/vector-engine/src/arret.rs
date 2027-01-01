//! Trace locale d'une erreur interne : sans console, sa cause disparaîtrait avec la fenêtre.
//! Le texte de l'erreur n'est pas gardé, car il peut recopier un nom ou un chemin.
use crate::store::{now_ms, write_atomic};
use serde::{Deserialize, Serialize};
use std::fs;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Crash {
    pub version: String,
    pub thread: String,
    /// Fichier et ligne du code source, sans dossier de compilation.
    pub place: String,
    pub at_ms: u64,
}

fn current(dir: &Path) -> PathBuf {
    dir.join("dernier-arret.json")
}
fn previous(dir: &Path) -> PathBuf {
    dir.join("arret-precedent.json")
}
fn read(f: &Path) -> Option<Crash> {
    serde_json::from_str(&fs::read_to_string(f).ok()?).ok()
}

/// Trois derniers éléments du chemin : assez pour trouver le fichier, sans le dossier de quelqu'un.
fn place(l: &Location) -> String {
    let parts: Vec<_> = l.file().split(['/', '\\']).collect();
    let end = &parts[parts.len().saturating_sub(3)..];
    format!("{}:{}", end.join("/"), l.line())
}

/// Note la première erreur interne du lancement : les suivantes n'en sont souvent que la conséquence.
pub fn watch(dir: &Path, version: &'static str) {
    let file = current(dir);
    let noted = AtomicBool::new(false);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !noted.swap(true, Ordering::AcqRel) {
            let c = Crash {
                version: version.into(),
                thread: std::thread::current().name().unwrap_or("?").into(),
                place: info.location().map_or_else(|| "?".into(), place),
                at_ms: now_ms(),
            };
            if let Ok(t) = serde_json::to_string_pretty(&c) {
                let _ = write_atomic(&file, &t);
            }
        }
        before(info);
    }));
}

/// Au lancement : vrai si le précédent a connu une erreur interne. Sa trace est gardée pour le diagnostic.
pub fn take(dir: &Path) -> bool {
    fs::rename(current(dir), previous(dir)).is_ok()
}

/// Dernière erreur interne connue, de ce lancement ou d'un précédent.
pub fn last(dir: &Path) -> Option<Crash> {
    read(&current(dir)).or_else(|| read(&previous(dir)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erreur_interne_notee_sans_son_texte_puis_signalee_une_fois() {
        let dir = std::env::temp_dir().join(format!("vector-arret-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!(!take(&dir) && last(&dir).is_none());
        watch(&dir, "9.9.9");
        for name in ["premier", "second"] {
            let t = std::thread::Builder::new().name(name.into());
            let _ = t.spawn(|| panic!("nom-secret")).unwrap().join();
        }
        let text = fs::read_to_string(current(&dir)).unwrap();
        assert!(!text.contains("nom-secret"));
        let c = last(&dir).unwrap();
        assert_eq!(
            (c.version.as_str(), c.thread.as_str()),
            ("9.9.9", "premier")
        );
        assert!(c.place.contains("src/arret.rs:"), "{}", c.place);
        assert!(take(&dir) && !take(&dir));
        assert_eq!(last(&dir), Some(c));
        let _ = fs::remove_dir_all(&dir);
    }
}
