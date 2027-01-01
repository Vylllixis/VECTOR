//! Résultats de calibration gardés sur ce PC, pour voir si un stick change avec le temps.
use crate::engine::Side;
use crate::store::{now_ms, read_text, write_atomic};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use vector_core::calib::Report;
use vector_core::Vec2;

/// Au-delà, la plus ancienne mesure part.
pub const MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub at: u64,
    pub side: Side,
    /// Modèle affiché par Windows, jamais un numéro de série.
    pub pad: String,
    pub center: Vec2,
    pub noise: f64,
    pub release: f64,
}

impl Entry {
    pub fn new(side: Side, pad: &str, r: &Report) -> Self {
        Self {
            at: now_ms(),
            side,
            pad: pad.chars().take(80).collect(),
            center: r.center,
            noise: r.rest.p99,
            release: r.release_error,
        }
    }
}

fn path(root: &Path) -> PathBuf {
    root.join("calibrations.json")
}

/// De la plus ancienne à la plus récente. Un fichier absent est un suivi vide ; un fichier illisible est une erreur.
pub fn list(root: &Path) -> Result<Vec<Entry>, String> {
    match read_text(&path(root)) {
        Ok(t) => serde_json::from_str(&t).map_err(|_| {
            "Suivi des calibrations illisible : il est laissé tel quel. Effacez-le pour repartir de zéro.".into()
        }),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("Suivi des calibrations inaccessible. Détail : {e}")),
    }
}

/// Ajoute une mesure. Un fichier illisible n'est jamais remplacé.
pub fn add(root: &Path, e: Entry) -> Result<Vec<Entry>, String> {
    let mut all = list(root)?;
    all.push(e);
    all.drain(..all.len().saturating_sub(MAX));
    let text = serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?;
    write_atomic(&path(root), &text)?;
    Ok(all)
}

pub fn clear(root: &Path) -> Result<(), String> {
    match std::fs::remove_file(path(root)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("Effacement impossible : {e}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("vector-suivi-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn entry(at: u64) -> Entry {
        Entry {
            at,
            side: Side::Left,
            pad: "Essai".into(),
            center: Vec2::new(0.01, -0.02),
            noise: 0.003,
            release: 0.004,
        }
    }

    #[test]
    fn les_mesures_se_relisent_dans_l_ordre_et_la_plus_ancienne_part() {
        let d = dir("ordre");
        assert_eq!(list(&d).unwrap(), vec![]);
        for i in 0..=MAX as u64 {
            add(&d, entry(i)).unwrap();
        }
        let all = list(&d).unwrap();
        assert_eq!(all.len(), MAX);
        assert_eq!(all[0], entry(1));
        assert_eq!(all[MAX - 1], entry(MAX as u64));
        clear(&d).unwrap();
        clear(&d).unwrap();
        assert_eq!(list(&d).unwrap(), vec![]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn un_fichier_illisible_n_est_jamais_remplace() {
        let d = dir("abime");
        std::fs::write(path(&d), "{").unwrap();
        assert!(list(&d).is_err());
        assert!(add(&d, entry(1)).is_err());
        assert_eq!(std::fs::read_to_string(path(&d)).unwrap(), "{");
        std::fs::remove_dir_all(d).unwrap();
    }
}
