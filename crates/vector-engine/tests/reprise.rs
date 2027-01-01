use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use vector_engine::reprise::take_over;
use vector_engine::store::Store;

struct Dir(PathBuf);
impl Dir {
    fn new(n: &str) -> Self {
        let d = std::env::temp_dir().join(format!("vector-reprise-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Self(d)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Contenu complet d'un dossier, pour prouver que l'original n'a pas bougé.
fn snapshot(d: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut m = BTreeMap::new();
    for e in fs::read_dir(d).unwrap().flatten() {
        if e.path().is_dir() {
            m.extend(snapshot(&e.path()));
        } else {
            m.insert(e.path(), fs::read(e.path()).unwrap());
        }
    }
    m
}

/// Ancien dossier avec un profil modifié deux fois, actif, et un réglage de cadence.
fn old_data(d: &Path) {
    let mut s = Store::open(d).unwrap();
    let mut p = s.create("rl-square", "Duel").unwrap();
    p.left.saturation = 0.9;
    s.save(p).unwrap();
    let mut set = s.settings.clone();
    (set.active_profile, set.rate_hz) = ("duel".into(), 500);
    s.save_settings(set).unwrap();
}

#[test]
fn copie_tout_sans_toucher_a_l_original() {
    let d = Dir::new("copie");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let before = snapshot(&old);
    let msg = take_over(&old, &new);
    assert_eq!(msg.len(), 1);
    assert!(msg[0].contains("1 profil repris"), "{}", msg[0]);
    assert_eq!(snapshot(&old), before);

    let mut s = Store::open(&new).unwrap();
    assert_eq!(s.settings.active_profile, "duel");
    assert_eq!(s.settings.rate_hz, 500);
    assert_eq!(s.active().left.saturation, 0.9);
    assert_eq!(s.history("duel").unwrap().len(), 1);

    // Un profil supprimé ensuite ne revient pas au lancement suivant.
    s.delete("duel").unwrap();
    assert!(take_over(&old, &new).is_empty());
    assert!(Store::open(&new).unwrap().get("duel").is_none());
}

#[test]
fn ne_remplace_jamais_les_donnees_presentes() {
    let d = Dir::new("conflit");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let mut s = Store::open(&new).unwrap();
    let mut p = s.create("precision", "Duel").unwrap();
    p.left.saturation = 0.7;
    s.save(p).unwrap();
    let mut set = s.settings.clone();
    set.rate_hz = 2000;
    s.save_settings(set).unwrap();

    take_over(&old, &new);
    let s = Store::open(&new).unwrap();
    assert_eq!(s.settings.rate_hz, 2000);
    assert_eq!(s.get("duel").unwrap().left.saturation, 0.7);
    assert_eq!(s.get("duel-2").unwrap().left.saturation, 0.9);
    assert_eq!(s.history("duel").unwrap().len(), 1, "historiques mélangés");
}

#[test]
fn reprise_interrompue_sans_doublon() {
    let d = Dir::new("interrompue");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let mut s = Store::open(&new).unwrap();
    s.create("precision", "Duel").unwrap();
    take_over(&old, &new);
    let n = Store::open(&new).unwrap().profiles.len();
    // Coupure avant l'écriture du marqueur : la copie recommence.
    fs::remove_file(new.join("reprises.txt")).unwrap();
    take_over(&old, &new);
    assert_eq!(Store::open(&new).unwrap().profiles.len(), n);
}

#[test]
fn ignore_un_dossier_etranger_ou_identique() {
    let d = Dir::new("etranger");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    assert!(take_over(&old, &new).is_empty());
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("autre.txt"), "x").unwrap();
    assert!(take_over(&old, &new).is_empty());
    assert!(!new.exists());
    old_data(&old);
    assert!(take_over(&old, &old).is_empty());
}

#[test]
fn profil_illisible_annonce_et_marqueur_bloque_respecte() {
    let d = Dir::new("abime");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let mut s = Store::open(&new).unwrap();
    s.create("precision", "Duel").unwrap();
    fs::write(old.join("profils").join("duel.json"), "{").unwrap();
    // Liste des reprises illisible : on ne recommence pas à l'aveugle.
    let list = new.join("reprises.txt");
    fs::create_dir(&list).unwrap();
    assert!(take_over(&old, &new).is_empty());
    fs::remove_dir(&list).unwrap();
    let msg = take_over(&old, &new);
    assert!(msg.len() == 2 && msg[1].contains("duel.json"), "{msg:?}");
}

#[cfg(windows)]
#[test]
fn reprise_bloquee_ne_ramene_pas_un_profil_supprime() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Dir::new("bloquee");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let mut s = Store::open(&old).unwrap();
    s.create("precision", "Zone").unwrap();
    let mut s = Store::open(&new).unwrap();
    s.create("native", "Duel").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(old.join("profils").join("duel.json"))
        .unwrap();
    assert!(take_over(&old, &new)[0].contains("réessaiera"));
    // Le fichier bloqué n'a pas empêché de reprendre le suivant.
    let mut s = Store::open(&new).unwrap();
    s.delete("zone").unwrap();
    assert!(take_over(&old, &new)[0].contains("réessaiera"));
    assert!(Store::open(&new).unwrap().get("zone").is_none());
    drop(held);
    take_over(&old, &new);
    let s = Store::open(&new).unwrap();
    assert!(s.get("zone").is_none() && s.get("duel-2").is_some());
}

#[test]
fn copie_manuelle_reprise_une_seule_fois() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Dir::new("copie-manuelle");
    let (old, new) = (d.0.join("data"), d.0.join("VECTOR"));
    old_data(&old);
    let mut p = Store::open(&old).unwrap().active().clone();
    p.left.saturation = 0.7;
    fs::write(old.join("profils/duel - Copie.json"), p.to_json()).unwrap();
    // Un autre fichier bloqué rend la reprise incomplète : elle est retentée à chaque lancement.
    fs::write(old.join("profils/tenu.json"), "{}").unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(old.join("profils/tenu.json"))
        .unwrap();
    for _ in 0..3 {
        take_over(&old, &new);
        let s = Store::open(&new).unwrap();
        let n = s
            .profiles
            .iter()
            .filter(|q| q.left.saturation == 0.7)
            .count();
        assert_eq!(n, 1);
    }
    drop(lock);
}
