//! Seuils et valeurs exactes de la calibration. Les parcours complets sont dans `data.rs`.
use vector_core::calib::*;
use vector_core::pipeline::StickPipeline;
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
    // Même collé au creux.
    let mut v = ring(7, 1, 0.7);
    v[8] = 0.0;
    assert_eq!(dips(&v), [7]);
    // Bords en pente, puis fond irrégulier : un creux étroit est trouvé en entier, un large jamais à moitié.
    let shape = |low: &[f64]| {
        let mut v = vec![1.0; SECTORS];
        v[10..10 + low.len()].copy_from_slice(low);
        dips(&v)
    };
    assert_eq!(shape(&[0.8, 0.7, 0.8]), [10, 11, 12]);
    assert_eq!(shape(&[0.84, 0.6, 0.82]), [10, 11, 12]);
    assert_eq!(shape(&[0.8, 0.7, 0.7, 0.8]), [11, 12]);
    for last in [0.7, 0.7133, 0.7147, 0.72, 0.75] {
        assert!(shape(&[0.7, 0.7, 0.7, 0.7, last]).is_empty(), "{last}");
        assert!(
            shape(&[last, 0.7, 0.7, 0.7, 0.7, last]).is_empty(),
            "{last}"
        );
    }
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

/// Un creux de 50° aux bords décalés ne remplit que quatre secteurs ; à 70°, il compte toujours comme la butée.
#[test]
fn creux_selon_sa_position_reelle() {
    let turn = |from: f64, to: f64| {
        let v = (0..7200u32).map(move |i| {
            let deg = f64::from(i) * 0.05 + 0.025;
            polar(
                Vec2::ZERO,
                if deg > from && deg < to { 0.7 } else { 1.0 },
                deg,
            )
        });
        with(Vec2::ZERO, Step::Rotation, v).unwrap()
    };
    assert_eq!(turn(43.0, 93.0).dips, [5, 6, 7, 8]);
    for shift in 0..10 {
        let from = 40.0 + f64::from(shift);
        let r = turn(from, from + 70.0);
        assert!(r.dips.is_empty() && r.proposal.deadzone.outer_x == 0.3);
        assert!(
            r.notes.iter().any(|n| n.contains("large zone : 70 %")),
            "{:?}",
            r.notes
        );
    }
}

/// Relâchement : `n` lectures, dont `held` poussées à `push`, puis la position donnée.
fn released(
    c: Vec2,
    (n, held, push): (u32, u32, f64),
    end: impl Fn(u32) -> Vec2,
) -> Result<Report, String> {
    with(
        c,
        Step::Release,
        (0..n).map(|i| {
            if i < held {
                polar(c, push, 0.0)
            } else {
                end(i)
            }
        }),
    )
}

/// Corriger le centre étire un côté de 40 % : la zone morte proposée doit couvrir le bruit après cette étape.
#[test]
fn stick_tres_decale_muet_au_repos() {
    let c = Vec2::new(0.29, 0.0);
    let rest: Vec<Vec2> = (0..1000)
        .map(|i| polar(c, 0.02, f64::from(i) * 7.0))
        .collect();
    let r = with(c, Step::Rest, rest.clone()).unwrap();
    let mut p = StickPipeline::new(&r.proposal);
    for v in rest {
        assert_eq!(p.process(v, 0.001).output, Vec2::ZERO, "{v:?}");
    }
}

#[test]
fn relachement_seuils() {
    // Stick décentré : tout se compte depuis son point d'arrêt.
    let c = Vec2::new(0.1, -0.08);
    let still = |r: f64| move |_| polar(c, r, 30.0);
    assert!(released(c, (99, 30, 0.9), still(0.0))
        .unwrap_err()
        .contains("trop courte"));
    assert!(released(c, (100, 30, 0.9), still(0.0)).is_ok());
    // La poussée exigée est la moitié de la butée, ici 0,45.
    assert!(released(c, (400, 100, 0.44), still(0.0))
        .unwrap_err()
        .contains("pas été poussé"));
    assert!(released(c, (400, 100, 0.46), still(0.0)).is_ok());
    let r = released(c, (400, 100, 0.9), still(0.03)).unwrap();
    assert!((r.release_error - 0.03).abs() < 1e-9);
    // Centre corrigé, l'écart devient (0,026 / 0,9 ; 0,015 / 1,08), soit 3,2 % : avec 25 % de marge, 4,1 %.
    assert_eq!(r.proposal.deadzone.inner_x, 0.041);
    assert!(released(c, (400, 100, 0.9), still(0.149)).is_ok());
    assert!(released(c, (400, 100, 0.9), still(0.151))
        .unwrap_err()
        .contains("pas revenu"));
    let moving = |a: f64| move |i: u32| polar(c, a, f64::from(i) * 90.0);
    assert!(released(c, (400, 100, 0.9), moving(0.045)).is_ok());
    assert!(released(c, (400, 100, 0.9), moving(0.055))
        .unwrap_err()
        .contains("bougeait encore"));
}

#[test]
fn notes_exactes() {
    let c = Vec2::new(0.1, -0.08);
    let has = |r: &Report, w: &str| r.notes.iter().any(|n| n.contains(w));
    let calm = with(c, Step::Rest, vec![c; 500]).unwrap();
    assert!(has(&calm, "Centre corrigé de -0,100 en X et +0,080 en Y."));
    assert!(has(&calm, "aucune zone morte") && !has(&calm, "secteurs sur"));
    assert!(!has(&calm, "agités") && !has(&calm, "pics"));
    let o = Vec2::ZERO;
    assert!(!has(
        &with(o, Step::Rest, vec![o; 500]).unwrap(),
        "Centre corrigé"
    ));
    // Agité 3 % du temps, ou tremblant régulièrement : la même zone morte, pas la même phrase.
    let rest = |quiet: u32| {
        let v = (0..1000u32).map(move |i| {
            polar(
                o,
                if i % 100 < quiet { 0.0 } else { 0.05 },
                f64::from(i) * 90.0,
            )
        });
        with(o, Step::Rest, v).unwrap()
    };
    assert!(has(&rest(97), "instants agités") && !has(&rest(0), "instants agités"));
    // Butée à 0,9 partout : 10 % et 0,5 % de marge.
    let turn = |r: f64, to: f64| {
        with(
            o,
            Step::Rotation,
            (0..3600u32)
                .map(move |i| f64::from(i) * 0.1 + 0.05)
                .filter(move |d| *d < to)
                .map(move |d| polar(o, r, d)),
        )
        .unwrap()
    };
    assert!((turn(0.9, 360.0).proposal.deadzone.outer_x - 0.1055).abs() < 0.0006);
    assert_eq!(turn(0.996, 360.0).proposal.deadzone.outer_x, 0.0);
    assert!(has(&turn(0.9, 340.0), "2 secteurs sur 36"));
}
