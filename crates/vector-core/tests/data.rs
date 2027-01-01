use vector_core::calib::*;
use vector_core::profile::*;
use vector_core::sim::*;
use vector_core::stats::*;
use vector_core::*;

#[test]
fn profils_fournis_valides_et_aller_retour_json() {
    let all = builtin_profiles();
    assert_eq!(all.len(), 8);
    for p in all {
        assert_eq!(Profile::from_json(&p.to_json()).unwrap(), p);
    }
}

#[test]
fn profils_invalides_refuses() {
    let good = builtin_profiles().remove(0).to_json();
    let edit = |f: &dyn Fn(&mut serde_json::Value)| {
        let mut v: serde_json::Value = serde_json::from_str(&good).unwrap();
        f(&mut v);
        Profile::from_json(&v.to_string())
    };
    assert!(edit(&|_| {}).is_ok());
    assert!(Profile::from_json("").is_err());
    assert!(Profile::from_json("[]").is_err());
    // Un fichier piégé ne choisit ni la taille ni la mise en page du message d'erreur.
    let trap = format!("{{\"schema\":{SCHEMA},\"{}\":1}}", "a\\n".repeat(20_000));
    let e = Profile::from_json(&trap).unwrap_err().join("");
    assert!(e.chars().count() < 200 && !e.contains('\n'), "{e}");
    assert!(Profile::from_json("{\"schema\":1}").is_err());
    assert!(Profile::from_json(&"x".repeat(MAX_JSON + 1)).is_err());
    assert!(edit(&|v| v["schema"] = 99.into()).is_err());
    assert!(edit(&|v| v["id"] = "../../evil".into()).is_err());
    assert!(edit(&|v| v["name"] = "".into()).is_err());
    assert!(edit(&|v| v["inconnu"] = 1.into()).is_err());
    assert!(edit(&|v| v["buttons"] = serde_json::json!([99])).is_err());
    assert!(edit(&|v| v["left"]["saturation"] = 7.into()).is_err());
    assert!(edit(&|v| v["left"]["output"]["radii"] = serde_json::json!([])).is_err());
    assert!(edit(&|v| v["left"]["curve"]["points"] =
        serde_json::json!([{"x":0,"y":0},{"x":0,"y":1},{"x":1,"y":1}]))
    .is_err());
    // Zones mortes qui se rejoignent.
    assert!(edit(&|v| v["left"]["deadzone"] = serde_json::json!({"mode":"radial","innerX":0.6,"innerY":0.6,"outerX":0.4,"outerY":0.4})).is_err());
}

#[test]
fn gachette_toutes_les_bornes_de_l_interface_acceptees() {
    // L'interface s'arrête à 95 % pour les deux zones : aucun arrondi ne doit faire refuser cette limite.
    for i in 10..=180 {
        let outer = f64::from(i) * 0.005;
        let c = TriggerConfig {
            inner: (0.95 - outer).min(0.9),
            outer,
            min: 0.995,
            ..TriggerConfig::default()
        };
        let mut e = Vec::new();
        c.validate("LT", &mut e);
        assert!(e.is_empty(), "{outer} : {e:?}");
    }
    let mut e = Vec::new();
    TriggerConfig {
        inner: 0.6,
        outer: 0.4,
        ..TriggerConfig::default()
    }
    .validate("LT", &mut e);
    assert!(e.len() == 1 && e[0].contains("95 %"));
}

#[test]
fn remappage_simple() {
    use vector_core::state::button::*;
    let mut p = Profile::neutral("t", "t", "");
    assert_eq!(PadPipeline::new(&p).map_buttons(0xF3FF), 0xF3FF);
    p.buttons[0] = Some(1); // A vers B
    p.buttons[1] = None; // B désactivé
    let m = PadPipeline::new(&p);
    assert_eq!(m.map_buttons(A), B);
    assert_eq!(m.map_buttons(B), 0);
    assert_eq!(m.map_buttons(A | X), B | X);
    assert_eq!(m.map_buttons(0), 0);
}

#[test]
fn gachettes() {
    let mut c = TriggerConfig {
        inner: 0.1,
        outer: 0.1,
        ..Default::default()
    };
    let mut t = TriggerPipeline::new(&c);
    assert_eq!(t.process(0.1), 0.0);
    assert!((t.process(0.5) - 0.5).abs() < 1e-12);
    assert_eq!(t.process(0.95), 1.0);
    assert_eq!(t.process(f64::NAN), 0.0);
    c.digital = true;
    let mut t = TriggerPipeline::new(&c);
    assert_eq!(
        [0.49, 0.5, 0.48, 0.46].map(|v| t.process(v)),
        [0.0, 1.0, 1.0, 0.0]
    );
}

#[test]
fn statistiques_connues() {
    let s = Summary::of((1..=100).map(f64::from)).unwrap();
    assert_eq!(
        (s.count, s.mean, s.min, s.max, s.median),
        (100, 50.5, 1.0, 100.0, 50.5)
    );
    assert!((s.p95 - 95.05).abs() < 1e-9 && (s.p99 - 99.01).abs() < 1e-9);
    assert!((s.std_dev - 28.866_070).abs() < 1e-5);
    assert!(Summary::of([]).is_none());
    assert_eq!(Summary::of([f64::NAN, 2.0]).unwrap().count, 1);
}

#[test]
fn tampon_borne() {
    let mut r = Ring::new(4);
    for i in 0..10 {
        r.push(i);
    }
    assert_eq!(r.iter().collect::<Vec<_>>(), [6, 7, 8, 9]);
    assert_eq!(r.since(8).collect::<Vec<_>>(), [8, 9]);
    assert_eq!(r.since(50).count(), 0);
}

#[test]
fn simulation_deterministe_et_bornee() {
    for s in SIGNALS.into_iter().chain([Signal::Tour]) {
        for i in 0..5000u64 {
            let t = i as f64 * 0.006;
            let a = sample(s, 42, i, t);
            assert_eq!(a, sample(s, 42, i, t));
            assert!(a.left.x.abs() <= 1.0 && a.left.y.abs() <= 1.0 && (0.0..=1.0).contains(&a.lt));
        }
    }
    assert_ne!(
        sample(Signal::Noise, 1, 5, 0.1),
        sample(Signal::Noise, 2, 5, 0.1)
    );
}

fn recording(center: Vec2, reach: f64) -> Recorder {
    let mut r = Recorder::default();
    for i in 0..1000u32 {
        let k = f64::from(i);
        let jitter = Vec2::new(
            center.x + 0.004 * (k * 1.7).sin(),
            center.y + 0.004 * (k * 2.3).cos(),
        );
        r.push(Step::Rest, jitter);
        r.push(Step::Release, jitter);
        for (s, a) in [
            (Step::Rotation, k * 0.02),
            (
                Step::Cardinals,
                f64::from(i % 4) * std::f64::consts::FRAC_PI_2,
            ),
            (
                Step::Diagonals,
                std::f64::consts::FRAC_PI_4 + f64::from(i % 4) * std::f64::consts::FRAC_PI_2,
            ),
        ] {
            r.push(
                s,
                Vec2::new(center.x + reach * a.cos(), center.y + reach * a.sin()),
            );
        }
    }
    r
}

#[test]
fn calibration_annonce_la_zone_morte_remplacee() {
    // Stick sans aucun bruit dont la butée est courte : seule la zone extérieure change.
    let mut quiet = Recorder::default();
    for i in 0..1000u32 {
        let k = f64::from(i);
        let quarter = f64::from(i % 4) * std::f64::consts::FRAC_PI_2;
        quiet.push(Step::Rest, Vec2::ZERO);
        quiet.push(Step::Release, Vec2::ZERO);
        for (s, a) in [
            (Step::Rotation, k * 0.02),
            (Step::Cardinals, quarter),
            (Step::Diagonals, std::f64::consts::FRAC_PI_4 + quarter),
        ] {
            quiet.push(s, Vec2::new(0.9 * a.cos(), 0.9 * a.sin()));
        }
    }
    for rec in [&recording(Vec2::ZERO, 1.0), &quiet] {
        for (mode, told) in [
            (DeadzoneMode::None, false),
            (DeadzoneMode::Radial, false),
            (DeadzoneMode::Axial, true),
        ] {
            let mut base = StickConfig::default();
            base.deadzone.mode = mode;
            let r = analyze(rec, &base).unwrap();
            assert!(r.proposal.deadzone.mode != DeadzoneMode::Axial);
            assert_eq!(r.notes.iter().any(|n| n.contains("serait remplacé")), told);
        }
    }
}

#[test]
fn calibration_retrouve_le_defaut() {
    let r = analyze(
        &recording(Vec2::new(0.03, -0.02), 0.95),
        &StickConfig::default(),
    )
    .unwrap();
    assert!((r.center.x - 0.03).abs() < 1e-3 && (r.center.y + 0.02).abs() < 1e-3);
    assert_eq!(r.coverage, 1.0);
    assert!(r.circularity_error < 0.1);
    assert!(r.cardinals.iter().all(|v| (v - 0.95).abs() < 1e-3));
    // La correction ramène le repos à zéro et la butée à 100 %.
    let mut p = StickPipeline::new(&r.proposal);
    assert_eq!(p.process(Vec2::new(0.03, -0.02), 0.001).output, Vec2::ZERO);
    for a in 0..36 {
        let (s, c) = f64::from(a * 10).to_radians().sin_cos();
        let o = p
            .process(Vec2::new(0.03 + 0.95 * c, -0.02 + 0.95 * s), 0.001)
            .output;
        assert!(o.norm() > 0.995, "butée à {} pour {}°", o.norm(), a * 10);
    }
}

#[test]
fn calibration_incomplete_refusee() {
    assert!(analyze(&Recorder::default(), &StickConfig::default()).is_err());
    let mut r = recording(Vec2::ZERO, 1.0);
    r.restart(Step::Rotation);
    assert!(analyze(&r, &StickConfig::default())
        .unwrap_err()
        .contains("rotation"));
    // Sans relâchement, « erreur de retour 0 % » serait une fausse mesure.
    let mut r = recording(Vec2::ZERO, 1.0);
    r.restart(Step::Release);
    assert!(analyze(&r, &StickConfig::default())
        .unwrap_err()
        .contains("relâchement"));
    for (step, name) in [
        (Step::Cardinals, "directions"),
        (Step::Diagonals, "diagonales"),
    ] {
        let mut r = recording(Vec2::ZERO, 1.0);
        r.restart(step);
        // Une seule direction sur quatre.
        r.push(step, Vec2::new(1.0, 0.0));
        let e = analyze(&r, &StickConfig::default()).unwrap_err();
        assert!(e.contains(name), "{e}");
    }
}

#[test]
fn mesures_sur_signaux_connus() {
    use vector_core::measure::*;
    let cap = |s: Signal, secs: f64| -> Vec<Timed> {
        (0..(secs * 1000.0) as u64)
            .map(|i| Timed {
                t: i as f64 / 1000.0,
                v: sample(s, 3, i, i as f64 / 1000.0).left,
            })
            .collect()
    };
    let m = analyze(&cap(Signal::Drift, 3.0));
    let r = m.rest.unwrap();
    assert!((r.mean.y + 0.025).abs() < 1e-3 && r.noise.y > 0.0005 && r.noise.y < 0.002);
    assert!(m.circularity.is_none());
    let m = analyze(&cap(Signal::Rotation, 4.0));
    let c = m.circularity.unwrap();
    assert_eq!(c.coverage, 1.0);
    assert!(c.unit_error < 0.1 && m.rest.is_none());
    let m = analyze(&cap(Signal::Release, 6.0));
    let r = m.returns.unwrap();
    // Enveloppe exp(-30 t) : passage sous 5 % vers 100 ms.
    assert!(r.events >= 3);
    let settle = r.settle_ms.unwrap();
    assert!(settle.median > 40.0 && settle.median < 110.0, "{settle:?}");
    assert!(r.overshoot.unwrap().max > 0.2);
    assert_eq!(analyze(&[]).samples, 0);
}

#[test]
fn calibration_refuse_une_capture_a_mi_course_ou_un_stick_tenu() {
    let fill = |radius: f64, end: f64| {
        let mut r = Recorder::default();
        for i in 0..2000 {
            let a = f64::from(i) * 0.02;
            r.push(Step::Rest, Vec2::ZERO);
            for s in [Step::Rotation, Step::Cardinals, Step::Diagonals] {
                r.push(s, Vec2::new(radius * a.cos(), radius * a.sin()));
            }
            r.push(Step::Release, Vec2::new(end, 0.0));
        }
        analyze(&r, &StickConfig::default())
    };
    assert!(fill(1.0, 0.0).is_ok());
    assert!(fill(0.5, 0.0).unwrap_err().contains("butée"));
    assert!(fill(1.0, 0.9).unwrap_err().contains("centre"));
}

#[test]
fn profil_de_format_1_migre_sans_changer_la_reponse() {
    let mut v: serde_json::Value = serde_json::from_str(&builtin_profiles()[6].to_json()).unwrap();
    v["schema"] = 1.into();
    for side in ["left", "right"] {
        v[side].as_object_mut().unwrap().remove("magnet");
    }
    let p = Profile::from_json(&v.to_string()).unwrap();
    assert_eq!(p, builtin_profiles()[6]);
    assert_eq!(p.schema, SCHEMA);
}
