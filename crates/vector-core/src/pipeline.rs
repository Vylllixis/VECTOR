//! Chaîne de transformation, dans l'ordre réel d'exécution :
//! centre → bruit → lissage → rotation → aimant d'angle → zones mortes → courbe → forme et anti-zone morte
//! → sensibilité → limites et saturation → inversion.
use crate::curve::CompiledCurve;
use crate::profile::{ClampMode, DeadzoneMode, Magnet, Profile, StickConfig, TriggerConfig};
use crate::shape::ShapeKind;
use crate::state::{button, PadState, Vec2};
use serde::Serialize;

/// Valeurs intermédiaires d'un échantillon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StickTrace {
    pub raw: Vec2,
    pub centered: Vec2,
    pub filtered: Vec2,
    pub rotated: Vec2,
    /// Après l'aimant d'angle ; égal à `rotated` s'il est désactivé.
    pub snapped: Vec2,
    /// Magnitude normalisée après zones mortes (0 = bord intérieur, 1 = limite extérieure).
    pub magnitude: f64,
    /// Magnitude après la courbe.
    pub curved: f64,
    pub shaped: Vec2,
    pub scaled: Vec2,
    pub output: Vec2,
    /// Vrai si une limite d'axe, un plafond ou une limite de direction a réduit la valeur.
    pub saturated: bool,
}

#[derive(Clone, Debug)]
pub struct StickPipeline {
    cfg: StickConfig,
    curve: CompiledCurve,
    neutral: bool,
    sin: f64,
    cos: f64,
    held: Vec2,
    smooth: Option<Vec2>,
    drift: Vec2,
}

/// Constantes de la compensation de drift (voir docs/MATHEMATIQUES.md).
const DRIFT_TAU_S: f64 = 2.0;
const DRIFT_MAX: f64 = 0.1;
/// Résidu de lissage ramené à zéro quand le stick est revenu au centre.
const SMOOTH_REST: f64 = 0.001;

impl StickPipeline {
    pub fn new(cfg: &StickConfig) -> Self {
        let (sin, cos) = cfg.rotation_deg.to_radians().sin_cos();
        Self {
            curve: CompiledCurve::new(&cfg.curve),
            neutral: *cfg == StickConfig::default(),
            cfg: cfg.clone(),
            sin,
            cos,
            held: Vec2::ZERO,
            smooth: None,
            drift: Vec2::ZERO,
        }
    }

    /// Oublie l'état des filtres (déconnexion, changement de profil).
    pub fn reset(&mut self) {
        self.held = Vec2::ZERO;
        self.smooth = None;
        self.drift = Vec2::ZERO;
    }

    /// Traite un échantillon. `dt` est le temps écoulé en secondes depuis le précédent.
    pub fn process(&mut self, raw: Vec2, dt: f64) -> StickTrace {
        let raw = raw.sanitized();
        if self.neutral {
            let m = raw.norm();
            return StickTrace {
                raw,
                centered: raw,
                filtered: raw,
                rotated: raw,
                snapped: raw,
                magnitude: m,
                curved: m,
                shaped: raw,
                scaled: raw,
                output: raw,
                saturated: false,
            };
        }
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };

        let c = &self.cfg;
        if c.drift.enabled {
            let d = Vec2::new(raw.x - c.center.x, raw.y - c.center.y);
            if d.norm() < c.drift.window {
                let k = 1.0 - (-dt / DRIFT_TAU_S).exp();
                self.drift.x =
                    (self.drift.x + (d.x - self.drift.x) * k).clamp(-DRIFT_MAX, DRIFT_MAX);
                self.drift.y =
                    (self.drift.y + (d.y - self.drift.y) * k).clamp(-DRIFT_MAX, DRIFT_MAX);
            }
        }
        let centered = Vec2::new(
            recenter(raw.x, c.center.x + self.drift.x),
            recenter(raw.y, c.center.y + self.drift.y),
        );

        // Bruit : la valeur n'est mise à jour que si elle s'écarte d'au moins `noise`.
        // Le stick en butée est toujours transmis pour ne pas perdre la course maximale.
        let mut filtered = centered;
        if c.noise > 0.0 {
            let far = (centered.x - self.held.x).hypot(centered.y - self.held.y) >= c.noise;
            let edge = centered.x.abs().max(centered.y.abs()) >= 1.0;
            // Retombé dans la zone morte, le stick est relâché : retenir la valeur d'avant laisserait une sortie active.
            if far || edge || self.released(centered) {
                self.held = centered;
            }
            filtered = self.held;
        }
        if c.smoothing_ms > 0.0 {
            let k = 1.0 - (-dt * 1000.0 / c.smoothing_ms).exp();
            let p = self.smooth.unwrap_or(filtered);
            let target = filtered;
            filtered = Vec2::new(p.x + (target.x - p.x) * k, p.y + (target.y - p.y) * k);
            // Stick au centre : sans ce seuil, la traîne exponentielle retiendrait l'anti-zone morte.
            if target == Vec2::ZERO && filtered.norm() < SMOOTH_REST {
                filtered = Vec2::ZERO;
            }
            self.smooth = Some(filtered);
        }

        let (rotated, snapped) = self.orient(filtered);

        let mut t = StickTrace {
            raw,
            centered,
            filtered,
            rotated,
            snapped,
            ..StickTrace::default()
        };
        let dz = &c.deadzone;
        let axial = dz.mode == DeadzoneMode::Axial;
        let v = if axial {
            Vec2::new(
                axial_deadzone(snapped.x, dz.inner_x, dz.outer_x),
                axial_deadzone(snapped.y, dz.inner_y, dz.outer_y),
            )
        } else {
            snapped
        };
        let r = v.norm();
        if r <= 1e-12 {
            return t; // centre : aucune direction définie, sortie nulle
        }
        let (dx, dy) = (v.x / r, v.y / r);
        let (inner, outer) = if axial {
            (0.0, c.limit.radius(dx, dy))
        } else {
            self.zone(dx, dy)
        };
        if r <= inner {
            return t;
        }
        // Au-delà de la limite, la forme native garde l'excédent : les diagonales natives survivent.
        let native = c.output.kind == ShapeKind::Native;
        let m = (r - inner) / (outer - inner).max(1e-6);
        t.magnitude = m;
        let f = if m <= 1.0 {
            self.curve.eval(m)
        } else {
            self.curve.eval(1.0) * if native { m } else { 1.0 }
        };
        t.curved = f;

        let shaped = self.shape(dx, dy, m, f);
        t.shaped = shaped;

        let s = &c.sensitivity;
        let scaled = Vec2::new(shaped.x * s.x * s.global, shaped.y * s.y * s.global);
        t.scaled = scaled;
        let (mut o, sat) = self.limit_output(scaled);
        t.saturated = sat;
        if c.invert_x {
            o.x = -o.x;
        }
        if c.invert_y {
            o.y = -o.y;
        }
        t.output = o.sanitized();
        t
    }

    /// Sortie avant sensibilité : direction, course utile `m` et courbe déjà évaluée `f`.
    fn shape(&self, dx: f64, dy: f64, m: f64, f: f64) -> Vec2 {
        let c = &self.cfg;
        let reach = self.reach(dx, dy);
        let adz = &c.anti_deadzone;
        let ramp = |m: f64| {
            if adz.ramp > 0.0 {
                smoothstep(m / adz.ramp)
            } else {
                1.0
            }
        };
        if adz.axial {
            let base = Vec2::new(dx * reach * f, dy * reach * f);
            Vec2::new(
                // Rampe selon la course de chaque axe, avant la courbe : stick à fond à droite, un bruit
                // vertical d'une unité ne fait pas sauter l'autre axe.
                axial_anti(base.x, adz.x * ramp(m * dx.abs())),
                axial_anti(base.y, adz.y * ramp(m * dy.abs())),
            )
        } else {
            let a = self.anti_radius(dx, dy) * ramp(m);
            let out = if a > 0.0 {
                a + (reach - a) * f
            } else {
                reach * f
            };
            Vec2::new(dx * out, dy * out)
        }
    }

    /// Rotation, puis aimant d'angle.
    fn orient(&self, v: Vec2) -> (Vec2, Vec2) {
        let c = &self.cfg;
        let rotated = if c.rotation_deg == 0.0 {
            v
        } else {
            Vec2::new(
                v.x * self.cos - v.y * self.sin,
                v.x * self.sin + v.y * self.cos,
            )
        };
        let snapped = if c.magnet.enabled {
            snap(rotated, &c.magnet)
        } else {
            rotated
        };
        (rotated, snapped)
    }

    /// Vrai si le stick est revenu dans la zone morte intérieure ; en mode axial, si un axe vient d'y revenir.
    fn released(&self, centered: Vec2) -> bool {
        let (_, v) = self.orient(centered);
        let d = &self.cfg.deadzone;
        if d.mode == DeadzoneMode::Axial {
            let (_, h) = self.orient(self.held);
            let back = |v: f64, h: f64, inner: f64| v.abs() <= inner && h.abs() > inner;
            return back(v.x, h.x, d.inner_x) || back(v.y, h.y, d.inner_y);
        }
        let r = v.norm();
        r <= 1e-12 || r <= self.inner_radius(v.x / r, v.y / r)
    }

    /// Limites par direction et saturation : une borne par demi-axe, exacte et sans discontinuité.
    fn limit_output(&self, v: Vec2) -> (Vec2, bool) {
        let c = &self.cfg;
        let l = &c.limits;
        let bx = (if v.x >= 0.0 { l.right } else { l.left }).min(c.saturation);
        let by = (if v.y >= 0.0 { l.up } else { l.down }).min(c.saturation);
        let over = (v.x.abs() / bx).max(v.y.abs() / by);
        if over <= 1.0 {
            return (v, false);
        }
        let o = match c.clamp {
            ClampMode::Axis => Vec2::new(v.x.clamp(-bx, bx), v.y.clamp(-by, by)),
            ClampMode::PreserveAngle => Vec2::new(v.x / over, v.y / over),
        };
        (o, over > 1.0 + 1e-9)
    }

    /// Rayon de la zone morte intérieure dans la direction donnée.
    fn inner_radius(&self, dx: f64, dy: f64) -> f64 {
        let d = &self.cfg.deadzone;
        let (a, b) = (d.inner_x, d.inner_y);
        match d.mode {
            DeadzoneMode::None | DeadzoneMode::Axial => 0.0,
            DeadzoneMode::Radial => elliptic(a, b, dx, dy),
            DeadzoneMode::Square => {
                if a <= 0.0 || b <= 0.0 {
                    0.0
                } else {
                    1.0 / (dx.abs() / a).max(dy.abs() / b)
                }
            }
            DeadzoneMode::Custom => elliptic(a, b, dx, dy) * d.custom.radius(dx, dy),
        }
    }

    /// Rayons intérieur et extérieur dans une direction, dans le repère des zones mortes.
    pub(crate) fn zone(&self, dx: f64, dy: f64) -> (f64, f64) {
        let d = &self.cfg.deadzone;
        let k = 1.0 - (d.outer_x * dx * dx + d.outer_y * dy * dy);
        (self.inner_radius(dx, dy), self.cfg.limit.radius(dx, dy) * k)
    }

    /// Portée de la sortie dans une direction, avant sensibilité.
    pub(crate) fn reach(&self, dx: f64, dy: f64) -> f64 {
        if self.cfg.output.kind == ShapeKind::Native {
            self.cfg.limit.radius(dx, dy)
        } else {
            self.cfg.output.radius(dx, dy)
        }
    }

    /// Ramène un point du repère des zones mortes à la position lue du stick (hors drift estimé).
    fn to_raw(&self, p: Vec2) -> [f64; 2] {
        let x = p.x * self.cos + p.y * self.sin;
        let y = p.y * self.cos - p.x * self.sin;
        let back = |d: f64, c: f64| c + d * if d >= 0.0 { 1.0 - c } else { 1.0 + c };
        [back(x, self.cfg.center.x), back(y, self.cfg.center.y)]
    }

    /// Contours pour l'affichage : la même source que le calcul, échantillonnée sur `n` angles.
    /// Zone morte et limite sont dans le repère de l'entrée brute, la cible dans celui de la sortie.
    pub fn contours(&self, n: usize) -> Contours {
        let c = &self.cfg;
        let d = &c.deadzone;
        let full = self.curve.eval(1.0);
        let mut out = Contours::default();
        for i in 0..=n {
            let (s, co) = (i as f64 / n as f64 * std::f64::consts::TAU).sin_cos();
            let (inner, limit) = if d.mode == DeadzoneMode::Axial {
                // Rectangle où les deux axes sont nuls ; limite obtenue en inversant chaque axe.
                let r = if d.inner_x <= 0.0 || d.inner_y <= 0.0 {
                    0.0
                } else {
                    1.0 / (co.abs() / d.inner_x).max(s.abs() / d.inner_y)
                };
                let l = c.limit.radius(co, s);
                let inv = |v: f64, i: f64, o: f64| (i + v.abs() * (1.0 - o - i)).copysign(v);
                (
                    Vec2::new(co * r, s * r),
                    Vec2::new(
                        inv(co * l, d.inner_x, d.outer_x),
                        inv(s * l, d.inner_y, d.outer_y),
                    ),
                )
            } else {
                let (a, b) = self.zone(co, s);
                (Vec2::new(co * a, s * a), Vec2::new(co * b, s * b))
            };
            // À 100 % de course : le même calcul que la sortie, courbe et anti-zone morte comprises.
            // La forme native laisse passer ce qui dépasse : sa sortie peut sortir de ce contour.
            let end = self.shape(co, s, 1.0, full);
            let mut o = self
                .limit_output(Vec2::new(
                    end.x * c.sensitivity.x * c.sensitivity.global,
                    end.y * c.sensitivity.y * c.sensitivity.global,
                ))
                .0;
            if c.invert_x {
                o.x = -o.x;
            }
            if c.invert_y {
                o.y = -o.y;
            }
            out.inner.push(self.to_raw(inner));
            out.limit.push(self.to_raw(limit));
            out.target.push([o.x, o.y]);
        }
        out
    }

    /// Rayon de l'anti-zone morte radiale dans une direction.
    pub(crate) fn anti_radius(&self, dx: f64, dy: f64) -> f64 {
        elliptic(self.cfg.anti_deadzone.x, self.cfg.anti_deadzone.y, dx, dy)
    }

    pub fn curve_at(&self, x: f64) -> f64 {
        self.curve.eval(x)
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Contours {
    pub inner: Vec<[f64; 2]>,
    pub limit: Vec<[f64; 2]>,
    pub target: Vec<[f64; 2]>,
}

/// Chaîne sans filtre temporel, pour une position tenue.
fn held(cfg: &StickConfig) -> StickPipeline {
    let mut c = cfg.clone();
    c.noise = 0.0;
    c.smoothing_ms = 0.0;
    c.drift.enabled = false;
    StickPipeline::new(&c)
}

/// Sortie d'une seule position tenue, calculée par la vraie chaîne.
pub fn response_at(cfg: &StickConfig, raw: Vec2) -> Vec2 {
    held(cfg).process(raw, 0.0).output
}

/// Réponse statique du réglage : la sortie pour une grille n × n de positions du stick,
/// de (−1 ; −1) à (1 ; 1), ligne par ligne depuis le bas. C'est la vraie chaîne qui calcule ;
/// seuls les filtres temporels, sans objet pour une position tenue, sont écartés.
pub fn response_map(cfg: &StickConfig, n: usize) -> Vec<(Vec2, bool)> {
    let mut p = held(cfg);
    let at = |i: usize| i as f64 / (n.max(2) - 1) as f64 * 2.0 - 1.0;
    let mut out = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let t = p.process(Vec2::new(at(x), at(y)), 0.0);
            out.push((t.output, t.saturated));
        }
    }
    out
}

/// Aimant d'angle. À moins de `angle_deg` d'un axe, la direction devient exactement cet axe ;
/// sur `blend_deg` au-delà, elle rejoint linéairement la direction réelle. La norme est conservée.
fn snap(v: Vec2, m: &Magnet) -> Vec2 {
    let r = v.norm();
    if r <= 1e-12 {
        return v;
    }
    let step = 360.0 / f64::from(m.directions);
    let a = v.y.atan2(v.x).to_degrees();
    let k = (a / step).round();
    let d = a - k * step;
    let (w, end) = (m.angle_deg, m.angle_deg + m.blend_deg);
    if d.abs() >= end {
        return v;
    }
    if d.abs() > w {
        let nd = ((d.abs() - w) * end / m.blend_deg).copysign(d);
        let (s, c) = (k * step + nd).to_radians().sin_cos();
        return Vec2::new(r * c, r * s);
    }
    // Directions écrites en toutes lettres : l'autre axe vaut exactement zéro, sans résidu de cosinus.
    const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let (x, y) = match ((k * step) as i32).rem_euclid(360) {
        0 => (1.0, 0.0),
        45 => (D, D),
        90 => (0.0, 1.0),
        135 => (-D, D),
        180 => (-1.0, 0.0),
        225 => (-D, -D),
        270 => (0.0, -1.0),
        _ => (D, -D),
    };
    Vec2::new(r * x, r * y)
}

/// Décale le centre puis étire chaque demi-axe pour que ±1 reste atteignable.
fn recenter(v: f64, c: f64) -> f64 {
    if c == 0.0 {
        return v;
    }
    let d = v - c;
    if d >= 0.0 {
        d / (1.0 - c)
    } else {
        d / (1.0 + c)
    }
}

fn axial_deadzone(v: f64, inner: f64, outer: f64) -> f64 {
    let a = v.abs();
    if a <= inner {
        0.0
    } else {
        ((a - inner) / (1.0 - outer - inner).max(1e-6))
            .min(1.0)
            .copysign(v)
    }
}

fn axial_anti(v: f64, a: f64) -> f64 {
    if v == 0.0 || a <= 0.0 {
        v
    } else {
        (a + (1.0 - a) * v.abs()).copysign(v)
    }
}

/// Rayon de l'ellipse de demi-axes (a, b) dans une direction unitaire ; nul si un demi-axe est nul.
fn elliptic(a: f64, b: f64, dx: f64, dy: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 {
        0.0
    } else if a == b {
        a
    } else {
        1.0 / (dx / a).hypot(dy / b)
    }
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Debug)]
pub struct TriggerPipeline {
    cfg: TriggerConfig,
    curve: CompiledCurve,
    neutral: bool,
    on: bool,
}

/// Hystérésis du mode numérique : évite les basculements dus au bruit autour du seuil.
const DIGITAL_HYSTERESIS: f64 = 0.03;

impl TriggerPipeline {
    pub fn new(cfg: &TriggerConfig) -> Self {
        Self {
            curve: CompiledCurve::new(&cfg.curve),
            neutral: *cfg == TriggerConfig::default(),
            cfg: cfg.clone(),
            on: false,
        }
    }
    pub fn reset(&mut self) {
        self.on = false;
    }
    pub fn process(&mut self, v: f64) -> f64 {
        let v = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.neutral {
            return v;
        }
        let c = &self.cfg;
        if c.digital {
            self.on = if self.on {
                // Seuil très bas : la moitié suffit, sinon une gâchette qui ne revient pas à 0 resterait à fond.
                v >= c.threshold - DIGITAL_HYSTERESIS.min(c.threshold / 2.0)
            } else {
                v >= c.threshold
            };
            return if self.on { c.max } else { 0.0 };
        }
        if v <= c.inner {
            return 0.0;
        }
        let m = ((v - c.inner) / (1.0 - c.outer - c.inner).max(1e-6)).min(1.0);
        (c.min + (c.max - c.min) * self.curve.eval(m)).clamp(0.0, 1.0)
    }
}

/// Résultat complet pour une manette.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct PadTrace {
    pub left: StickTrace,
    pub right: StickTrace,
    pub output: PadState,
}

#[derive(Clone, Debug)]
pub struct PadPipeline {
    pub left: StickPipeline,
    pub right: StickPipeline,
    pub lt: TriggerPipeline,
    pub rt: TriggerPipeline,
    /// Pour chaque bouton source (ordre `button::ALL`), le masque émis.
    map: [u16; 14],
}

impl PadPipeline {
    pub fn new(p: &Profile) -> Self {
        let mut map = [0; 14];
        for (i, m) in map.iter_mut().enumerate() {
            *m = p
                .buttons
                .get(i)
                .copied()
                .flatten()
                .map_or(0, |t| button::ALL.get(t as usize).copied().unwrap_or(0));
        }
        Self {
            left: StickPipeline::new(&p.left),
            right: StickPipeline::new(&p.right),
            lt: TriggerPipeline::new(&p.lt),
            rt: TriggerPipeline::new(&p.rt),
            map,
        }
    }

    pub fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
        self.lt.reset();
        self.rt.reset();
    }

    pub fn map_buttons(&self, b: u16) -> u16 {
        button::ALL.iter().zip(self.map).fold(
            0,
            |acc, (&src, dst)| if b & src != 0 { acc | dst } else { acc },
        )
    }

    pub fn process(&mut self, s: &PadState, dt: f64) -> PadTrace {
        let left = self.left.process(s.left, dt);
        let right = self.right.process(s.right, dt);
        let output = PadState {
            left: left.output,
            right: right.output,
            lt: self.lt.process(s.lt),
            rt: self.rt.process(s.rt),
            buttons: self.map_buttons(s.buttons),
        };
        PadTrace {
            left,
            right,
            output,
        }
    }
}
