use std::f64::consts::{FRAC_1_SQRT_2, SQRT_2, TAU};
use vector_core::profile::*;
use vector_core::state::*;
use vector_core::*;

fn run(c: &StickConfig, x: f64, y: f64) -> StickTrace {
    StickPipeline::new(c).process(Vec2::new(x, y), 0.001)
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b} (tolérance {tol})");
}
fn cfg(f: impl Fn(&mut StickConfig)) -> StickConfig {
    let mut c = StickConfig::default();
    f(&mut c);
    let mut e = vec![];
    c.validate("test", &mut e);
    assert!(e.is_empty(), "{e:?}");
    c
}
const KINDS: [ShapeKind; 10] = [
    ShapeKind::Native,
    ShapeKind::Circle,
    ShapeKind::Square,
    ShapeKind::RoundedSquare,
    ShapeKind::Octagon,
    ShapeKind::Diamond,
    ShapeKind::Ellipse,
    ShapeKind::Superellipse,
    ShapeKind::Hybrid,
    ShapeKind::Free,
];
const CURVES: [CurveKind; 10] = [
    CurveKind::Linear,
    CurveKind::Exponential,
    CurveKind::Logarithmic,
    CurveKind::Quadratic,
    CurveKind::Cubic,
    CurveKind::S,
    CurveKind::Progressive,
    CurveKind::Aggressive,
    CurveKind::Points,
    CurveKind::Bezier,
];

#[test]
fn quantification_aller_retour_exhaustive() {
    for v in i16::MIN..=i16::MAX {
        assert_eq!(axis_to_i16(axis_from_i16(v)), v);
    }
    for v in 0..=255u8 {
        assert_eq!(trigger_to_u8(trigger_from_u8(v)), v);
    }
    assert_eq!(axis_to_i16(f64::NAN), 0);
    assert_eq!(axis_to_i16(9.0), i16::MAX);
    assert_eq!(axis_to_i16(-9.0), i16::MIN);
}

#[test]
fn neutre_identique_y_compris_sans_raccourci() {
    let short = StickConfig::default();
    // Valeur sans effet qui désactive le raccourci : on vérifie le calcul complet.
    let full = cfg(|c| c.deadzone.mode = DeadzoneMode::Radial);
    assert_ne!(short, full);
    let axis: Vec<i16> = (-32768i32..=32767)
        .step_by(511)
        .map(|v| v as i16)
        .chain([32767, 0, 1, -1])
        .collect();
    for c in [&short, &full] {
        let mut p = StickPipeline::new(c);
        for &x in &axis {
            for &y in &axis {
                let o = p
                    .process(Vec2::new(axis_from_i16(x), axis_from_i16(y)), 0.001)
                    .output;
                assert_eq!((axis_to_i16(o.x), axis_to_i16(o.y)), (x, y));
            }
        }
    }
}

#[test]
fn centre_et_cardinales_pour_toutes_les_formes() {
    for k in KINDS {
        let c = cfg(|c| {
            c.output = Shape::of(k);
            c.output.b = 1.0;
        });
        assert_eq!(run(&c, 0.0, 0.0).output, Vec2::ZERO);
        for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let o = run(&c, x, y).output;
            close(o.x, x, 1e-9);
            close(o.y, y, 1e-9);
        }
    }
}

#[test]
fn cercle_vers_carre_reperes() {
    for (p, axis) in [
        (0.0, FRAC_1_SQRT_2),
        (0.25, 0.780_330),
        (0.5, 0.853_553),
        (0.75, 0.926_777),
        (1.0, 1.0),
    ] {
        let c = cfg(|c| c.output = Shape::hybrid(p));
        for a in [1.0, 3.0, 5.0, 7.0] {
            let (s, co) = (a * TAU / 8.0f64).sin_cos();
            let o = run(&c, co, s).output;
            close(o.x.abs(), axis, 1e-5);
            close(o.y.abs(), axis, 1e-5);
            close(o.norm(), 1.0 + p * (SQRT_2 - 1.0), 1e-5);
        }
    }
}

#[test]
fn rayons_continus_y_compris_a_la_jonction() {
    for k in KINDS {
        let mut s = Shape::of(k);
        s.radii = (0..16)
            .map(|i| 0.6 + 0.4 * ((i * 7 % 5) as f64 / 5.0))
            .collect();
        let r = |a: f64| s.radius(a.cos(), a.sin());
        let n = 36_000;
        for i in 0..n {
            let a = i as f64 / n as f64 * TAU;
            let d = (r(a + TAU / n as f64) - r(a)).abs();
            assert!(d < 1e-3, "{k:?} saute de {d} à {a}");
        }
        close(r(1e-9), r(TAU - 1e-9), 1e-6);
    }
}

#[test]
fn formes_symetriques() {
    for k in KINDS.into_iter().filter(|k| *k != ShapeKind::Free) {
        let s = Shape::of(k);
        for i in 0..90 {
            let (y, x) = f64::from(i).to_radians().sin_cos();
            for (a, b) in [(-x, y), (x, -y), (-x, -y)] {
                assert_eq!(s.radius(x, y), s.radius(a, b));
            }
        }
    }
}

#[test]
fn superellipse_et_carre_arrondi_rejoignent_leurs_limites() {
    let (s, c) = 0.6f64.sin_cos();
    let mut e = Shape::of(ShapeKind::Superellipse);
    e.n = 2.0;
    close(e.radius(c, s), 1.0, 1e-12);
    e.n = 1.0;
    close(
        e.radius(c, s),
        Shape::of(ShapeKind::Diamond).radius(c, s),
        1e-12,
    );
    let mut q = Shape::of(ShapeKind::RoundedSquare);
    q.corner = 1.0;
    close(q.radius(c, s), 1.0, 1e-12);
    q.corner = 0.0;
    close(
        q.radius(c, s),
        Shape::of(ShapeKind::Square).radius(c, s),
        1e-12,
    );
}

#[test]
fn courbes_bornees_monotones_et_ancrees() {
    for k in CURVES {
        for st in [0.0, 0.01, 0.5, 1.0] {
            let c = curve::CompiledCurve::new(&Curve::of(k, st));
            close(c.eval(0.0), 0.0, 1e-9);
            close(c.eval(1.0), 1.0, 1e-9);
            let mut last = -1e-12;
            for i in 0..=2000 {
                let y = c.eval(f64::from(i) / 2000.0);
                assert!(y.is_finite() && (0.0..=1.0).contains(&y));
                assert!(y >= last - 1e-9, "{k:?} {st} décroît");
                last = y;
            }
            assert_eq!(c.eval(f64::NAN), 0.0);
        }
    }
}

#[test]
fn hermite_sans_depassement_et_passe_par_les_points() {
    let mut c = Curve::of(CurveKind::Points, 0.0);
    c.points = [
        (0.0, 0.0),
        (0.2, 0.02),
        (0.25, 0.7),
        (0.8, 0.72),
        (1.0, 1.0),
    ]
    .map(|(x, y)| Point { x, y })
    .to_vec();
    let k = curve::CompiledCurve::new(&c);
    for p in &c.points {
        close(k.eval(p.x), p.y, 1e-12);
    }
    let mut last = 0.0;
    for i in 0..=5000 {
        let y = k.eval(f64::from(i) / 5000.0);
        assert!(y >= last - 1e-12);
        last = y;
    }
    c.points[3].y = 0.3;
    assert!(!c.warnings().is_empty(), "l’inversion doit être signalée");
}

#[test]
fn zones_mortes_continues_au_bord() {
    for mode in [
        DeadzoneMode::Radial,
        DeadzoneMode::Axial,
        DeadzoneMode::Square,
        DeadzoneMode::Custom,
    ] {
        let c = cfg(|c| {
            c.deadzone = Deadzone {
                mode,
                inner_x: 0.1,
                inner_y: 0.2,
                outer_x: 0.05,
                outer_y: 0.05,
                ..Deadzone::default()
            };
        });
        assert_eq!(run(&c, 0.09, 0.0).output, Vec2::ZERO, "{mode:?}");
        assert_eq!(run(&c, 0.0, 0.19).output, Vec2::ZERO);
        let o = run(&c, 0.1001, 0.0).output;
        assert!(o.x > 0.0 && o.x < 0.001, "{mode:?} saute à {}", o.x);
        close(run(&c, 0.95, 0.0).output.x, 1.0, 1e-9);
        close(run(&c, 0.0, -0.95).output.y, -1.0, 1e-9);
        // Continuité sur un balayage oblique.
        let mut last = Vec2::ZERO;
        for i in 0..=10_000 {
            let r = f64::from(i) / 10_000.0;
            let o = run(&c, r * 0.8, r * 0.6).output;
            assert!(
                (o.x - last.x).hypot(o.y - last.y) < 0.002,
                "{mode:?} saut à r={r}"
            );
            last = o;
        }
    }
}

#[test]
fn anti_zone_morte_seuil_et_rampe() {
    let hard = cfg(|c| {
        c.anti_deadzone = AntiDeadzone {
            axial: false,
            x: 0.2,
            y: 0.2,
            ramp: 0.0,
        }
    });
    assert_eq!(run(&hard, 0.0, 0.0).output, Vec2::ZERO);
    assert!(run(&hard, 0.001, 0.0).output.x >= 0.2);
    close(run(&hard, 1.0, 0.0).output.x, 1.0, 1e-12);
    let soft = cfg(|c| {
        c.anti_deadzone = AntiDeadzone {
            axial: false,
            x: 0.2,
            y: 0.2,
            ramp: 0.1,
        }
    });
    assert!(run(&soft, 0.001, 0.0).output.x < 0.01);
    let mut last = 0.0;
    for i in 0..=1000 {
        let x = run(&soft, f64::from(i) / 1000.0, 0.0).output.x;
        assert!(x >= last && x - last < 0.02);
        last = x;
    }
    let axial = cfg(|c| {
        c.anti_deadzone = AntiDeadzone {
            axial: true,
            x: 0.2,
            y: 0.1,
            ramp: 0.0,
        }
    });
    let o = run(&axial, 0.5, 0.0).output;
    close(o.x, 0.6, 1e-12);
    assert_eq!(o.y, 0.0);
}

#[test]
fn inversion_rotation_centre_sensibilite() {
    let c = cfg(|c| {
        c.invert_x = true;
        c.rotation_deg = 90.0;
    });
    let o = run(&c, 0.5, 0.0).output;
    close(o.x, 0.0, 1e-12);
    close(o.y, 0.5, 1e-12);
    let c = cfg(|c| c.center = Vec2::new(0.1, -0.05));
    assert_eq!(run(&c, 0.1, -0.05).output, Vec2::ZERO);
    close(run(&c, 1.0, -0.05).output.x, 1.0, 1e-12);
    close(run(&c, -1.0, -0.05).output.x, -1.0, 1e-12);
    let c = cfg(|c| c.sensitivity.global = 2.0);
    let t = run(&c, 0.7, 0.2);
    close(t.output.x, 1.0, 1e-12);
    close(t.output.y, 0.4, 1e-12);
    assert!(t.saturated);
}

#[test]
fn saturation_preserve_angle_et_limites() {
    let c = cfg(|c| {
        c.saturation = 0.5;
        c.clamp = ClampMode::PreserveAngle;
    });
    let o = run(&c, 0.8, 0.4).output;
    close(o.x, 0.5, 1e-12);
    close(o.y / o.x, 0.5, 1e-12);
    let c = cfg(|c| c.limits.left = 0.6);
    close(run(&c, -1.0, 0.0).output.x, -0.6, 1e-12);
    close(run(&c, 1.0, 0.0).output.x, 1.0, 1e-12);
    close(run(&c, 0.0, 1.0).output.y, 1.0, 1e-12);
}

#[test]
fn filtres_temporels() {
    let c = cfg(|c| c.smoothing_ms = 10.0);
    let mut p = StickPipeline::new(&c);
    p.process(Vec2::ZERO, 0.001);
    let mut o = 0.0;
    for _ in 0..10 {
        o = p.process(Vec2::new(1.0, 0.0), 0.001).output.x;
    }
    close(o, 1.0 - (-1.0f64).exp(), 1e-6); // 63 % après une constante de temps
    let c = cfg(|c| c.noise = 0.01);
    let mut p = StickPipeline::new(&c);
    let a = p.process(Vec2::new(0.5, 0.0), 0.001).output;
    assert_eq!(p.process(Vec2::new(0.505, 0.0), 0.001).output, a);
    assert_ne!(p.process(Vec2::new(0.52, 0.0), 0.001).output, a);
    let c = cfg(|c| c.drift.enabled = true);
    let mut p = StickPipeline::new(&c);
    let d = Vec2::new(0.04, 0.0);
    let first = p.process(d, 0.001).output.x;
    for _ in 0..10_000 {
        p.process(d, 0.001);
    }
    assert!(first > 0.039 && p.process(d, 0.001).output.x.abs() < 0.001);
}

/// Balayage pseudo-aléatoire : toute configuration valide donne une sortie finie et bornée.
#[test]
fn jamais_de_nan_ni_de_depassement() {
    let mut z = 0x1234_5678_9abc_def0u64;
    let mut rnd = |lo: f64, hi: f64| {
        z ^= z << 13;
        z ^= z >> 7;
        z ^= z << 17;
        lo + (hi - lo) * (z >> 11) as f64 / (1u64 << 53) as f64
    };
    let bad = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        1e-300,
        5.0,
    ];
    let mut valid = 0;
    for i in 0..6000 {
        let mut shape = || {
            let mut s = Shape::of(KINDS[(rnd(0.0, 9.999)) as usize]);
            s.hybrid = rnd(0.0, 1.0);
            s.corner = rnd(0.0, 1.0);
            s.a = rnd(0.1, 1.0);
            s.b = rnd(0.1, 1.0);
            s.n = rnd(0.5, 20.0);
            s.radii = (0..24).map(|_| rnd(0.05, SQRT_2 - 1e-9)).collect();
            s
        };
        let (limit, output, custom) = (shape(), shape(), shape());
        let c = StickConfig {
            center: Vec2::new(rnd(-0.3, 0.3), rnd(-0.3, 0.3)),
            drift: Drift {
                enabled: i % 2 == 0,
                window: rnd(0.0, 0.2),
            },
            magnet: Magnet {
                enabled: i % 3 == 0,
                directions: if i % 2 == 0 { 4 } else { 8 },
                angle_deg: rnd(0.0, 11.0),
                blend_deg: rnd(1.0, 11.0),
            },
            noise: rnd(0.0, 0.05),
            smoothing_ms: rnd(0.0, 50.0),
            rotation_deg: rnd(-180.0, 180.0),
            deadzone: Deadzone {
                mode: [
                    DeadzoneMode::None,
                    DeadzoneMode::Radial,
                    DeadzoneMode::Axial,
                    DeadzoneMode::Square,
                    DeadzoneMode::Custom,
                ][i % 5],
                inner_x: rnd(0.0, 0.4),
                inner_y: rnd(0.0, 0.4),
                outer_x: rnd(0.0, 0.3),
                outer_y: rnd(0.0, 0.3),
                custom,
            },
            limit,
            curve: Curve::of(CURVES[i % 10], rnd(0.0, 1.0)),
            output,
            anti_deadzone: AntiDeadzone {
                axial: i % 3 == 0,
                x: rnd(0.0, 0.5),
                y: rnd(0.0, 0.5),
                ramp: rnd(0.0, 0.5),
            },
            sensitivity: Sensitivity {
                x: rnd(0.1, 3.0),
                y: rnd(0.1, 3.0),
                global: rnd(0.1, 3.0),
            },
            limits: Limits {
                right: rnd(0.1, 1.0),
                up: rnd(0.1, 1.0),
                left: rnd(0.1, 1.0),
                down: rnd(0.1, 1.0),
            },
            saturation: rnd(0.1, 1.0),
            clamp: if i % 2 == 0 {
                ClampMode::Axis
            } else {
                ClampMode::PreserveAngle
            },
            invert_x: i % 7 == 0,
            invert_y: i % 5 == 0,
        };
        let mut e = vec![];
        c.validate("aléatoire", &mut e);
        valid += usize::from(e.is_empty());
        let mut p = StickPipeline::new(&c);
        for _ in 0..20 {
            let t = p.process(Vec2::new(rnd(-1.0, 1.0), rnd(-1.0, 1.0)), rnd(0.0, 0.02));
            assert!(t.output.x.abs() <= 1.0 && t.output.y.abs() <= 1.0 && t.magnitude.is_finite());
            assert!(t.output.x.abs() <= c.saturation + 1e-12);
        }
        for x in bad {
            for y in bad {
                let o = p.process(Vec2::new(x, y), x).output;
                assert!(o.x.is_finite() && o.y.is_finite());
            }
        }
    }
    assert!(valid > 500, "trop peu de configurations valides : {valid}");
}

/// Non-régression : valeurs figées, calculées à la main à partir de docs/MATHEMATIQUES.md.
#[test]
fn valeurs_de_reference() {
    // Zone morte 10 %, quadratique 100 %, entrée 0,55 : m = 0,5 puis f = 0,25.
    let c = cfg(|c| {
        c.deadzone = Deadzone {
            mode: DeadzoneMode::Radial,
            inner_x: 0.1,
            inner_y: 0.1,
            ..Deadzone::default()
        };
        c.curve = Curve::of(CurveKind::Quadratic, 1.0);
    });
    let t = run(&c, 0.55, 0.0);
    close(t.magnitude, 0.5, 1e-12);
    close(t.output.x, 0.25, 1e-12);
    // Entrée (0,3 ; 0,4) vers le carré : r = 0,5, R = 1/0,8 = 1,25, sortie (0,375 ; 0,5).
    let c = cfg(|c| c.output = Shape::of(ShapeKind::Square));
    let o = run(&c, 0.3, 0.4).output;
    close(o.x, 0.375, 1e-12);
    close(o.y, 0.5, 1e-12);
}

#[test]
fn anti_zone_morte_plus_grande_que_la_forme_refusee() {
    let mut c = StickConfig {
        output: Shape::of(ShapeKind::Ellipse),
        ..Default::default()
    };
    c.output.b = 0.1;
    (c.anti_deadzone.x, c.anti_deadzone.y) = (0.5, 0.5);
    let mut e = Vec::new();
    c.validate("Test", &mut e);
    assert!(e.iter().any(|m| m.contains("anti-zone")), "{e:?}");
}

#[test]
fn lissage_relache_l_anti_zone_morte() {
    let mut c = StickConfig {
        smoothing_ms: 50.0,
        ..Default::default()
    };
    (c.anti_deadzone.x, c.anti_deadzone.y, c.anti_deadzone.ramp) = (0.3, 0.3, 0.0);
    let mut p = StickPipeline::new(&c);
    for _ in 0..500 {
        p.process(Vec2::new(1.0, 0.0), 0.001);
    }
    let n = (0..2000)
        .take_while(|_| p.process(Vec2::ZERO, 0.001).output != Vec2::ZERO)
        .count();
    assert!(n < 360, "sortie retenue {n} ms");
}

#[test]
fn une_limite_ne_touche_que_sa_direction() {
    let mut c = StickConfig::default();
    c.sensitivity.global = 2.0;
    c.limits.left = 0.99;
    let mut p = StickPipeline::new(&c);
    let o = p.process(Vec2::new(1.0, 0.5), 0.001).output;
    assert!(
        (o.x - 1.0).abs() < 1e-9 && (o.y - 1.0).abs() < 1e-9,
        "{o:?}"
    );
    assert!((p.process(Vec2::new(-1.0, 0.0), 0.001).output.x + 0.99).abs() < 1e-9);
}

#[test]
fn contours_dans_le_repere_de_l_entree() {
    // Juste à l'intérieur du contour affiché, la sortie est nulle ; juste à l'extérieur, elle ne l'est pas.
    for mode in [
        DeadzoneMode::Radial,
        DeadzoneMode::Square,
        DeadzoneMode::Axial,
    ] {
        let mut c = StickConfig {
            center: Vec2::new(0.1, -0.05),
            rotation_deg: 30.0,
            ..Default::default()
        };
        c.deadzone.mode = mode;
        (c.deadzone.inner_x, c.deadzone.inner_y) = (0.2, 0.1);
        let mut p = StickPipeline::new(&c);
        for q in p.contours(90).inner {
            let at = |k: f64| Vec2::new(0.1 + (q[0] - 0.1) * k, -0.05 + (q[1] + 0.05) * k);
            assert_eq!(p.process(at(0.98), 0.001).output, Vec2::ZERO, "{mode:?}");
            assert_ne!(p.process(at(1.02), 0.001).output, Vec2::ZERO, "{mode:?}");
        }
    }
}

#[test]
fn contour_cible_atteint_par_la_sortie() {
    // Le contour dessiné est la sortie à 100 % de course, dans chaque direction.
    let end = |y: f64| vec![Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y }];
    for (axial, last) in [(false, 1.0), (true, 1.0), (false, 0.8), (true, 0.8)] {
        let c = cfg(|c| {
            c.output.kind = ShapeKind::Circle;
            (c.anti_deadzone.x, c.anti_deadzone.y) = (0.3, 0.2);
            c.anti_deadzone.axial = axial;
            c.curve.kind = CurveKind::Points;
            c.curve.points = end(last);
            c.sensitivity.x = 0.9;
            if last < 1.0 {
                c.output.kind = ShapeKind::Square;
                c.sensitivity.global = 1.5;
                c.invert_x = true;
                c.limits.left = 0.8;
                c.clamp = ClampMode::PreserveAngle;
            }
        });
        for (i, q) in StickPipeline::new(&c)
            .contours(72)
            .target
            .iter()
            .enumerate()
        {
            let (s, co) = (i as f64 / 72.0 * TAU).sin_cos();
            let o = run(&c, co, s).output;
            close(o.x, q[0], 1e-9);
            close(o.y, q[1], 1e-9);
        }
    }
}

fn angle(v: Vec2) -> f64 {
    v.y.atan2(v.x).to_degrees()
}
fn magnet(directions: u8, angle_deg: f64, blend_deg: f64) -> StickConfig {
    cfg(|c| {
        c.magnet = Magnet {
            enabled: true,
            directions,
            angle_deg,
            blend_deg,
        }
    })
}

#[test]
fn aimant_cale_exactement_et_garde_la_course() {
    let c = magnet(4, 8.0, 8.0);
    for r in [0.02, 0.3, 1.0] {
        for (deg, x, y) in [
            (0.0, 1.0, 0.0),
            (90.0, 0.0, 1.0),
            (180.0, -1.0, 0.0),
            (270.0, 0.0, -1.0),
        ] {
            for off in [-7.9, -3.0, 0.0, 5.0, 7.9_f64] {
                let (s, k) = f64::to_radians(deg + off).sin_cos();
                let o = run(&c, r * k, r * s).output;
                // Égalité stricte : « parfaitement droit » veut dire zéro sur l'autre axe.
                if x == 0.0 {
                    assert_eq!(o.x, 0.0);
                } else {
                    assert_eq!(o.y, 0.0);
                }
                close(o.x, r * x, 1e-12);
                close(o.y, r * y, 1e-12);
            }
        }
    }
    // Hors de portée, la direction n'est pas modifiée.
    close(angle(run(&c, 0.5, 0.5).output), 45.0, 1e-9);
    let d = magnet(8, 6.0, 8.0);
    let (s, k) = f64::to_radians(49.0).sin_cos();
    let o = run(&d, 0.8 * k, 0.8 * s).output;
    assert_eq!(o.x, o.y);
    close(o.norm(), 0.8, 1e-12);
}

#[test]
fn aimant_continu_monotone_et_symetrique() {
    for (n, w, b) in [
        (4, 8.0, 8.0),
        (4, 30.0, 15.0),
        (8, 6.0, 8.0),
        (8, 0.0, 22.5),
        (4, 5.0, 1.0),
    ] {
        let c = magnet(n, w, b);
        let slope = (w + b) / b;
        // Départ à mi-chemin entre deux directions, où l'aimant est sans effet.
        let start = -180.0 + 180.0 / f64::from(n);
        let mut last = start;
        for i in 0..=36_000 {
            let a = start + f64::from(i) * 0.01;
            let (s, k) = a.to_radians().sin_cos();
            let mut o = angle(run(&c, 0.7 * k, 0.7 * s).output);
            if o - last < -180.0 {
                o += 360.0;
            }
            assert!(o >= last - 1e-9, "recul à {a}");
            assert!(o - last <= 0.01 * slope + 1e-6, "saut à {a} : {last} → {o}");
            last = o;
            let mirror = run(&c, 0.7 * k, -0.7 * s).output;
            let direct = run(&c, 0.7 * k, 0.7 * s).output;
            close(mirror.x, direct.x, 1e-9);
            close(mirror.y, -direct.y, 1e-9);
        }
    }
}

#[test]
fn aimant_incoherent_refuse() {
    for (n, w, b) in [
        (4, 30.0, 20.0),
        (8, 15.0, 10.0),
        (6, 5.0, 5.0),
        (4, 5.0, 0.0),
        (4, f64::NAN, 5.0),
    ] {
        let c = StickConfig {
            magnet: Magnet {
                enabled: true,
                directions: n,
                angle_deg: w,
                blend_deg: b,
            },
            ..StickConfig::default()
        };
        let mut e = vec![];
        c.validate("test", &mut e);
        assert!(!e.is_empty(), "{n} {w} {b}");
    }
}

#[test]
fn carte_de_reponse_montre_la_croix_jusqu_aux_bords() {
    let c = cfg(|c| {
        c.deadzone.mode = DeadzoneMode::Axial;
        c.deadzone.inner_x = 0.1;
        c.deadzone.inner_y = 0.1;
        c.smoothing_ms = 20.0; // sans effet sur une position tenue
    });
    let n = 101;
    let m = vector_core::pipeline::response_map(&c, n);
    let at = |x: f64, y: f64| {
        m[((y + 1.0) * 50.0).round() as usize * n + ((x + 1.0) * 50.0).round() as usize].0
    };
    for i in 0..=20 {
        let v = f64::from(i) * 0.1 - 1.0;
        assert_eq!(at(v, 0.06).y, 0.0, "branche horizontale à {v}");
        assert_eq!(at(-0.06, v).x, 0.0, "branche verticale à {v}");
    }
    assert!(at(1.0, 0.06).x > 0.9 && at(0.5, 0.5).y > 0.0);
    assert_eq!(at(0.04, 0.04), Vec2::ZERO);
    // La sortie d'une seule position est celle de la carte, et de la vraie chaîne.
    let corner = vector_core::pipeline::response_at(&c, Vec2::new(1.0, 1.0));
    assert_eq!(corner, m[n * n - 1].0);
    let neutral = vector_core::pipeline::response_map(&StickConfig::default(), n);
    assert_eq!(neutral[n * n - 1].0, Vec2::new(1.0, 1.0));
}

#[test]
fn stick_relache_dans_la_zone_morte_sortie_nulle_malgre_le_filtre() {
    for mode in [DeadzoneMode::Radial, DeadzoneMode::Axial] {
        let c = cfg(|c| {
            c.noise = 0.05;
            (c.deadzone.mode, c.deadzone.inner_x, c.deadzone.inner_y) = (mode, 0.04, 0.04);
            (c.anti_deadzone.x, c.anti_deadzone.y, c.anti_deadzone.ramp) = (0.2, 0.2, 0.02);
        });
        let mut p = StickPipeline::new(&c);
        for x in [0.3, 0.17, 0.055] {
            assert!(p.process(Vec2::new(x, 0.0), 0.001).output.x > 0.1);
        }
        let o = p.process(Vec2::new(0.01, 0.0), 0.001).output;
        assert_eq!(o, Vec2::ZERO, "{mode:?}");
    }
    // En croix, un axe relâché s'éteint même si l'autre est poussé.
    let c = cfg(|c| {
        c.noise = 0.05;
        (c.deadzone.mode, c.deadzone.inner_x, c.deadzone.inner_y) =
            (DeadzoneMode::Axial, 0.04, 0.04);
    });
    let mut p = StickPipeline::new(&c);
    assert!(p.process(Vec2::new(0.6, 0.06), 0.001).output.y > 0.0);
    let o = p.process(Vec2::new(0.6, 0.02), 0.001).output;
    assert!(o.x > 0.5 && o.y == 0.0);
}

#[test]
fn gachette_numerique_toujours_relachable() {
    let t = |threshold: f64| {
        TriggerPipeline::new(&TriggerConfig {
            digital: true,
            threshold,
            ..TriggerConfig::default()
        })
    };
    // Seuil bas et gâchette qui repose à 1/255.
    let mut p = t(0.02);
    assert_eq!(p.process(6.0 / 255.0), 1.0);
    assert_eq!(p.process(1.0 / 255.0), 0.0);
    // Seuil courant : l'hystérésis reste de 3 %.
    let mut p = t(0.5);
    assert_eq!(p.process(0.49), 0.0);
    assert_eq!(p.process(0.5), 1.0);
    assert_eq!(p.process(0.48), 1.0);
    assert_eq!(p.process(0.46), 0.0);
    p.process(0.6);
    p.reset();
    assert_eq!(p.process(0.48), 0.0);
}

#[test]
fn anti_zone_morte_par_axe_sans_saut_pres_d_un_axe() {
    let c = cfg(|c| {
        c.anti_deadzone.axial = true;
        (c.anti_deadzone.x, c.anti_deadzone.y, c.anti_deadzone.ramp) = (0.2, 0.2, 0.02);
    });
    let mut p = StickPipeline::new(&c);
    let mut y = |v: f64| p.process(Vec2::new(0.99, v), 0.001).output.y;
    assert!(y(1.0 / 32767.0).abs() < 0.001 && y(-1.0 / 32767.0).abs() < 0.001);
    assert!(y(0.03) > 0.2, "l'aide reste entière passé la rampe");
    // La rampe suit la course, pas la valeur adoucie par la courbe.
    let mut soft = c.clone();
    (soft.curve.kind, soft.curve.strength) = (CurveKind::Exponential, 1.0);
    let mut q = StickPipeline::new(&soft);
    assert!(q.process(Vec2::new(0.2, 0.0), 0.001).output.x > 0.2);
    let mut last = y(0.0);
    for i in 1..=200 {
        let v = y(f64::from(i) * 0.0002);
        assert!(v >= last && v - last < 0.01, "saut à {i}");
        last = v;
    }
}
