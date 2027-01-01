//! Valeurs exactes des courbes, calculées à part. Les changer modifierait le toucher des profils enregistrés.
use vector_core::curve::{CompiledCurve, Point};
use vector_core::{Curve, CurveKind};

fn eval(c: &Curve, x: f64) -> f64 {
    CompiledCurve::new(c).eval(x)
}
fn points(p: &[(f64, f64)]) -> Curve {
    let mut c = Curve::of(CurveKind::Points, 0.5);
    c.points = p.iter().map(|&(x, y)| Point { x, y }).collect();
    c
}
fn bezier(b: [f64; 4]) -> Curve {
    let mut c = Curve::of(CurveKind::Bezier, 0.5);
    c.bezier = b;
    c
}

#[test]
fn valeurs_des_courbes_predefinies() {
    // (courbe, intensité, entrée, sortie)
    let e3 = 20.085_536_923_187_668_f64;
    let table = [
        (CurveKind::Linear, 0.5, 0.25, 0.25),
        (
            CurveKind::Exponential,
            0.5,
            0.5,
            (4.481_689_070_338_065 - 1.0) / (e3 - 1.0),
        ),
        (CurveKind::Exponential, 1.0, 0.5, 1.0 / (e3 + 1.0)),
        (
            CurveKind::Logarithmic,
            0.5,
            1.0 / (e3 + 1.0),
            (std::f64::consts::LN_2 + 3.0 - (e3 + 1.0).ln()) / 3.0,
        ),
        (CurveKind::Logarithmic, 1.0, 1.0 / (e3 + 1.0), 0.5),
        (CurveKind::Quadratic, 0.5, 0.25, 0.156_25),
        (CurveKind::Quadratic, 1.0, 0.25, 0.062_5),
        (CurveKind::Cubic, 0.5, 0.25, 0.132_812_5),
        (CurveKind::Cubic, 1.0, 0.5, 0.125),
        (CurveKind::S, 0.5, 0.25, 0.203_125),
        (CurveKind::S, 1.0, 0.25, 0.156_25),
        (CurveKind::Progressive, 0.5, 0.25, 0.062_5),
        (CurveKind::Progressive, 1.0, 0.5, 0.125),
        (CurveKind::Aggressive, 0.5, 0.25, 0.5),
        (CurveKind::Aggressive, 1.0, 0.125, 0.5),
    ];
    for (kind, k, x, want) in table {
        let got = eval(&Curve::of(kind, k), x);
        assert!(
            (got - want).abs() < 1e-7,
            "{kind:?} à {k} : {got} au lieu de {want}"
        );
    }
}

#[test]
fn valeurs_des_courbes_dessinees() {
    // Poignées au tiers : x(t) = t, et la sortie vaut 3(1 − t)t² + t³.
    let c = bezier([1.0 / 3.0, 0.0, 2.0 / 3.0, 1.0]);
    assert!((eval(&c, 0.25) - 0.156_25).abs() < 1e-9);
    let c = bezier([0.4, 0.2, 0.6, 0.8]);
    assert!((eval(&c, 0.5) - 0.5).abs() < 1e-9);
    // Pentes 0,5 puis 1,5 : 0,75 au point central, et 0,5 et 1,5 aux bouts.
    let c = points(&[(0.0, 0.0), (0.5, 0.25), (1.0, 1.0)]);
    assert!((eval(&c, 0.5) - 0.25).abs() < 1e-12);
    assert!((eval(&c, 0.25) - 0.109_375).abs() < 1e-12);
    assert!((eval(&c, 0.75) - 0.578_125).abs() < 1e-12);
}

#[test]
fn droite_reconnue() {
    assert!(Curve::of(CurveKind::Linear, 0.7).is_linear());
    assert!(Curve::of(CurveKind::Cubic, 0.0).is_linear());
    assert!(!Curve::of(CurveKind::Cubic, 0.1).is_linear());
    assert!(!Curve::of(CurveKind::Points, 0.0).is_linear());
    assert!(!Curve::of(CurveKind::Bezier, 0.0).is_linear());
}

#[test]
fn avertissements_justes() {
    let has = |c: &Curve, words: &[&str]| {
        let w = c.warnings();
        assert_eq!(w.len(), words.len(), "{w:?}");
        for (w, k) in w.iter().zip(words) {
            assert!(w.contains(k), "{w}");
        }
    };
    has(&points(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]), &[]);
    // Un plateau n'est pas une descente.
    has(
        &points(&[(0.0, 0.0), (0.4, 0.5), (0.6, 0.5), (1.0, 1.0)]),
        &[],
    );
    has(
        &points(&[(0.0, 0.0), (0.4, 0.5), (0.6, 0.4), (1.0, 1.0)]),
        &["redescend"],
    );
    has(&points(&[(0.0, 0.1), (1.0, 1.0)]), &["ne part pas de zéro"]);
    has(&points(&[(0.0, 0.0), (1.0, 0.9)]), &["n’atteint pas 100 %"]);
    has(&bezier([0.4, 0.2, 0.6, 0.8]), &[]);
    // Une forme non choisie ne déclenche rien.
    let mut c = points(&[(0.0, 0.1), (1.0, 0.9)]);
    c.kind = CurveKind::Quadratic;
    has(&c, &[]);
}

/// Aucun réglage accepté ne fait redescendre une courbe de Bézier : aucun avertissement n'est nécessaire.
#[test]
fn bezier_toujours_croissante() {
    let steps = [0.0, 0.25, 0.5, 0.75, 1.0];
    for x1 in steps {
        for y1 in steps {
            for x2 in steps {
                for y2 in steps {
                    let b = bezier([x1, y1, x2, y2]);
                    assert!(b.warnings().is_empty());
                    let c = CompiledCurve::new(&b);
                    let mut last = 0.0;
                    for i in 0..=200 {
                        let y = c.eval(f64::from(i) / 200.0);
                        assert!(y >= last - 1e-9, "{x1} {y1} {x2} {y2}");
                        last = y;
                    }
                }
            }
        }
    }
}

#[test]
fn points_refuses_ou_acceptes() {
    let bad = |p: &[(f64, f64)]| {
        let mut e = Vec::new();
        points(p).validate("Courbe", &mut e);
        e.len()
    };
    assert_eq!(bad(&[(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]), 0);
    // Écart minimal entre deux points, ailleurs qu'au début.
    assert_eq!(bad(&[(0.0, 0.0), (0.5, 0.5), (0.505, 0.6), (1.0, 1.0)]), 0);
    assert_eq!(bad(&[(0.0, 0.0), (0.5, 0.5), (0.504, 0.6), (1.0, 1.0)]), 1);
    assert_eq!(bad(&[(0.0, 0.0), (0.5, 1.1), (1.0, 1.0)]), 1);
    assert_eq!(bad(&[(0.1, 0.0), (1.0, 1.0)]), 1);
    assert_eq!(bad(&[(0.0, 0.0), (0.9, 1.0)]), 1);
}
