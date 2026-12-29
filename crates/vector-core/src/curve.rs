//! Courbes de réponse f : [0, 1] → [0, 1], avec f(0) = 0 et f(1) = 1 pour les courbes prédéfinies.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CurveKind {
    Linear,
    Exponential,
    Logarithmic,
    Quadratic,
    Cubic,
    S,
    Progressive,
    Aggressive,
    /// Points libres reliés par une cubique d'Hermite monotone (Fritsch–Carlson).
    Points,
    /// Bézier cubique de (0,0) à (1,1), x(t) monotone.
    Bezier,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Curve {
    pub kind: CurveKind,
    /// Intensité 0..1 des courbes prédéfinies ; 0 = droite linéaire.
    pub strength: f64,
    pub points: Vec<Point>,
    pub bezier: [f64; 4],
}

impl Default for Curve {
    fn default() -> Self {
        Self::of(CurveKind::Linear, 0.5)
    }
}

/// Écart horizontal minimal entre deux points.
pub const MIN_DX: f64 = 0.005;
pub const MAX_POINTS: usize = 16;

impl Curve {
    pub fn of(kind: CurveKind, strength: f64) -> Self {
        Self {
            kind,
            strength,
            points: [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)]
                .map(|(x, y)| Point { x, y })
                .to_vec(),
            bezier: [0.4, 0.2, 0.6, 0.8],
        }
    }

    pub fn is_linear(&self) -> bool {
        self.kind == CurveKind::Linear
            || (self.strength == 0.0 && !matches!(self.kind, CurveKind::Points | CurveKind::Bezier))
    }

    pub fn validate(&self, what: &str, errors: &mut Vec<String>) {
        let mut check = |ok: bool, msg: &str| {
            if !ok {
                errors.push(format!("{what} : {msg}"));
            }
        };
        let unit = |v: f64| (0.0..=1.0).contains(&v);
        check(unit(self.strength), "intensité attendue entre 0 et 1");
        check(
            self.bezier.iter().all(|&v| unit(v)),
            "poignées de Bézier attendues entre 0 et 1",
        );
        let p = &self.points;
        check(
            (2..=MAX_POINTS).contains(&p.len()),
            "2 à 16 points attendus",
        );
        check(
            p.iter().all(|q| unit(q.x) && unit(q.y)),
            "points attendus entre 0 et 1",
        );
        check(
            p.windows(2).all(|w| w[1].x - w[0].x >= MIN_DX - 1e-9),
            "abscisses strictement croissantes attendues (écart minimal 0,005)",
        );
        check(
            p.first().is_some_and(|q| q.x == 0.0) && p.last().is_some_and(|q| q.x == 1.0),
            "le premier point doit être en x = 0 et le dernier en x = 1",
        );
    }

    /// Avertissements non bloquants (inversions, plateau).
    pub fn warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.kind == CurveKind::Points {
            if self.points.windows(2).any(|w| w[1].y < w[0].y) {
                out.push("La courbe redescend : pousser davantage le stick réduira la sortie sur une partie de la course.".into());
            }
            if self.points.first().is_some_and(|p| p.y > 0.0) {
                out.push("La courbe ne part pas de zéro : la sortie sautera dès la sortie de la zone morte.".into());
            }
            if self.points.last().is_some_and(|p| p.y < 1.0) {
                out.push("La courbe n’atteint pas 100 % : la sortie maximale est réduite.".into());
            }
        }
        if self.kind == CurveKind::Bezier && self.bezier[1] > self.bezier[3] {
            let c = CompiledCurve::new(self);
            let mut last = 0.0;
            if (1..=200).any(|i| {
                let y = c.eval(f64::from(i) / 200.0);
                let down = y < last - 1e-6;
                last = y;
                down
            }) {
                out.push("La courbe de Bézier redescend sur une partie de la course.".into());
            }
        }
        out
    }
}

/// Forme pré-calculée : aucune allocation lors de l'évaluation.
#[derive(Clone, Debug)]
pub struct CompiledCurve {
    curve: Curve,
    slopes: Vec<f64>,
}

impl CompiledCurve {
    pub fn new(curve: &Curve) -> Self {
        let slopes = if curve.kind == CurveKind::Points {
            hermite_slopes(&curve.points)
        } else {
            Vec::new()
        };
        Self {
            curve: curve.clone(),
            slopes,
        }
    }

    pub fn eval(&self, x: f64) -> f64 {
        if x.is_nan() {
            return 0.0;
        }
        let x = x.clamp(0.0, 1.0);
        let c = &self.curve;
        if c.is_linear() {
            return x;
        }
        let k = c.strength;
        let e = 6.0 * k; // constante d'intensité : e^6 ≈ 403 au maximum
        let y = match c.kind {
            CurveKind::Linear => x,
            CurveKind::Exponential => (e * x).exp_m1() / e.exp_m1(),
            CurveKind::Logarithmic => (e.exp_m1() * x).ln_1p() / e,
            CurveKind::Quadratic => x + k * (x * x - x),
            CurveKind::Cubic => x + k * (x * x * x - x),
            CurveKind::S => x + k * (x * x * (3.0 - 2.0 * x) - x),
            CurveKind::Progressive => x.powf(1.0 + 2.0 * k),
            CurveKind::Aggressive => x.powf(1.0 / (1.0 + 2.0 * k)),
            CurveKind::Points => self.hermite(x),
            CurveKind::Bezier => bezier(c.bezier, x),
        };
        if y.is_finite() {
            y.clamp(0.0, 1.0)
        } else {
            x
        }
    }

    fn hermite(&self, x: f64) -> f64 {
        let p = &self.curve.points;
        let Some(i) = p.windows(2).position(|w| x <= w[1].x) else {
            return p.last().map_or(x, |q| q.y);
        };
        let (a, b) = (p[i], p[i + 1]);
        let h = b.x - a.x;
        if h <= 0.0 {
            return b.y;
        }
        let t = (x - a.x) / h;
        let (t2, t3) = (t * t, t * t * t);
        a.y * (2.0 * t3 - 3.0 * t2 + 1.0)
            + h * self.slopes[i] * (t3 - 2.0 * t2 + t)
            + b.y * (3.0 * t2 - 2.0 * t3)
            + h * self.slopes[i + 1] * (t3 - t2)
    }
}

/// Pentes de Fritsch–Carlson (moyenne harmonique) : pas de dépassement, monotonie préservée.
fn hermite_slopes(p: &[Point]) -> Vec<f64> {
    let n = p.len();
    if n < 2 {
        return vec![0.0; n];
    }
    let d: Vec<f64> = p
        .windows(2)
        .map(|w| (w[1].y - w[0].y) / (w[1].x - w[0].x).max(1e-9))
        .collect();
    let mut m = vec![0.0; n];
    m[0] = d[0];
    m[n - 1] = d[n - 2];
    for i in 1..n - 1 {
        m[i] = if d[i - 1] * d[i] <= 0.0 {
            0.0
        } else {
            2.0 * d[i - 1] * d[i] / (d[i - 1] + d[i])
        };
    }
    m
}

/// Résout x(t) = x par dichotomie (x(t) est croissante car x1, x2 ∈ [0, 1]), puis renvoie y(t).
fn bezier([x1, y1, x2, y2]: [f64; 4], x: f64) -> f64 {
    let b = |a: f64, c: f64, t: f64| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * c + t * t * t
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if b(x1, x2, mid) < x {
            lo = mid
        } else {
            hi = mid
        }
    }
    b(y1, y2, 0.5 * (lo + hi))
}
