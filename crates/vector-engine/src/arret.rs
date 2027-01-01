//! Trace locale d'une erreur interne : sans console, sa cause disparaîtrait avec la fenêtre.
//! Le texte de l'erreur n'est pas gardé, car il peut recopier un nom ou un chemin.
use crate::store::{now_ms, write_atomic};
use serde::{Deserialize, Serialize};
use std::fs;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Fil dont l'arrêt compte le plus : il tient la sortie vers les jeux.
pub const ENGINE_THREAD: &str = "vector-moteur";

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
/// Celle du moteur la remplace, car les autres fils survivent à la leur.
pub fn watch(dir: &Path, version: &'static str) {
    let file = current(dir);
    let (noted, engine_noted) = (AtomicBool::new(false), AtomicBool::new(false));
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("?");
        let engine = name == ENGINE_THREAD;
        let first = !noted.swap(true, Ordering::AcqRel);
        if (engine && !engine_noted.swap(true, Ordering::AcqRel)) || first {
            let c = Crash {
                version: version.into(),
                thread: name.into(),
                place: info.location().map_or_else(|| "?".into(), place),
                at_ms: now_ms(),
            };
            if let Ok(t) = serde_json::to_string_pretty(&c) {
                let file = file.clone();
                let write = move || {
                    let _ = write_atomic(&file, &t);
                };
                if engine {
                    // Le moteur doit d'abord remettre la manette au neutre : il n'attend pas le disque.
                    let _ = std::thread::Builder::new().spawn(write);
                } else {
                    write();
                }
            }
        }
        before(info);
    }));
}

/// Au lancement : vrai si le précédent a connu une erreur interne. Sa trace est gardée pour le diagnostic.
pub fn take(dir: &Path) -> bool {
    fs::rename(current(dir), previous(dir)).is_ok()
}

/// Dernière erreur interne connue, et si elle date de ce lancement.
pub fn last(dir: &Path) -> Option<(Crash, bool)> {
    let now = read(&current(dir)).map(|c| (c, true));
    now.or_else(|| Some((read(&previous(dir))?, false)))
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
        let (c, now) = last(&dir).unwrap();
        assert!(now);
        assert_eq!(
            (c.version.as_str(), c.thread.as_str()),
            ("9.9.9", "premier")
        );
        assert!(c.place.contains("src/arret.rs:"), "{}", c.place);
        // L'arrêt du moteur compte plus que l'erreur d'un fil qui a survécu.
        let t = std::thread::Builder::new().name(ENGINE_THREAD.into());
        let _ = t.spawn(|| panic!("nom-secret")).unwrap().join();
        let noted = || last(&dir).is_some_and(|(c, _)| c.thread == ENGINE_THREAD);
        for _ in 0..200 {
            if noted() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(noted());
        let c = last(&dir).unwrap().0;
        assert!(take(&dir) && !take(&dir));
        assert_eq!(last(&dir), Some((c, false)));
        let _ = fs::remove_dir_all(&dir);
    }
}
