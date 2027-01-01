//! Reprise d'un ancien dossier `data`, rangé à côté de l'exécutable avant la version 0.3.0.
//! Tout est copié, rien n'est déplacé ni effacé : l'ancien dossier reste utilisable tel quel.
use crate::store::{read_text, write_atomic, Store};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use vector_core::Profile;

/// Dossiers déjà repris, un chemin par ligne : une seconde reprise ferait revenir des profils supprimés depuis.
const DONE: &str = "reprises.txt";

/// Copie les données de `old` vers `root`. Renvoie les messages à montrer, vide s'il n'y avait rien à faire.
///
/// Un fichier déjà présent dans `root` n'est jamais remplacé. Un profil du même nom mais différent est
/// ajouté à part. Une reprise incomplète est retentée au lancement suivant, sans créer de doublon.
pub fn take_over(old: &Path, root: &Path) -> Vec<String> {
    let known = old.join("parametres.json").is_file() || old.join("profils").is_dir();
    let id = old.to_string_lossy().into_owned();
    if !known || same(old, root) {
        return Vec::new();
    }
    // Illisible n'est pas vide : recommencer ferait revenir des profils supprimés.
    let list = match read_text(&root.join(DONE)) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(_) => return Vec::new(),
    };
    if list.lines().any(|l| l == id) {
        return Vec::new();
    }
    let mut notes = Vec::new();
    let mut told = match copy_all(old, root, &mut notes) {
        Ok((n, bad)) => {
            // Un marqueur non écrit ne fait que retenter une copie sans effet.
            let _ = write_atomic(&root.join(DONE), &format!("{list}{id}\n"));
            let s = if n > 1 { "s" } else { "" };
            let mut v = vec![format!("Vos données viennent d’être copiées dans le dossier utilisateur ({n} profil{s} repris). L’ancien dossier « data » est conservé, mais n’est plus utilisé.")];
            if !bad.is_empty() {
                v.push(format!("Illisibles, et restés seulement dans l’ancien dossier : {}.", bad.join(", ")));
            }
            v
        }
        Err(e) => vec![format!("L’ancien dossier « data » n’a pas pu être copié en entier : {e}. Il est intact, VECTOR réessaiera au prochain lancement.")],
    };
    told.append(&mut notes);
    told
}

fn same(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

fn copy_all(
    old: &Path,
    root: &Path,
    notes: &mut Vec<String>,
) -> Result<(usize, Vec<String>), String> {
    for d in ["profils", "historique", "exports"] {
        fs::create_dir_all(root.join(d)).map_err(|e| e.to_string())?;
    }
    let mut count = 0;
    let mut apart = Vec::new();
    let mut bad = Vec::new();
    let mut blocked = None;
    for f in files(&old.join("profils"))? {
        let to = root.join("profils").join(f.file_name().unwrap_or_default());
        let id = f.file_stem().unwrap_or_default();
        if !to.exists() {
            // Un historique sans profil : repris une première fois, puis supprimé par l'utilisateur.
            if root.join("historique").join(id).is_dir() {
                continue;
            }
            // Rangé sous un autre nom que le sien : ajouté à part, sinon une reprise retentée le doublerait.
            let other = f
                .extension()
                .is_some_and(|e| e == "json")
                .then(|| read_text(&f).ok())
                .flatten();
            if let Some(p) = other
                .and_then(|t| Profile::from_json(&t).ok())
                .filter(|p| !id.eq_ignore_ascii_case(&p.id))
            {
                apart.push(p);
                continue;
            }
            if let Err(e) = copy(&f, &to) {
                blocked = Some(e);
                continue;
            }
            count += usize::from(f.extension().is_some_and(|e| e == "json"));
            // L'historique suit son profil ; celui d'un profil déjà présent ici n'est pas mélangé.
            copy_dir(
                &old.join("historique").join(id),
                &root.join("historique").join(id),
            )?;
        } else if f.extension().is_some_and(|e| e == "json") {
            // Un fichier bloqué rend la reprise incomplète : elle sera retentée.
            let text = match read_text(&f) {
                Err(e) if e.kind() != ErrorKind::InvalidData => {
                    blocked = Some(e.to_string());
                    continue;
                }
                t => t.unwrap_or_default(),
            };
            match Profile::from_json(&text) {
                Ok(p) => apart.push(p),
                Err(_) => bad.push(
                    f.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                ),
            }
        }
    }
    copy_dir(&old.join("exports"), &root.join("exports"))?;
    for name in ["parametres.json", "vector.log", "vector.ancien.log"] {
        let (from, to) = (old.join(name), root.join(name));
        if from.is_file() && !to.exists() {
            copy(&from, &to)?;
        }
    }
    if !apart.is_empty() {
        let mut s = Store::open(root)?;
        // Ce que cette ouverture met de côté ne sera plus annoncé par la suivante.
        notes.append(&mut s.warnings);
        for p in apart {
            if !s.profiles.iter().any(|q| content(q) == content(&p)) {
                s.import(&p.to_json())?;
                count += 1;
            }
        }
    }
    blocked.map_or(Ok((count, bad)), Err)
}

/// Profil sans ce qui change d'une copie à l'autre.
fn content(p: &Profile) -> Profile {
    Profile {
        id: String::new(),
        builtin: false,
        updated_at: 0,
        ..p.clone()
    }
}

/// Fichiers ordinaires d'un dossier, liens exclus. Un dossier absent est vide.
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut v = Vec::new();
    for e in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        if e.file_type().is_ok_and(|t| t.is_file()) {
            v.push(e.path());
        }
    }
    v.sort();
    Ok(v)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    let list = files(from)?;
    if !list.is_empty() {
        fs::create_dir_all(to).map_err(|e| e.to_string())?;
    }
    for f in list {
        let t = to.join(f.file_name().unwrap_or_default());
        if !t.exists() {
            copy(&f, &t)?;
        }
    }
    Ok(())
}

/// Copie à côté puis renomme : une coupure ne laisse pas de fichier tronqué sous son vrai nom.
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let tmp = to.with_extension("tmp");
    fs::copy(from, &tmp)
        .and_then(|_| fs::rename(&tmp, to))
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })
}
