//! Coût du calcul mathématique seul. Lancer avec : cargo bench -p vector-core
use std::{hint::black_box, time::Instant};
use vector_core::{pipeline::PadPipeline, profile::builtin_profiles, sim, stats::Summary, *};

fn main() {
    let mut heavy = builtin_profiles().remove(0);
    for s in [&mut heavy.left, &mut heavy.right] {
        s.center = Vec2::new(0.01, -0.01);
        s.drift.enabled = true;
        s.noise = 0.002;
        s.smoothing_ms = 1.0;
        s.rotation_deg = 3.0;
        s.deadzone.mode = profile::DeadzoneMode::Custom;
        s.deadzone.inner_x = 0.05;
        s.deadzone.inner_y = 0.06;
        s.deadzone.custom = Shape::of(ShapeKind::Free);
        s.curve = Curve::of(CurveKind::Bezier, 0.5);
        s.output = Shape::of(ShapeKind::Free);
        s.anti_deadzone.x = 0.05;
        s.anti_deadzone.y = 0.05;
        s.limits.left = 0.9;
    }
    heavy.name = "Cas le plus coûteux".into();
    let mut all = builtin_profiles();
    all.push(heavy);
    // Lots de 16 appels : le chronomètre (résolution 100 ns) serait trop grossier pour un seul.
    const BATCH: u64 = 16;
    println!(
        "{:<26}{:>10}{:>10}{:>10}{:>10}  ns par manette, moyenne de lots de {BATCH}",
        "profil", "moyenne", "P50", "P99", "max"
    );
    for p in all {
        let mut pipe = PadPipeline::new(&p);
        let states: Vec<PadState> = (0..4096)
            .map(|i| sim::sample(sim::Signal::Tour, 7, i, i as f64 * 0.007))
            .collect();
        let t: Vec<f64> = (0..60_000u64)
            .map(|k| {
                let t0 = Instant::now();
                for j in 0..BATCH {
                    black_box(
                        pipe.process(black_box(&states[((k * BATCH + j) % 4096) as usize]), 0.001),
                    );
                }
                t0.elapsed().as_nanos() as f64 / BATCH as f64
            })
            .collect();
        let s = Summary::of(t).unwrap();
        println!(
            "{:<26}{:>10.0}{:>10.0}{:>10.0}{:>10.0}",
            p.name, s.mean, s.median, s.p99, s.max
        );
    }
}
