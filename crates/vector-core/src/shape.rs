//! Contours étoilés décrits par un rayon R(θ), avec (c, s) = (cos θ, sin θ) unitaire.
use serde::{Deserialize, Serialize};
use std::f64::consts::{SQRT_2, TAU};

pub const MIN_RADIUS: f64 = 0.05;
pub const MAX_RADIUS: f64 = SQRT_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    /// Sortie : conserve le contour d'entrée. Limite d'entrée : bornes des deux axes.
    Native,
    Circle,
    Square,
    RoundedSquare,
    Octagon,
    Diamond,
    Ellipse,
    Superellipse,
    /// Transition cercle–carré : R = (1−p)·1 + p·R_carré.
    Hybrid,
    Free,
}

/// Structure plate : changer de forme dans l'interface conserve les autres paramètres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Shape {
    pub kind: ShapeKind,
    /// Part de carré du mode hybride, 0..1.
    pub hybrid: f64,
    /// Rayon des coins du carré arrondi, 0..1 (1 = cercle).
    pub corner: f64,
    pub a: f64,
    pub b: f64,
    /// Exposant de la superellipse (2 = cercle, grand = carré, 1 = losange).
    pub n: f64,
    /// Rayons de la forme libre, à angles réguliers depuis θ = 0, sens trigonométrique.
    pub radii: Vec<f64>,
}

impl Default for Shape {
    fn default() -> Self {
        Self::of(ShapeKind::Circle)
    }
}

impl Shape {
    pub fn of(kind: ShapeKind) -> Self {
        Self {
            kind,
            hybrid: 0.5,
            corner: 0.35,
            a: 1.0,
            b: 0.8,
            n: 4.0,
            radii: vec![1.0; 16],
        }
    }
    pub fn hybrid(p: f64) -> Self {
        Self {
            hybrid: p,
            ..Self::of(ShapeKind::Hybrid)
        }
    }

    /// R(θ) pour une direction unitaire (c, s). Toujours fini, dans [0, √2].
    pub fn radius(&self, c: f64, s: f64) -> f64 {
        if self.kind == ShapeKind::Free {
            return self.free_radius(c, s);
        }
        let (c, s) = (c.abs(), s.abs());
        let square = 1.0 / c.max(s).max(1e-9);
        let r = match self.kind {
            ShapeKind::Circle => 1.0,
            ShapeKind::Native | ShapeKind::Square => square,
            ShapeKind::Hybrid => 1.0 + self.hybrid * (square - 1.0),
            ShapeKind::Octagon => 1.0 / c.max(s).max((c + s) / SQRT_2),
            ShapeKind::Diamond => 1.0 / (c + s),
            ShapeKind::Ellipse => 1.0 / (c / self.a).hypot(s / self.b),
            ShapeKind::Superellipse => {
                // Factoriser par max(c, s) évite les sous-dépassements pour n grand.
                let (hi, lo) = (c.max(s), c.min(s));
                1.0 / (hi * (1.0 + (lo / hi).powf(self.n)).powf(1.0 / self.n))
            }
            ShapeKind::RoundedSquare => {
                let (u, v) = (c.max(s), c.min(s));
                let k = 1.0 - self.corner;
                if v <= k * u {
                    1.0 / u
                } else {
                    // Intersection du rayon avec l'arc de centre (k, k) et de rayon corner.
                    let p = k * (u + v);
                    p + (p * p - 2.0 * k * k + self.corner * self.corner)
                        .max(0.0)
                        .sqrt()
                }
            }
            ShapeKind::Free => unreachable!("traité plus haut"),
        };
        if r.is_finite() {
            r.clamp(0.0, MAX_RADIUS)
        } else {
            1.0
        }
    }

    fn free_radius(&self, c: f64, s: f64) -> f64 {
        let n = self.radii.len();
        if n == 0 {
            return 1.0;
        }
        let pos = s.atan2(c).rem_euclid(TAU) / TAU * n as f64;
        let i = pos.floor() as usize % n; // le modulo assure la jonction 0°/360°
        let t = pos - pos.floor();
        let t = t * t * (3.0 - 2.0 * t); // lissage borné : jamais hors des deux nœuds
        let r = self.radii[i] + (self.radii[(i + 1) % n] - self.radii[i]) * t;
        r.clamp(MIN_RADIUS, MAX_RADIUS)
    }

    pub fn validate(&self, what: &str, errors: &mut Vec<String>) {
        let mut check = |ok: bool, msg: &str| {
            if !ok {
                errors.push(format!("{what} : {msg}"));
            }
        };
        check(
            (0.0..=1.0).contains(&self.hybrid),
            "part de carré attendue entre 0 et 1",
        );
        check(
            (0.0..=1.0).contains(&self.corner),
            "rayon de coin attendu entre 0 et 1",
        );
        check(
            (0.1..=1.0).contains(&self.a) && (0.1..=1.0).contains(&self.b),
            "demi-axes attendus entre 0,1 et 1",
        );
        check(
            (0.5..=20.0).contains(&self.n),
            "exposant attendu entre 0,5 et 20",
        );
        check(
            (4..=72).contains(&self.radii.len()),
            "4 à 72 rayons attendus",
        );
        check(
            self.radii
                .iter()
                .all(|r| (MIN_RADIUS..=MAX_RADIUS).contains(r)),
            "rayons attendus entre 0,05 et 1,414",
        );
    }
}
