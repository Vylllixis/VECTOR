//! Seuils et valeurs exactes de la calibration. Les parcours complets sont dans `data.rs`.
use vector_core::calib::*;
use vector_core::{StickConfig, Vec2};

fn polar(c: Vec2, r: f64, deg: f64) -> Vec2 {
    let (s, k) = deg.to_radians().sin_cos();
    Vec2::new(c.x + r * k, c.y + r * s)
}

/// Captures saines d'un stick centré en `c`, sauf l'étape `step`, remplacée par `samples`.
fn with(c: Vec2, step: Step, samples: impl IntoIterator<Item = Vec2>) -> Result<Report, String> {
    let mut r = Recorder::default();
    for i in 0..1000u32 {
        let k = f64::from(i);
        r.push(Step::Rest, c);
        r.push(Step::Rotation, polar(c, 0.9, k));
        r.push(Step::Cardinals, polar(c, 0.9, f64::from(i % 4) * 90.0));
        r.push(
            Step::Diagonals,
            polar(c, 0.9, 45.0 + f64::from(i % 4) * 90.0),
        );
        r.push(Step::Release, if i < 200 { polar(c, 0.9, 0.0) } else { c });
    }
    r.restart(step);
    samples.into_iter().for_each(|v| r.push(step, v));
    analyze(&r, &StickConfig::default())
}

fn ring(from: usize, width: usize, r: f64) -> Vec<f64> {
    let mut v = vec![1.0; SECTORS];
    (from..from + width).for_each(|k| v[k % SECTORS] = r);
    v
}

#[test]
fn creux_trouves_partout_et_exactement() {
    for from in 0..SECTORS {
        for width in 1..=4 {
            let mut want: Vec<_> = (from..from + width).map(|k| k % SECTORS).collect();
            want.sort_unstable();
            assert_eq!(dips(&ring(from, width, 0.7)), want, "{from} sur {width}");
        }
        // Plus large : une butée usée, à mesurer telle quelle et jamais à moitié.
        for width in 5..=9 {
            assert!(
                dips(&ring(from, width, 0.7)).is_empty(),
                "{from} sur {width}"
            );
        }
    }
}

#[test]
fn creux_seuils() {
    // 15 % sous les voisins jusqu'à 20°, 20 % au-delà : une butée carrée courte n'est pas un creux.
    for (width, low, kept) in [
        (1, 0.84, 0.86),
        (2, 0.84, 0.86),
        (3, 0.79, 0.81),
        (4, 0.79, 0.81),
    ] {
        assert_eq!(dips(&ring(7, width, low)).len(), width);
        assert!(dips(&ring(7, width, kept)).is_empty());
    }
    // Un secteur non parcouru n'est pas un creux, et n'en cache pas un autre.
    assert!(dips(&ring(7, 1, 0.0)).is_empty());
    let mut v = ring(7, 1, 0.7);
    v[9] = 0.0;
    assert_eq!(dips(&v), [7]);
    // Près de 1, rien n'est douteux, même si les voisins vont plus loin (butée carrée).
    let v: Vec<f64> = ring(7, 1, 0.91)
        .iter()
        .map(|r| if *r == 1.0 { 1.2 } else { *r })
        .collect();
    assert!(dips(&v).is_empty());
    // Bords en pente : le fond reste trouvé.
    let mut v = ring(7, 2, 0.7);
    (v[6], v[9]) = (0.9, 0.9);
    assert_eq!(dips(&v), [7, 8]);
}

#[test]
fn nombre_de_lectures() {
    let mut r = Recorder::default();
    for _ in 0..MAX_SAMPLES + 5 {
        r.push(Step::Rest, Vec2::ZERO);
    }
    r.push(Step::Release, Vec2::ZERO);
    r.push(Step::Release, Vec2::ZERO);
    assert_eq!(
        (r.count(Step::Rest), r.count(Step::Release)),
        (MAX_SAMPLES, 2)
    );
    let rest = |n| with(Vec2::ZERO, Step::Rest, vec![Vec2::ZERO; n]);
    assert!(rest(0).is_err() && rest(99).is_err() && rest(100).is_ok());
}

#[test]
fn repos_mesure_depuis_le_centre_trouve() {
    // Stick décentré : le bruit se compte autour de son point d'arrêt, pas autour de zéro.
    let c = Vec2::new(0.1, -0.08);
    let noisy = |a: f64| (0..1000u32).map(move |i| polar(c, a, f64::from(i) * 90.0));
    let r = with(c, Step::Rest, noisy(0.05)).unwrap();
    assert!((r.rest.max - 0.05).abs() < 1e-9 && (r.rest.min - 0.05).abs() < 1e-9);
    assert!((r.center.x - c.x).abs() < 1e-9 && (r.center.y - c.y).abs() < 1e-9);
    assert!(with(c, Step::Rest, noisy(0.149)).is_ok());
    assert!(with(c, Step::Rest, noisy(0.151))
        .unwrap_err()
        .contains("bougé"));
}

#[test]
fn circularite_d_une_butee_connue() {
    // Moitié à 1,0 et moitié à 0,8 : moyenne 0,9, écart-type 0,1, soit 11,1 %.
    let half = (0..3600u32).map(|i| {
        let deg = f64::from(i) * 0.1 + 0.05;
        polar(Vec2::ZERO, if deg < 180.0 { 1.0 } else { 0.8 }, deg)
    });
    let r = with(Vec2::ZERO, Step::Rotation, half).unwrap();
    assert!(r.dips.is_empty());
    assert!(
        (r.circularity_error - 100.0 / 9.0).abs() < 1e-6,
        "{}",
        r.circularity_error
    );
    // Un creux est mis à part : il ne compte pas dans la dispersion.
    let dented = (0..3600u32).map(|i| {
        let deg = f64::from(i) * 0.1 + 0.05;
        polar(
            Vec2::ZERO,
            if (100.0..110.0).contains(&deg) {
                0.7
            } else {
                0.95
            },
            deg,
        )
    });
    let r = with(Vec2::ZERO, Step::Rotation, dented).unwrap();
    assert_eq!(r.dips, [10]);
    assert!(r.circularity_error < 1e-6);
}

#[test]
fn directions_mesurees_et_nommees_une_a_une() {
    let names = ["la droite", "le haut", "la gauche", "le bas"];
    let corners = [
        "le haut à droite",
        "le haut à gauche",
        "le bas à gauche",
        "le bas à droite",
    ];
    for (step, first, names) in [
        (Step::Cardinals, 0.0, names),
        (Step::Diagonals, 45.0, corners),
    ] {
        // Chaque direction a son rayon : aucune ne prend celui d'une autre.
        let all = [0.8, 0.84, 0.88, 0.92];
        let push = |skip: usize| {
            (0..4)
                .filter(move |k| *k != skip)
                .map(move |k| polar(Vec2::ZERO, all[k], first + k as f64 * 90.0))
        };
        let r = with(Vec2::ZERO, step, push(9)).unwrap();
        let got = if step == Step::Cardinals {
            r.cardinals
        } else {
            r.diagonals
        };
        for k in 0..4 {
            assert!((got[k] - all[k]).abs() < 1e-9, "{step:?} {got:?}");
            let e = with(Vec2::ZERO, step, push(k)).unwrap_err();
            assert!(e.contains(&format!("vers {}", names[k])), "{e}");
        }
    }
}
