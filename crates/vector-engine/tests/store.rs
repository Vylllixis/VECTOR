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
fn un_nom_deja_pris_recoit_un_numero() {
    let d = Dir::new("noms-uniques");
    let mut s = Store::open(&d.0).unwrap();
    assert_eq!(s.create("native", "Duel").unwrap().name, "Duel");
    let mut p = s.create("native", " Duel ").unwrap();
    assert_eq!(p.name, "Duel (2)");
    // Il ne se compte pas lui-même, et la casse ne suffit pas à distinguer deux noms.
    p.name = "duel".into();
    p = s.save(p).unwrap();
    assert_eq!(p.name, "duel (2)");
    // Renommé comme un autre : suffixe. Enregistré sans changer de nom : rien ne bouge.
    p.name = "Native".into();
    let p = s.save(p).unwrap();
    assert_eq!(p.name, "Native (2)");
    assert_eq!(s.save(p).unwrap().name, "Native (2)");
}

#[test]
fn etat_des_donnees_en_nombres() {
    let d = Dir::new("etat");
    let n = {
        let mut s = Store::open(&d.0).unwrap();
        s.create("native", "Secret").unwrap();
        let h = s.health();
        assert_eq!((h.unread, h.set_aside), (0, 0));
        h.profiles
    };
    fs::write(d.0.join("profils").join("abime.json"), "{").unwrap();
    fs::write(d.0.join("parametres.json"), "{").unwrap();
    let h = Store::open(&d.0).unwrap().health();
    assert_eq!((h.profiles, h.set_aside), (n, 2));
    assert!(!serde_json::to_string(&h).unwrap().contains("Secret"));
}

#[test]
fn heure_du_pc_qui_recule_sans_perte_d_historique() {
    let d = Dir::new("heure");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Duel").unwrap();
    // Vingt versions enregistrées pendant que l'horloge avançait d'un jour.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let dir = d.0.join("historique").join("duel");
    fs::create_dir_all(&dir).unwrap();
    for i in 0..20 {
        let at = now.as_millis() as u64 + 86_400_000 + i;
        fs::write(dir.join(format!("{at}.json")), p.to_json()).unwrap();
    }
    p.left.saturation = 0.8;
    p = s.save(p).unwrap();
    p.left.saturation = 0.6;
    s.save(p).unwrap();
    let h = s.history("duel").unwrap();
    assert_eq!(h.len(), 20);
    assert_eq!(s.revision("duel", &h[0].rev).unwrap().left.saturation, 0.8);
    // Profil abîmé : c'est bien la dernière version qui revient.
    fs::write(d.0.join("profils").join("duel.json"), "{").unwrap();
    let s = Store::open(&d.0).unwrap();
    assert_eq!(s.get("duel").unwrap().left.saturation, 0.8);
}

#[test]
fn imports_de_meme_nom_distingues() {
    let d = Dir::new("noms");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Ami").unwrap();
    assert_eq!(s.import(&p.to_json()).unwrap().name, "Ami (2)");
    assert_eq!(s.import(&p.to_json()).unwrap().name, "Ami (3)");
    // Un espace invisible ne cache pas le conflit.
    p.name = "Ami ".into();
    assert_eq!(s.import(&p.to_json()).unwrap().name, "Ami (4)");
    // Nom déjà à la limite : raccourci, jamais refusé.
    p.name = "é".repeat(60);
    assert_eq!(s.import(&p.to_json()).unwrap().name, p.name);
    let n = s.import(&p.to_json()).unwrap().name;
    assert!(n.chars().count() == 60 && n.ends_with(" (2)"), "{n}");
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

fn hold(path: &std::path::Path) -> fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    // Aucun partage, comme un antivirus ou un outil de synchronisation pendant sa lecture.
    fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(path)
        .unwrap()
}

#[test]
fn fichier_tenu_un_instant_relu_sans_perte() {
    let d = Dir::new("tenu");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Précieux").unwrap();
    let mut set = s.settings.clone();
    set.rate_hz = 500;
    s.save_settings(set).unwrap();
    let files = [
        hold(&d.0.join("parametres.json")),
        hold(&d.0.join("profils").join(format!("{}.json", p.id))),
    ];
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(350));
        drop(files);
    });
    let s = Store::open(&d.0).unwrap();
    t.join().unwrap();
    assert_eq!(s.settings.rate_hz, 500);
    assert!(s.get(&p.id).is_some() && s.warnings.is_empty());
}

#[test]
fn reglages_bloques_jamais_ecrases() {
    let d = Dir::new("bloque");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Précieux").unwrap();
    let mut set = s.settings.clone();
    set.rate_hz = 500;
    s.save_settings(set).unwrap();
    let path = d.0.join("parametres.json");
    let lock = hold(&path);
    assert!(Store::open(&d.0).is_err_and(|e| e.contains("n’ont pas été modifiés")));
    drop(lock);
    // Un profil bloqué n'est ni perdu, ni remplacé par un nouveau du même nom.
    let file = d.0.join("profils").join(format!("{}.json", p.id));
    let before = fs::read(&file).unwrap();
    let lock = hold(&file);
    let mut s = Store::open(&d.0).unwrap();
    assert!(s.get(&p.id).is_none() && s.warnings[0].contains("laissé tel quel"));
    assert_ne!(s.create("native", "Précieux").unwrap().id, p.id);
    drop(lock);
    assert_eq!(fs::read(&file).unwrap(), before);
    let s = Store::open(&d.0).unwrap();
    assert!(s.get(&p.id).is_some() && s.settings.rate_hz == 500);
}

#[test]
fn reglages_non_textuels_conserves_a_part() {
    let d = Dir::new("binaire");
    drop(Store::open(&d.0).unwrap());
    fs::write(d.0.join("parametres.json"), [0xff, 0xfe, 0x00]).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert!(s.warnings.len() == 1 && s.warnings[0].contains("illisible-"));
}

#[test]
fn profil_d_une_version_plus_recente_laisse_intact() {
    let d = Dir::new("recent");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Futur").unwrap();
    let file = d.0.join("profils").join(format!("{}.json", p.id));
    let mut v: serde_json::Value = serde_json::from_str(&p.to_json()).unwrap();
    v["schema"] = 99.into();
    v["inconnu"] = true.into();
    fs::write(&file, v.to_string()).unwrap();
    let mut s = Store::open(&d.0).unwrap();
    assert!(s.get(&p.id).is_none() && s.warnings[0].contains("plus récente"));
    assert_ne!(s.create("native", "Futur").unwrap().id, p.id);
    assert_eq!(fs::read_to_string(&file).unwrap(), v.to_string());
}

#[test]
fn brouillon_retrouve_seulement_s_il_sert() {
    let d = Dir::new("brouillon");
    let file = d.0.join("brouillon.json");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Essai").unwrap();
    let mut set = s.settings.clone();
    set.active_profile = p.id.clone();
    s.save_settings(set).unwrap();
    assert!(s.take_draft().is_none());
    let mut b = p.clone();
    b.left.saturation = 0.8;
    let write = s.draft_writer();
    write(Some(&b)).unwrap();
    let mut s = Store::open(&d.0).unwrap();
    assert_eq!(s.take_draft().unwrap(), b);
    assert_eq!(s.active(), &p, "le profil enregistré n'a pas changé");
    // Seule la date diffère : déjà enregistré.
    let mut same = p.clone();
    same.updated_at += 1;
    assert!(!s.differs(&same) && s.differs(&b));
    write(Some(&same)).unwrap();
    assert!(s.take_draft().is_none() && !file.exists() && s.warnings.is_empty());
    write(None).unwrap();
    // Un effacement refusé se voit : l'appelant réessaie.
    fs::create_dir(&file).unwrap();
    assert!(write(None).is_err());
}

#[test]
fn brouillon_inutilisable_mis_de_cote() {
    let d = Dir::new("brouillon-ecarte");
    let file = d.0.join("brouillon.json");
    let mut s = Store::open(&d.0).unwrap();
    let other = s.create("native", "Autre").unwrap().to_json();
    let newer = other.replacen("\"schema\": ", "\"schema\": 9", 1);
    assert!(vector_core::Profile::is_newer(&newer));
    for (i, text) in ["{", &newer, &other].into_iter().enumerate() {
        fs::write(&file, text).unwrap();
        assert!(s.take_draft().is_none() && !file.exists());
        assert_eq!(s.warnings.len(), i + 1);
        let name = s.warnings[i].split(['«', '»']).nth(1).unwrap().trim();
        assert_eq!(fs::read_to_string(d.0.join(name)).unwrap(), text);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn profil_fourni_non_charge_jamais_remplace() {
    let d = Dir::new("fourni");
    let mut s = Store::open(&d.0).unwrap();
    let mut mine = s.get("rl-square").unwrap().clone();
    mine.left.saturation = 0.7;
    let mine = s.save(mine).unwrap();
    let file = d.0.join("profils").join("rl-square.json");
    let text = mine.to_json().replacen("\"schema\": ", "\"schema\": 9", 1);
    fs::write(&file, &text).unwrap();
    // Trop récent : la version d'usine est proposée, puis enregistrée par l'utilisateur.
    let mut s = Store::open(&d.0).unwrap();
    let factory = s.get("rl-square").unwrap().clone();
    assert_ne!(factory.left.saturation, 0.7);
    s.warnings.clear();
    // Écriture refusée : le fichier d'origine reprend sa place.
    let block = file.with_extension("tmp");
    fs::create_dir(&block).unwrap();
    assert!(s.save(factory.clone()).is_err() && s.warnings.is_empty());
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    fs::remove_dir(&block).unwrap();
    s.save(factory).unwrap();
    assert!(s.warnings[0].contains("conservée sous"));
    let kept: Vec<String> = fs::read_dir(d.0.join("profils"))
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains("ecarte"))
        .map(|e| fs::read_to_string(e.path()).unwrap())
        .collect();
    assert_eq!(kept, [text]);
}

#[test]
fn echecs_repetes_sans_perte() {
    let d = Dir::new("echecs");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Essai").unwrap();
    let file = d.0.join("profils").join(format!("{}.json", p.id));
    // Un dossier à la place du fichier temporaire : l'écriture échoue, pas l'historique.
    let block = file.with_extension("tmp");
    fs::create_dir(&block).unwrap();
    for _ in 0..30 {
        assert!(s.save(p.clone()).is_err());
    }
    assert_eq!(s.history(&p.id).unwrap().len(), 1);
    fs::remove_dir(&block).unwrap();
    // Paramètres refusés : la suppression est annulée en entier.
    let block = d.0.join("parametres.tmp");
    fs::create_dir(&block).unwrap();
    assert!(s.delete(&p.id).is_err());
    assert!(s.get(&p.id).is_some() && file.exists());
    assert!(Store::open(&d.0).unwrap().get(&p.id).is_some());
    fs::remove_dir(&block).unwrap();
    s.delete(&p.id).unwrap();
    assert!(s.get(&p.id).is_none() && !file.exists());
}

#[test]
fn brouillon_plus_vieux_que_le_profil_mis_de_cote() {
    let d = Dir::new("brouillon-vieux");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Essai").unwrap();
    let mut set = s.settings.clone();
    set.active_profile = p.id.clone();
    s.save_settings(set).unwrap();
    let mut b = p.clone();
    b.left.saturation = 0.8;
    s.draft_writer()(Some(&b)).unwrap();
    let mut newer = p.clone();
    newer.left.saturation = 0.9;
    std::thread::sleep(std::time::Duration::from_millis(5));
    s.save(newer).unwrap();
    assert!(s.take_draft().is_none());
    assert!(s.warnings[0].contains("conservés"));
}

#[cfg(windows)]
#[test]
fn profil_bloque_garde_son_brouillon_et_son_fichier() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Dir::new("fourni-bloque");
    let mut s = Store::open(&d.0).unwrap();
    let mut mine = s.get("rl-square").unwrap().clone();
    mine.left.saturation = 0.7;
    let mine = s.save(mine).unwrap();
    let mut set = s.settings.clone();
    set.active_profile = mine.id.clone();
    s.save_settings(set).unwrap();
    let mut b = mine.clone();
    b.left.saturation = 0.8;
    s.draft_writer()(Some(&b)).unwrap();
    let file = d.0.join("profils").join("rl-square.json");
    // Aucun partage : ni lecture, ni renommage possibles, comme pendant une analyse antivirus.
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&file)
        .unwrap();
    let mut s = Store::open(&d.0).unwrap();
    let draft = s.take_draft().unwrap();
    assert_eq!(draft.left.saturation, 0.8);
    assert!(s.save(draft.clone()).unwrap_err().contains("bloquée"));
    drop(held);
    assert_eq!(fs::read_to_string(&file).unwrap(), mine.to_json());
    s.save(draft).unwrap();
    assert_eq!(s.get("rl-square").unwrap().left.saturation, 0.8);
}

/// Fichiers du dossier dont le nom contient `mark`, avec leur contenu.
fn apart(dir: &std::path::Path, mark: &str) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(mark))
        .map(|e| fs::read_to_string(e.path()).unwrap())
        .collect()
}

#[test]
fn modification_exterieure_jamais_ecrasee() {
    let d = Dir::new("exterieur");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    let dir = d.0.join("profils");
    let file = dir.join("duel.json");
    // Modifié dans un autre programme pendant que VECTOR est ouvert, puis enregistré ici.
    fs::write(&file, "ailleurs").unwrap();
    s.save(p.clone()).unwrap();
    assert_eq!(apart(&dir, "ecarte"), ["ailleurs"]);
    assert!(s.warnings[0].contains("en dehors de VECTOR"));
    // Sans changement extérieur, rien n'est mis de côté.
    s.save(p.clone()).unwrap();
    assert!(s.warnings.len() == 1 && apart(&dir, "ecarte").len() == 1);
    std::thread::sleep(std::time::Duration::from_millis(5));
    fs::write(&file, "encore").unwrap();
    s.delete(&p.id).unwrap();
    assert!(!file.exists() && apart(&dir, "ecarte").contains(&"encore".to_string()));
    fs::write(d.0.join("parametres.json"), "{}").unwrap();
    s.save_settings(s.settings.clone()).unwrap();
    assert_eq!(apart(&d.0, "ecarte"), ["{}"]);
}

#[test]
fn vibrations_du_jeu_actives_dans_un_ancien_fichier_et_choix_garde() {
    let d = Dir::new("vibrations");
    let mut s = Store::open(&d.0).unwrap();
    let mut set = s.settings.clone();
    (set.rumble, set.rate_hz) = (false, 500);
    s.save_settings(set).unwrap();
    let path = d.0.join("parametres.json");
    assert!(!Store::open(&d.0).unwrap().settings.rumble);
    // Fichier écrit avant la 0.17 : le réglage n'y est pas, les autres restent.
    let mut v: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    v.as_object_mut().unwrap().remove("rumble").unwrap();
    fs::write(&path, v.to_string()).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert!(s.settings.rumble && s.settings.rate_hz == 500 && s.warnings.is_empty());
}

#[test]
fn profil_supprime_retrouve_avec_son_historique() {
    let d = Dir::new("supprimes");
    let mut s = Store::open(&d.0).unwrap();
    assert!(s.deleted().is_empty());
    let a = s.create("native", "Duel").unwrap();
    let mut p = a.clone();
    p.left.noise = 0.02;
    s.save(p.clone()).unwrap();
    let b = s.create("native", "Autre").unwrap();
    s.delete(&a.id).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    s.delete(&b.id).unwrap();
    let names = |s: &Store| s.deleted().into_iter().map(|x| x.name).collect::<Vec<_>>();
    assert_eq!(names(&s), ["Autre", "Duel"], "le plus récent d'abord");
    // Un nouveau profil a pris le nom entre-temps, et la dernière version gardée est abîmée.
    let other = s.create("native", "duel").unwrap();
    assert_ne!(other.id, a.id);
    let dir = d.0.join("historique").join(&a.id);
    fs::write(dir.join("99999999999999.json"), "{").unwrap();
    let mut s = Store::open(&d.0).unwrap();
    let back = s.undelete(&a.id).unwrap();
    assert_eq!(
        (back.id.as_str(), back.name.as_str()),
        (a.id.as_str(), "Duel (2)")
    );
    assert_eq!(back.left.noise, 0.02);
    assert!(s.history(&a.id).unwrap().len() >= 2);
    assert_eq!(names(&s), ["Autre"]);
    assert_eq!(s.settings.active_profile, "native");
    assert!(s.undelete(&a.id).is_err(), "déjà revenu");
    assert!(s.undelete("../x").is_err() && s.undelete("inconnu").is_err());
    // Présent sur le disque mais illisible à ce lancement : ce n'est pas une suppression.
    fs::write(d.0.join("profils").join(format!("{}.json", b.id)), "{").unwrap();
    assert!(s.deleted().is_empty() && s.undelete(&b.id).is_err());
    assert_eq!(
        Store::open(&d.0).unwrap().get(&a.id).unwrap().left.noise,
        0.02
    );
}

#[test]
fn reglages_en_cours_enregistres_sous_un_nouveau_nom() {
    let d = Dir::new("sous");
    let mut s = Store::open(&d.0).unwrap();
    let a = s.create("native", "Duel").unwrap();
    let mut draft = a.clone();
    draft.left.noise = 0.03;
    let b = s.save_as(draft.clone(), " duel ").unwrap();
    assert_eq!((b.name.as_str(), b.left.noise), ("duel (2)", 0.03));
    assert_ne!(b.id, a.id);
    assert_eq!(s.get(&a.id).unwrap().left.noise, a.left.noise, "l'original");
    assert!(s.history(&b.id).unwrap().is_empty());
    // Depuis Native, verrouillé, la copie est modifiable. Un refus ne laisse rien dans la liste.
    let mut native = s.get("native").unwrap().clone();
    native.left.noise = 0.03;
    assert!(!s.save_as(native, "Libre").unwrap().builtin);
    let before = s.profiles.len();
    assert!(s.save_as(draft, "  ").is_err());
    assert_eq!(s.profiles.len(), before);
}

#[test]
fn dossier_des_exports_efface_puis_recree() {
    let d = Dir::new("exports");
    let s = Store::open(&d.0).unwrap();
    let dir = d.0.join("exports");
    fs::remove_dir_all(&dir).unwrap();
    assert!(s.export("native").unwrap().exists());
    fs::remove_dir_all(&dir).unwrap();
    assert!(s.export_text("diagnostic.txt", "x").unwrap().exists());
    fs::remove_dir_all(&dir).unwrap();
    assert!(s.backup().unwrap().path.exists());
}

#[test]
fn nouveautes_proposees_apres_une_mise_a_jour_seulement() {
    let d = Dir::new("vues");
    let seen = |text: Option<&str>| {
        if let Some(t) = text {
            fs::write(d.0.join("parametres.json"), t).unwrap();
        }
        Store::open(&d.0).unwrap().settings.seen_version
    };
    assert_eq!(seen(None), env!("CARGO_PKG_VERSION"), "installation neuve");
    assert_eq!(
        seen(Some(r#"{"version":1}"#)),
        "",
        "fichier d'avant la 0.10"
    );
    // Un thème inconnu, d'une version plus récente, ne fait perdre que lui.
    let odd = r##"{"version":1,"theme":"rose","accent":"#FFA86B"}"##;
    fs::write(d.0.join("parametres.json"), odd).unwrap();
    let s = Store::open(&d.0).unwrap().settings;
    assert_eq!((s.theme.as_str(), s.accent.as_str()), ("vector", "#FFA86B"));
    assert_eq!(s.seen_version, "");
}

#[test]
fn echange_du_profil_actif_et_du_profil_b() {
    let d = Dir::new("echange");
    let mut s = Store::open(&d.0).unwrap();
    assert!(s.swap().unwrap_err().contains("profil B"), "sans profil B");
    let p = s.create("native", "Duel").unwrap();
    let mut set = s.settings.clone();
    set.compare_profile = Some(p.id.clone());
    s.save_settings(set).unwrap();
    for (active, other) in [(p.id.as_str(), "native"), ("native", p.id.as_str())] {
        assert_eq!(s.swap().unwrap().id, active);
        let kept = Store::open(&d.0).unwrap().settings;
        assert_eq!(kept.active_profile, active);
        assert_eq!(kept.compare_profile.as_deref(), Some(other));
    }
    // B supprimé, ou égal à l'actif : rien ne change.
    for b in ["native", "disparu"] {
        let mut set = s.settings.clone();
        set.compare_profile = Some(b.into());
        s.save_settings(set).unwrap();
        assert!(s.swap().is_err());
        assert_eq!(s.settings.active_profile, "native");
    }
}

#[test]
fn profil_actif_bloque_reste_choisi() {
    let d = Dir::new("choix");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    s.choose(&p.id).unwrap();
    let file = d.0.join("profils/duel.json");
    let lock = hold(&file);
    let mut s = Store::open(&d.0).unwrap();
    assert_eq!(s.settings.active_profile, "native");
    assert!(s.warnings.iter().any(|w| w.contains("Native est utilisé")));
    // Changer une couleur ne fait pas oublier le profil.
    let mut set = s.settings.clone();
    set.accent = "#FFA86B".into();
    s.save_settings(set).unwrap();
    drop(lock);
    let mut s = Store::open(&d.0).unwrap();
    assert_eq!(s.settings.active_profile, p.id);
    assert_eq!(s.settings.accent, "#FFA86B");
    // Choisir Native, en revanche, le remplace vraiment.
    let lock = hold(&file);
    s = Store::open(&d.0).unwrap();
    s.choose("native").unwrap();
    drop(lock);
    assert_eq!(Store::open(&d.0).unwrap().settings.active_profile, "native");
}

#[test]
fn parametres_repares_champ_par_champ() {
    let d = Dir::new("repares");
    drop(Store::open(&d.0).unwrap());
    let path = d.0.join("parametres.json");
    let text = r##"{"accent":"#FFA86B","rateHz":1500,"motion":null,"inconnu":1,
        "rules":[{"exe":"un.exe","profile":"native"},{"exe":"deux.exe"},{"exe":"trois.exe","profile":"native"}]}"##;
    fs::write(&path, text).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert_eq!(s.settings.accent, "#FFA86B");
    assert_eq!(
        (s.settings.rate_hz, s.settings.motion.as_str()),
        (1000, "system")
    );
    let exes: Vec<_> = s.settings.rules.iter().map(|r| r.exe.as_str()).collect();
    assert_eq!(exes, ["un.exe", "trois.exe"]);
    assert!(s.warnings.len() == 1 && s.warnings[0].contains("fréquence de lecture"));
    assert_eq!(apart(&d.0, "illisible"), [text]);
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
    // L'en-tête invisible ajouté par le Bloc-notes ne compte pas comme une erreur.
    fs::write(&path, "\u{feff}{\"accent\":\"#FFA86B\"}").unwrap();
    let s = Store::open(&d.0).unwrap();
    assert!(s.settings.accent == "#FFA86B" && s.warnings.is_empty());
}

#[test]
fn copie_manuelle_ajoutee_a_la_liste() {
    let d = Dir::new("copie");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Duel").unwrap();
    let dir = d.0.join("profils");
    fs::write(dir.join("duel - identique.json"), p.to_json()).unwrap();
    p.left.saturation = 0.8;
    fs::write(dir.join("duel - Copie.json"), p.to_json()).unwrap();
    p.left.saturation = 0.7;
    fs::write(dir.join("duel - Copie 2.json"), p.to_json()).unwrap();
    let s = Store::open(&d.0).unwrap();
    // Deux copies différentes : deux noms différents, les deux réglages gardés.
    let copy = |n: &str| {
        let q = s.profiles.iter().find(|q| q.name == n).unwrap();
        (q.id.clone(), q.left.saturation)
    };
    let mut both = [copy("Duel (2)"), copy("Duel (3)")];
    both.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!([both[0].1, both[1].1], [0.7, 0.8]);
    assert_ne!(both[0].0, both[1].0);
    assert_eq!(s.get("duel").unwrap().left.saturation, 1.0);
    assert_eq!(apart(&dir, "ecarte").len(), 3);
    let again = Store::open(&d.0).unwrap();
    assert!(again.warnings.is_empty() && again.profiles.len() == s.profiles.len());
}

#[test]
fn profil_abime_repris_de_son_historique() {
    let d = Dir::new("repris");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Duel").unwrap();
    p.left.saturation = 0.8;
    p = s.save(p).unwrap();
    p.left.saturation = 0.6;
    s.save(p).unwrap();
    s.choose("duel").unwrap();
    fs::write(d.0.join("profils/duel.json"), "{").unwrap();
    let s = Store::open(&d.0).unwrap();
    assert_eq!(s.active().left.saturation, 0.8);
    assert!(s.warnings.len() == 1 && s.warnings[0].contains("historique"));
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
}

#[test]
fn nombreux_fichiers_en_cause_un_seul_message() {
    let d = Dir::new("groupe");
    drop(Store::open(&d.0).unwrap());
    for i in 0..8 {
        fs::write(d.0.join(format!("profils/p{i}.json")), "{").unwrap();
    }
    let s = Store::open(&d.0).unwrap();
    assert!(s.warnings.len() == 1 && s.warnings[0].starts_with("8 fichiers"));
}

#[test]
fn brouillon_bloque_conserve_avant_le_suivant() {
    let d = Dir::new("brouillon-bloque");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    let file = d.0.join("brouillon.json");
    fs::write(&file, "précieux").unwrap();
    let lock = hold(&file);
    let write = s.draft_writer();
    assert!(s.take_draft().is_none() && s.warnings[0].contains("bloqué"));
    assert!(write(Some(&p)).is_err());
    drop(lock);
    write(Some(&p)).unwrap();
    assert_eq!(apart(&d.0, "ecarte"), ["précieux"]);
    assert_eq!(fs::read_to_string(&file).unwrap(), p.to_json());
}

#[test]
fn un_export_ne_remplace_pas_le_precedent() {
    let d = Dir::new("export");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Duel").unwrap();
    let a = s.export(&p.id).unwrap();
    assert_eq!(s.export(&p.id).unwrap(), a);
    p.left.saturation = 0.8;
    s.save(p.clone()).unwrap();
    assert_ne!(s.export(&p.id).unwrap(), a);
}

#[test]
fn reprise_de_l_historique_retentee_si_l_ecriture_echoue() {
    let d = Dir::new("repris-echec");
    let mut s = Store::open(&d.0).unwrap();
    let mut p = s.create("native", "Duel").unwrap();
    p.left.saturation = 0.8;
    s.save(p).unwrap();
    s.choose("duel").unwrap();
    let file = d.0.join("profils/duel.json");
    fs::write(&file, "{").unwrap();
    let block = file.with_extension("tmp");
    fs::create_dir(&block).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert!(s.settings.active_profile == "duel" && s.warnings[0].contains("réessaiera"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "{");
    fs::remove_dir(&block).unwrap();
    assert!(Store::open(&d.0).unwrap().warnings[0].contains("conservé sous"));
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
}

#[test]
fn profil_actif_disparu_annonce_une_seule_fois() {
    let d = Dir::new("disparu");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    s.choose(&p.id).unwrap();
    fs::remove_file(d.0.join("profils/duel.json")).unwrap();
    let s = Store::open(&d.0).unwrap();
    assert!(s.warnings.len() == 1 && s.warnings[0].contains("n’existe plus"));
    assert!(Store::open(&d.0).unwrap().warnings.is_empty());
}

#[test]
fn profil_personnel_bloque_retrouve_son_brouillon() {
    let d = Dir::new("perso-bloque");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    s.choose(&p.id).unwrap();
    let mut b = p.clone();
    b.left.saturation = 0.8;
    s.draft_writer()(Some(&b)).unwrap();
    let lock = hold(&d.0.join("profils/duel.json"));
    assert!(Store::open(&d.0).unwrap().take_draft().is_none());
    drop(lock);
    assert_eq!(Store::open(&d.0).unwrap().take_draft(), Some(b));
}

#[test]
fn ecriture_retentee_si_le_fichier_est_tenu_un_instant() {
    use std::os::windows::fs::OpenOptionsExt;
    let d = Dir::new("ecriture-tenue");
    let mut s = Store::open(&d.0).unwrap();
    let p = s.create("native", "Duel").unwrap();
    // Lecture partagée, mais pas le remplacement : le cas courant d'un antivirus.
    let f = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(d.0.join("profils/duel.json"))
        .unwrap();
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(80));
        drop(f);
    });
    s.save(p).unwrap();
    t.join().unwrap();
}
