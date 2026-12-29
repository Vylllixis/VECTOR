//! Signaux déterministes : même graine et même temps donnent toujours le même état.
use crate::state::{axis_from_i16, axis_to_i16, button, PadState, Vec2};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    #[default]
    Rotation,
    Diagonals,
    Ramp,
    Release,
    Noise,
    Drift,
    Extremes,
    /// Enchaîne tous les signaux précédents, 4 s chacun.
    Tour,
}

pub const SIGNALS: [Signal; 7] = [
    Signal::Rotation,
    Signal::Diagonals,
    Signal::Ramp,
    Signal::Release,
    Signal::Noise,
    Signal::Drift,
    Signal::Extremes,
];

/// Bruit pseudo-aléatoire dans [-1, 1[ (SplitMix64 sur l'index d'échantillon).
fn noise(seed: u64, i: u64) -> f64 {
    let mut z = seed.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

fn stick(signal: Signal, seed: u64, i: u64, t: f64) -> Vec2 {
    let polar = |r: f64, a: f64| Vec2::new(r * a.cos(), r * a.sin());
    match signal {
        Signal::Rotation => polar(1.0, t * TAU / 2.0),
        Signal::Diagonals => {
            // 0,5 s par diagonale : aller puis retour, r de 0 à 1.
            let k = (t / 0.5).floor();
            polar(
                (t / 0.5 - k).mul_add(2.0, -1.0).abs().mul_add(-1.0, 1.0),
                TAU / 8.0 + (k % 4.0) * TAU / 4.0,
            )
        }
        Signal::Ramp => Vec2::new(1.0 - ((t / 4.0).fract() * 2.0 - 1.0).abs() * 2.0, 0.0),
        Signal::Release => {
            // Poussée 0,5 s puis relâchement amorti avec un léger dépassement.
            let p = t % 1.5;
            let r = if p < 0.5 {
                1.0
            } else {
                (-(p - 0.5) * 30.0).exp() * ((p - 0.5) * 90.0).cos()
            };
            polar(r, (t / 1.5).floor() * TAU / 8.0)
        }
        Signal::Noise => Vec2::new(0.012 * noise(seed, 2 * i), 0.012 * noise(seed, 2 * i + 1)),
        Signal::Drift => Vec2::new(
            0.04 + 0.01 * (t * 0.7).sin() + 0.002 * noise(seed, 2 * i),
            -0.025 + 0.002 * noise(seed, 2 * i + 1),
        ),
        Signal::Extremes => [
            Vec2::new(1.0, 1.0),
            Vec2::new(-1.0, 1.0),
            Vec2::new(-1.0, -1.0),
            Vec2::new(1.0, -1.0),
            Vec2::ZERO,
            Vec2::new(1.0, 0.0),
            Vec2::new(0.0, -1.0),
            Vec2::new(-1.0, 0.0),
        ][((t / 0.4) as usize) % 8],
        Signal::Tour => stick(SIGNALS[((t / 4.0) as usize) % 7], seed, i, t % 4.0),
    }
}

/// État simulé au temps `t` (s), échantillon `i`, quantifié comme un rapport XInput.
pub fn sample(signal: Signal, seed: u64, i: u64, t: f64) -> PadState {
    let q = |v: Vec2| {
        Vec2::new(
            axis_from_i16(axis_to_i16(v.x)),
            axis_from_i16(axis_to_i16(v.y)),
        )
    };
    let tri = |p: f64| 1.0 - ((t / p).fract() * 2.0 - 1.0).abs();
    let l = stick(signal, seed, i, t);
    // Stick droit : même signal, sens inverse.
    let r = stick(signal, seed ^ 0xA5A5, i, t);
    PadState {
        left: q(l),
        right: q(Vec2::new(r.x, -r.y)),
        lt: (tri(3.0) * 255.0).round() / 255.0,
        rt: (tri(2.0) * 255.0).round() / 255.0,
        buttons: button::ALL[((t / 0.4) as usize) % 14],
    }
}
