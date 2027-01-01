//! Analyse de calibration en six étapes et proposition de correction.
use crate::pipeline::StickPipeline;
use crate::profile::{DeadzoneMode, StickConfig};
use crate::state::Vec2;
use crate::stats::Summary;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Rest,
    Rotation,
    Cardinals,
    Diagonals,
    Release,
}
pub const STEPS: [Step; 5] = [
    Step::Rest,
    Step::Rotation,
    Step::Cardinals,
    Step::Diagonals,
    Step::Release,
];
/// Bornes mémoire : 60 s à 1 000 Hz par étape.
pub const MAX_SAMPLES: usize = 60_000;
/// Secteurs angulaires de 10° utilisés pour la circularité.
pub const SECTORS: usize = 36;

#[derive(Clone, Debug, Default)]
pub struct Recorder {
    /// Partagées : l'analyse lit les captures sans les copier ni retenir le fil de lecture.
    data: [Arc<Vec<Vec2>>; 5],
}

impl Recorder {
    pub fn push(&mut self, step: Step, v: Vec2) {
        let d = &mut self.data[step as usize];
        if d.len() < MAX_SAMPLES {
            Arc::make_mut(d).push(v); // sans copie : `restart` a donné à l'étape sa propre mémoire
        }
    }
    /// Réserve la mémoire d'avance : aucune allocation pendant la capture.
    pub fn restart(&mut self, step: Step) {
        self.data[step as usize] = Arc::new(Vec::with_capacity(MAX_SAMPLES));
    }
    pub fn count(&self, step: Step) -> usize {
        self.data[step as usize].len()
    }
    pub fn samples(&self, step: Step) -> &[Vec2] {
        &self.data[step as usize]
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub center: Vec2,
    /// Distance au centre moyen pendant le repos.
    pub rest: Summary,
    /// Rayon maximal par secteur de 10° ; 0 = secteur non parcouru.
    pub sectors: Vec<f64>,
    pub coverage: f64,
    /// Coefficient de variation du rayon maximal (%). 0 = cercle parfait.
    pub circularity_error: f64,
    /// Maxima droite, haut, gauche, bas.
    pub cardinals: [f64; 4],
    /// Normes maximales NE, NO, SO, SE.
    pub diagonals: [f64; 4],
    /// Position moyenne en fin de relâchement, relative au centre au repos.
    pub release_error: f64,
    pub proposal: StickConfig,
    pub notes: Vec<String>,
}

pub fn sector_maxima(samples: &[Vec2], center: Vec2) -> Vec<f64> {
    let mut m = vec![0.0f64; SECTORS];
    for v in samples {
        let d = Vec2::new(v.x - center.x, v.y - center.y);
        let r = d.norm();
        if r > 0.3 {
            let a = d.y.atan2(d.x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
            let i = (a * SECTORS as f64) as usize % SECTORS;
            m[i] = m[i].max(r);
        }
    }
    m
}

pub fn analyze(rec: &Recorder, base: &StickConfig) -> Result<Report, String> {
    let rest = rec.samples(Step::Rest);
    if rest.len() < 100 {
        return Err("Étape repos : au moins 100 échantillons sont nécessaires.".into());
    }
    // Médiane par axe : insensible à un effleurement ponctuel.
    let med = |f: fn(&Vec2) -> f64| Summary::of(rest.iter().map(f)).map_or(0.0, |s| s.median);
    let center = Vec2::new(med(|v| v.x), med(|v| v.y));
    let rest_stats = Summary::of(rest.iter().map(|v| (v.x - center.x).hypot(v.y - center.y)))
        .unwrap_or_default();
    if center.norm() > 0.3 || rest_stats.p95 > 0.15 {
        return Err(
            "Le stick a bougé pendant l’étape repos. Recommencez cette étape sans le toucher."
                .into(),
        );
    }

    let rot = rec.samples(Step::Rotation);
    let sectors = sector_maxima(rot, center);
    let seen: Vec<f64> = sectors.iter().copied().filter(|r| *r > 0.0).collect();
    let coverage = seen.len() as f64 / SECTORS as f64;
    if coverage < 0.9 {
        return Err(format!("Étape rotation : {} secteurs sur {SECTORS} parcourus. Faites au moins deux tours complets en butée.", seen.len()));
    }
    let s = Summary::of(seen.iter().copied()).unwrap_or_default();
    if s.median < 0.7 {
        return Err("Étape rotation : le stick n’a pas atteint la butée. Tournez-le en appui contre le bord.".into());
    }
    let circularity_error = 100.0 * s.std_dev / s.mean.max(1e-9);

    let max_dot = |step: Step, dx: f64, dy: f64| {
        rec.samples(step)
            .iter()
            .map(|v| (v.x - center.x) * dx + (v.y - center.y) * dy)
            .fold(0.0, f64::max)
    };
    let cardinals = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .map(|(x, y)| max_dot(Step::Cardinals, x, y));
    // Une direction oubliée donnerait un maximum proche de zéro, affiché comme une mesure.
    let missed = |v: &[f64; 4]| v.iter().any(|m| *m < 0.5 * s.median);
    if missed(&cardinals) {
        return Err(
            "Étape directions : poussez à fond à droite, en haut, à gauche et en bas.".into(),
        );
    }
    let k = std::f64::consts::FRAC_1_SQRT_2;
    let diagonals =
        [(k, k), (-k, k), (-k, -k), (k, -k)].map(|(x, y)| max_dot(Step::Diagonals, x, y));
    if missed(&diagonals) {
        return Err("Étape diagonales : poussez à fond dans les quatre diagonales.".into());
    }

    let rel = rec.samples(Step::Release);
    if rel.len() < 100 {
        return Err("Étape relâchement : capture trop courte. Recommencez cette étape.".into());
    }
    let tail = &rel[rel.len() - rel.len() / 4..];
    let n = tail.len().max(1) as f64;
    let end = tail
        .iter()
        .fold(Vec2::ZERO, |a, v| Vec2::new(a.x + v.x / n, a.y + v.y / n));
    let release_error = if tail.is_empty() {
        0.0
    } else {
        (end.x - center.x).hypot(end.y - center.y)
    };

    if release_error > 0.15 {
        return Err("Étape relâchement : le stick n’est pas revenu au centre. Lâchez-le complètement avant la fin de la capture.".into());
    }

    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let mut proposal = base.clone();
    let mut notes = Vec::new();
    proposal.center = Vec2::new(round(center.x), round(center.y));
    // Zone morte : bruit P99 ou erreur de retour (le plus grand), marge de 25 %.
    let dz = (rest_stats.p99.max(release_error) * 1.25 * 1000.0).ceil() / 1000.0;
    if dz >= 0.002 {
        proposal.deadzone.mode = DeadzoneMode::Radial;
        proposal.deadzone.inner_x = dz.min(0.2);
        proposal.deadzone.inner_y = dz.min(0.2);
        notes.push(format!("Zone morte radiale proposée : {:.1} %, soit le plus grand du bruit P99 et de l’erreur de retour, avec 25 % de marge.", dz.min(0.2) * 100.0));
    } else {
        notes.push(
            "Bruit et erreur de retour inférieurs à 0,2 % : aucune zone morte n’est proposée."
                .into(),
        );
    }
    // Le recentrage étire chaque demi-axe : la butée la plus faible se mesure après cette étape.
    let mut centering = StickPipeline::new(&StickConfig {
        center: proposal.center,
        ..StickConfig::default()
    });
    let recentered: Vec<Vec2> = rot
        .iter()
        .map(|v| centering.process(*v, 0.0).centered)
        .collect();
    let weakest = sector_maxima(&recentered, Vec2::ZERO)
        .into_iter()
        .filter(|r| *r > 0.0)
        .fold(f64::MAX, f64::min);
    if weakest < 0.995 {
        let o = ((1.0 - weakest + 0.005) * 1000.0).ceil() / 1000.0;
        proposal.deadzone.outer_x = o.min(0.3);
        proposal.deadzone.outer_y = o.min(0.3);
        if proposal.deadzone.mode == DeadzoneMode::Axial {
            proposal.deadzone.mode = DeadzoneMode::Radial;
        }
        notes.push(format!("Zone morte extérieure proposée : {:.1} %, pour atteindre 100 % même dans la direction la plus faible.", o.min(0.3) * 100.0));
    }
    if base.deadzone.mode != DeadzoneMode::None && proposal.deadzone.mode != base.deadzone.mode {
        notes.push("Le type de votre zone morte actuelle serait remplacé par « Radiale » : il serait à refaire.".into());
    }
    if center.norm() >= 0.001 {
        notes.push(format!(
            "Centre corrigé de {:+.3} en X et {:+.3} en Y.",
            -center.x, -center.y
        ));
    }
    // Virgule décimale dans les textes destinés à l'interface.
    for n in &mut notes {
        *n = decimal_comma(n);
    }
    let mut e = Vec::new();
    proposal.validate("Correction", &mut e);
    if let Some(m) = e.into_iter().next() {
        return Err(m);
    }
    Ok(Report {
        center,
        rest: rest_stats,
        sectors,
        coverage,
        circularity_error,
        cardinals,
        diagonals,
        release_error,
        proposal,
        notes,
    })
}

fn decimal_comma(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    c.iter()
        .enumerate()
        .map(|(i, &x)| {
            if x == '.'
                && i > 0
                && c[i - 1].is_ascii_digit()
                && c.get(i + 1).is_some_and(char::is_ascii_digit)
            {
                ','
            } else {
                x
            }
        })
        .collect()
}
