use std::fs;
use std::path::PathBuf;
use vector_engine::sauvegarde::Restored;
use vector_engine::store::*;

struct Dir(PathBuf);
impl Dir {
    fn new(n: &str) -> Self {
        let d = std::env::temp_dir().join(format!("vector-sauve-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        Self(d)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn rule(exe: &str, profile: &str) -> Rule {
    Rule {
        exe: exe.into(),
        profile: profile.into(),
    }
}
fn done(added: usize, present: usize, rules: usize, skipped: usize) -> Restored {
    Restored {
        added,
        present,
        rules,
        skipped,
    }
}

#[test]
fn un_autre_pc_retrouve_tout_et_recommencer_ne_double_rien() {
    let (a, b) = (Dir::new("source"), Dir::new("cible"));
    let mut s = Store::open(&a.0).unwrap();
    let mut mine = s.create("native", "Mon réglage").unwrap();
    mine.left.center.x = 0.02;
    mine.left.noise = 0.01;
    let mine = s.save(mine).unwrap();
    // Un profil fourni, modifié : il arrive à côté de l'original.
    let mut custom = s.get("custom").unwrap().clone();
    custom.right.noise = 0.02;
    s.save(custom).unwrap();
    let mut set = s.settings.clone();
    set.rules = vec![
        rule("jeu.exe", &mine.id),
        rule("autre.exe", "native"),
        rule("pris.exe", &mine.id),
    ];
    s.save_settings(set).unwrap();
    let text = fs::read_to_string(s.backup().unwrap().path).unwrap();

    let mut t = Store::open(&b.0).unwrap();
    // Le même nom existe déjà, avec un autre réglage : il n'est pas touché.
    let here = t.create("native", "Mon réglage").unwrap();
    let mut set = t.settings.clone();
    set.rules = vec![rule("PRIS.exe", "native")];
    t.save_settings(set).unwrap();
    let active = t.settings.active_profile.clone();
    let builtin = s
        .profiles
        .iter()
        .filter(|p| p.builtin && !p.is_locked())
        .count();
    assert_eq!(t.restore_backup(&text).unwrap(), done(2, builtin - 1, 2, 1));
    assert_eq!(t.get(&here.id).unwrap().left, here.left);
    let new = t
        .profiles
        .iter()
        .find(|p| p.name == "Mon réglage (2)")
        .unwrap();
    assert_eq!(new.left, mine.left);
    assert!(t
        .profiles
        .iter()
        .any(|p| p.name == "Custom (2)" && !p.builtin));
    assert_eq!(
        t.settings.rules,
        vec![
            rule("PRIS.exe", "native"),
            rule("jeu.exe", &new.id),
            rule("autre.exe", "native")
        ]
    );
    assert_eq!(t.settings.active_profile, active);

    let n = t.profiles.len();
    assert_eq!(t.restore_backup(&text).unwrap(), done(0, builtin + 1, 0, 1));
    assert_eq!(t.profiles.len(), n);
}

#[test]
fn une_sauvegarde_n_en_remplace_pas_une_autre() {
    let d = Dir::new("noms");
    let mut s = Store::open(&d.0).unwrap();
    let one = s.backup().unwrap().path;
    assert_eq!(s.backup().unwrap().path, one, "même contenu, même fichier");
    s.create("native", "Nouveau").unwrap();
    let two = s.backup().unwrap().path;
    assert_ne!(one, two);
    assert!(one.exists());
}

#[test]
fn un_seul_profil_invalide_et_rien_n_est_ajoute() {
    let d = Dir::new("refus");
    let mut s = Store::open(&d.0).unwrap();
    s.create("native", "Bon").unwrap();
    let text = fs::read_to_string(s.backup().unwrap().path).unwrap();
    s.delete("bon").unwrap();
    let n = s.profiles.len();
    let edit = |f: &dyn Fn(&mut serde_json::Value)| {
        let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
        f(&mut v);
        v.to_string()
    };
    let bad = [
        edit(&|v| {
            v["profiles"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({"schema": 2}))
        }),
        edit(&|v| v["version"] = 99.into()),
        edit(&|v| v["format"] = "autre".into()),
        text[..text.len() / 2].into(),
    ];
    for t in bad {
        assert!(s.restore_backup(&t).is_err());
        assert_eq!(s.profiles.len(), n);
    }
    assert_eq!(s.restore_backup(&text).unwrap().added, 1);
}

#[test]
fn un_profil_non_charge_est_signale() {
    let d = Dir::new("manque");
    drop(Store::open(&d.0).unwrap());
    fs::write(d.0.join("profils").join("futur.json"), r#"{"schema":99}"#).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert_eq!(s.backup().unwrap().missing, 1);
}

#[test]
fn un_nom_long_ne_se_double_pas() {
    let (a, b) = (Dir::new("long-a"), Dir::new("long-b"));
    let name = "é".repeat(58);
    let mut s = Store::open(&a.0).unwrap();
    let mut p = s.create("native", &name).unwrap();
    p.left.noise = 0.01;
    s.save(p).unwrap();
    let text = fs::read_to_string(s.backup().unwrap().path).unwrap();
    let mut t = Store::open(&b.0).unwrap();
    t.create("native", &name).unwrap();
    assert_eq!(t.restore_backup(&text).unwrap().added, 1);
    assert_eq!(t.restore_backup(&text).unwrap().added, 0);
}

#[test]
fn une_regle_fautive_ou_en_trop_ne_perd_pas_les_autres() {
    let d = Dir::new("regles");
    let mut s = Store::open(&d.0).unwrap();
    let text = fs::read_to_string(s.backup().unwrap().path).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut rules = vec![rule("jeu", "native"), rule("seul.exe", "absent")];
    rules.extend((0..51).map(|i| rule(&format!("jeu{i}.exe"), "native")));
    v["rules"] = serde_json::to_value(rules).unwrap();
    let r = s.restore_backup(&v.to_string()).unwrap();
    assert_eq!((r.rules, r.skipped), (50, 3));
    assert_eq!(s.settings.rules.len(), 50);
}
