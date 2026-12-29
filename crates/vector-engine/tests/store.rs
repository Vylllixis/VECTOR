use std::fs;
use std::path::PathBuf;
use vector_engine::store::*;

struct Dir(PathBuf);
impl Dir {
    fn new(n: &str) -> Self {
        let d = std::env::temp_dir().join(format!("vector-test-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        Self(d)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cycle_de_vie_d_un_profil() {
    let d = Dir::new("cycle");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("rl-square", "Mon réglage").unwrap();
    assert_eq!(p.id, "mon-r-glage");
    assert!(!p.builtin);
    p.left.saturation = 0.9;
    s.save(p.clone()).unwrap();
    let h = s.history(&p.id).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!(s.restore(&p.id, &h[0].rev).unwrap().left.saturation, 1.0);
    let f = s.export(&p.id).unwrap();
    let text = fs::read_to_string(f).unwrap();
    assert_eq!(s.import(&text).unwrap().id, "mon-r-glage-2");
    let mut set = s.settings.clone();
    set.active_profile = p.id.clone();
    s.save_settings(set).unwrap();
    s.delete(&p.id).unwrap();
    assert_eq!(s.settings.active_profile, "native");
    let s = Store::open(&d.0).unwrap();
    assert!(s.get("mon-r-glage-2").is_some() && s.get("mon-r-glage").is_none());
}

#[test]
fn protections() {
    let d = Dir::new("protections");
    let mut s = Store::open(&d.0).unwrap();
    let n = s.get("native").unwrap().clone();
    assert!(s.save(n).unwrap_err().contains("verrouillé"));
    assert!(s.delete("native").is_err() && s.delete("rl-square").is_err());
    assert!(s.history("../x").is_err() && s.revision("native", "../1").is_err());
    assert!(s.import("{}").is_err());
    // Un profil fourni modifié peut être remis à l'état d'origine.
    let mut c = s.get("custom").unwrap().clone();
    let orig = c.left.clone();
    c.left.invert_x = true;
    s.save(c).unwrap();
    assert_eq!(s.reset_builtin("custom").unwrap().left, orig);
    let mut bad = s.settings.clone();
    bad.rules = vec![Rule {
        exe: "C:\\x\\jeu.exe".into(),
        profile: "native".into(),
    }];
    assert!(s.save_settings(bad).is_err());
}

#[test]
fn fichiers_corrompus_conserves() {
    let d = Dir::new("corrompu");
    drop(Store::open(&d.0).unwrap());
    fs::write(d.0.join("parametres.json"), "{ cassé").unwrap();
    fs::write(d.0.join("profils/abc.json"), [0xff, 0x00]).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert_eq!(s.warnings.len(), 2);
    assert_eq!(s.settings, Settings::default());
    let kept = |p: &str| {
        fs::read_dir(d.0.join(p))
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains("illisible"))
    };
    assert!(kept("") && kept("profils"));
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
}

#[test]
fn plantage_detecte_et_historique_borne() {
    let d = Dir::new("plantage");
    let mut s = Store::open(&d.0).unwrap();
    s.output_marker()(true);
    let p = s.create("native", "x1").unwrap();
    for _ in 0..HISTORY + 5 {
        s.save(p.clone()).unwrap();
    }
    assert_eq!(s.history(&p.id).unwrap().len(), HISTORY);
    let s = Store::open(&d.0).unwrap();
    assert!(s.warnings[0].contains("lecture seule"));
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
}

#[test]
fn identifiants_jamais_herites_ni_reserves() {
    let d = Dir::new("ids");
    let mut s = Store::open(&d.0).unwrap();
    let a = s.create("native", "Test").unwrap();
    s.delete(&a.id).unwrap();
    let b = s.create("native", "Test").unwrap();
    assert_ne!(a.id, b.id);
    assert!(s.history(&b.id).unwrap().is_empty());
    let n = s.create("native", "nul").unwrap();
    assert_eq!(n.id, "profil-nul");
    s.save(n).unwrap();
}
