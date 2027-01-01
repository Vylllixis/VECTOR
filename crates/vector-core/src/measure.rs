//! Mesures sur capture brute : repos, circularité, retour au centre. Aucun lissage.
use crate::calib::{dips, sector_maxima, SECTORS};
use crate::state::Vec2;
use crate::stats::Summary;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    pub t: f64,
    pub v: Vec2,
}
/// Borne mémoire d'une capture : 60 s à 1 000 Hz.
pub const MAX_CAPTURE: usize = 60_000;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rest {
    /// Position moyenne : c'est le drift statique.
    pub mean: Vec2,
    /// Écart-type par axe : c'est le bruit.
    pub noise: Vec2,
    /// Distance instantanée au centre moyen.
    pub distance: Summary,
    /// Déplacement du centre entre le premier et le dernier quart de la capture.
    pub wander: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Circularity {
    pub sectors: Vec<f64>,
    /// Secteurs creux, sans doute mal appuyés.
    pub dips: Vec<usize>,
    pub coverage: f64,
    /// Rayon maximal par secteur parcouru.
    pub radius: Summary,
    /// Écart moyen au cercle unité, en %.
    pub unit_error: f64,
    /// Maxima droite, haut, gauche, bas, sur la composante de l'axe.
    pub axis_max: [f64; 4],
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Returns {
    pub events: usize,
    /// Durée entre le passage sous 80 % et l'arrivée durable à moins de 5 % du repos final, en ms.
    pub settle_ms: Option<Summary>,
    /// Dépassement maximal au-delà du centre, en unité normalisée.
    pub overshoot: Option<Summary>,
    /// Position finale par rapport à (0, 0).
    pub residual: Option<Summary>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measures {
    pub samples: usize,
    pub duration_s: f64,
    pub rest: Option<Rest>,
    pub circularity: Option<Circularity>,
    pub returns: Option<Returns>,
}

fn mean(s: &[Timed]) -> Vec2 {
    let n = s.len().max(1) as f64;
    s.iter().fold(Vec2::ZERO, |a, p| {
        Vec2::new(a.x + p.v.x / n, a.y + p.v.y / n)
    })
}
fn dist(a: Vec2, b: Vec2) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

pub fn rest(s: &[Timed]) -> Option<Rest> {
    let m = mean(s);
    let distance = Summary::of(s.iter().map(|p| dist(p.v, m)))?;
    let q = (s.len() / 4).max(1);
    Some(Rest {
        mean: m,
        noise: Vec2::new(
            Summary::of(s.iter().map(|p| p.v.x))?.std_dev,
            Summary::of(s.iter().map(|p| p.v.y))?.std_dev,
        ),
        distance,
        wander: dist(mean(&s[..q]), mean(&s[s.len() - q..])),
    })
}

pub fn circularity(s: &[Timed]) -> Option<Circularity> {
    let v: Vec<Vec2> = s.iter().map(|p| p.v).collect();
    let sectors = sector_maxima(&v, Vec2::ZERO);
    let seen: Vec<f64> = sectors.iter().copied().filter(|r| *r > 0.0).collect();
    let max = |f: fn(&Vec2) -> f64| v.iter().map(f).fold(0.0, f64::max);
    Some(Circularity {
        coverage: seen.len() as f64 / SECTORS as f64,
        radius: Summary::of(seen.iter().copied())?,
        unit_error: 100.0 * seen.iter().map(|r| (r - 1.0).abs()).sum::<f64>() / seen.len() as f64,
        axis_max: [max(|v| v.x), max(|v| v.y), max(|v| -v.x), max(|v| -v.y)],
        dips: dips(&sectors),
        sectors,
    })
}

pub fn returns(s: &[Timed]) -> Returns {
    const START: f64 = 0.8;
    const NEAR: f64 = 0.05;
    /// Temps passé près du centre pour valider un relâchement.
    const HOLD_S: f64 = 0.15;
    let (mut settle, mut over, mut resid) = (vec![], vec![], vec![]);
    let mut i = 1;
    while i < s.len() {
        if !(s[i - 1].v.norm() >= START && s[i].v.norm() < START) {
            i += 1;
            continue;
        }
        // Fenêtre jusqu'à la prochaine poussée, 1 s au plus.
        let end = (i..s.len())
            .find(|&j| s[j].t - s[i].t > 1.0 || (j > i && s[j].v.norm() >= START))
            .unwrap_or(s.len());
        let mut w = &s[i..end];
        // Coupée par une nouvelle poussée : sa montée n'appartient pas à ce retour.
        if end < s.len() && s[end].v.norm() >= START {
            let med = |f: fn(&Timed) -> f64| Summary::of(w.iter().map(f)).map_or(0.0, |m| m.median);
            let stop = Vec2::new(med(|p| p.v.x), med(|p| p.v.y));
            let last = w.iter().rposition(|p| dist(p.v, stop) < NEAR);
            w = &w[..last.map_or(w.len(), |k| k + 1)];
        }
        let tail = &w[w.partition_point(|p| p.t < w[w.len() - 1].t - HOLD_S)..];
        let fin = mean(tail);
        let settled = fin.norm() < 0.2
            && w[w.len() - 1].t - w[0].t >= HOLD_S
            && tail.iter().all(|p| dist(p.v, fin) < NEAR);
        if settled {
            let last_far = w
                .iter()
                .rposition(|p| dist(p.v, fin) >= NEAR)
                .map_or(0, |k| (k + 1).min(w.len() - 1));
            settle.push((w[last_far].t - w[0].t) * 1000.0);
            let d = s[i - 1].v;
            let n = d.norm();
            over.push(
                w.iter()
                    .map(|p| -((p.v.x - fin.x) * d.x + (p.v.y - fin.y) * d.y) / n)
                    .fold(0.0, f64::max),
            );
            resid.push(fin.norm());
        }
        i = end.max(i + 1);
    }
    Returns {
        events: settle.len(),
        settle_ms: Summary::of(settle),
        overshoot: Summary::of(over),
        residual: Summary::of(resid),
    }
}

/// Seule la partie pertinente est renvoyée : le repos n'a de sens que sans mouvement.
pub fn analyze(s: &[Timed]) -> Measures {
    // Le repos se juge sur ce qui bouge, pas sur la distance à zéro : un stick décalé peut être immobile.
    let med = |f: fn(&Timed) -> f64| Summary::of(s.iter().map(f)).map_or(0.0, |m| m.median);
    let center = Vec2::new(med(|p| p.v.x), med(|p| p.v.y));
    let peak = s.iter().map(|p| dist(p.v, center)).fold(0.0, f64::max);
    let lasts = s.len() > 1 && s[s.len() - 1].t - s[0].t >= 1.0;
    let r = returns(s);
    Measures {
        samples: s.len(),
        duration_s: if s.len() > 1 {
            s[s.len() - 1].t - s[0].t
        } else {
            0.0
        },
        rest: if lasts && peak < 0.2 && center.norm() <= 0.3 {
            rest(s)
        } else {
            None
        },
        circularity: circularity(s),
        returns: (r.events > 0).then_some(r),
    }
}
