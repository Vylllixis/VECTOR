//! Tous les profils dans un seul fichier, pour changer de PC ou en garder une copie.
use crate::store::{write_atomic, Rule, Store, MAX_PROFILES};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use vector_core::profile::NATIVE_ID;
use vector_core::Profile;

const FORMAT: &str = "vector-sauvegarde";
const VERSION: u32 = 1;
/// Bien plus que 200 profils ordinaires.
const MAX_TEXT: usize = 16 << 20;

#[derive(Serialize, Deserialize)]
struct Backup {
    format: String,
    version: u32,
    /// Lus un par un par `Profile::from_json`, qui valide et convertit les anciens formats.
    profiles: Vec<serde_json::Value>,
    #[serde(default)]
    rules: Vec<Rule>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub added: usize,
    /// Profils déjà présents à l'identique.
    pub present: usize,
    /// Programmes associés ajoutés.
    pub rules: usize,
}

/// Le même réglage, sous le même nom ou sous ce nom numéroté par un import précédent.
fn same(a: &Profile, b: &Profile) -> bool {
    let named = a.name == b.name
        || a.name
            .strip_prefix(&b.name)
            .and_then(|r| r.strip_prefix(" (")?.strip_suffix(')'))
            .is_some_and(|n| n.parse::<u32>().is_ok());
    named
        && a.description == b.description
        && a.left == b.left
        && a.right == b.right
        && a.lt == b.lt
        && a.rt == b.rt
        && a.buttons == b.buttons
}

impl Store {
    /// Écrit tous les profils enregistrés, sauf Native, et les programmes associés. Une sauvegarde n'en remplace jamais une autre.
    pub fn backup(&self) -> Result<PathBuf, String> {
        let profiles = self.profiles.iter().filter(|p| !p.is_locked());
        let b = Backup {
            format: FORMAT.into(),
            version: VERSION,
            profiles: profiles
                .map(serde_json::to_value)
                .collect::<Result<_, _>>()
                .map_err(|e| e.to_string())?,
            rules: self.settings.rules.clone(),
        };
        let text = serde_json::to_string_pretty(&b).map_err(|e| e.to_string())?;
        let f = (1..)
            .map(|i| match i {
                1 => "sauvegarde.json".into(),
                i => format!("sauvegarde-{i}.json"),
            })
            .map(|n: String| self.exports().join(n))
            .find(|f| !f.exists() || fs::read_to_string(f).is_ok_and(|t| t == text))
            .ok_or("Sauvegarde impossible.")?;
        write_atomic(&f, &text)?;
        Ok(f)
    }

    /// Ajoute ce qui manque, sans rien remplacer. Tout est vérifié avant la première écriture.
    pub fn restore_backup(&mut self, text: &str) -> Result<Restored, String> {
        if text.len() > MAX_TEXT {
            return Err("Fichier trop volumineux pour une sauvegarde.".into());
        }
        let b: Backup = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|_| "Cette sauvegarde est abîmée ou incomplète. Rien n’a été ajouté.")?;
        if b.format != FORMAT {
            return Err("Ce fichier n’est pas une sauvegarde VECTOR.".into());
        }
        if b.version > VERSION {
            return Err("Cette sauvegarde vient d’une version plus récente : mettez VECTOR à jour pour l’ouvrir.".into());
        }
        let mut list = Vec::new();
        for v in &b.profiles {
            let p = Profile::from_json(&v.to_string())
                .map_err(|e| format!("{} Rien n’a été ajouté.", e.join("\n")))?;
            list.push(p);
        }
        // Ancien identifiant vers celui d'ici : les programmes associés suivent leur profil.
        let mut ids = HashMap::from([(NATIVE_ID.to_string(), NATIVE_ID.to_string())]);
        let mut missing = Vec::new();
        for p in list {
            match self.profiles.iter().find(|q| same(q, &p)) {
                Some(q) => {
                    ids.insert(p.id, q.id.clone());
                }
                None => missing.push(p),
            }
        }
        let present = b.profiles.len() - missing.len();
        if self.profiles.len() + missing.len() > MAX_PROFILES {
            return Err(format!("{MAX_PROFILES} profils au maximum : il faut de la place pour {} de plus. Rien n’a été ajouté.", missing.len()));
        }
        let mut added = 0;
        for p in missing {
            let new = self.import(&p.to_json()).map_err(|e| {
                format!("{e}\nProfils ajoutés avant l’arrêt : {added}. Recommencer n’en crée pas en double.")
            })?;
            ids.insert(p.id, new.id);
            added += 1;
        }
        let mut s = self.settings.clone();
        let before = s.rules.len();
        for r in b.rules {
            let known = s.rules.iter().any(|q| q.exe.eq_ignore_ascii_case(&r.exe));
            if let (false, Some(id)) = (known || s.rules.len() >= 50, ids.get(&r.profile)) {
                s.rules.push(Rule {
                    exe: r.exe,
                    profile: id.clone(),
                });
            }
        }
        let rules = s.rules.len() - before;
        if rules > 0 {
            self.save_settings(s)
                .map_err(|e| format!("{e}\nProfils ajoutés : {added}, sans leurs programmes."))?;
        }
        Ok(Restored {
            added,
            present,
            rules,
        })
    }
}
