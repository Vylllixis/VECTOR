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
    /// Secteurs creux, sans doute mal appuyés : hors correction et hors dispersion.
    pub dips: Vec<usize>,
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

/// Directions d'un secteur de 10°, dans le sens trigonométrique.
fn way(sector: usize) -> &'static str {
    const WAYS: [&str; 8] = [
        "la droite",
        "le haut à droite",
        "le haut",
        "le haut à gauche",
        "la gauche",
        "le bas à gauche",
        "le bas",
        "le bas à droite",
    ];
    WAYS[((sector as f64 + 0.5) / SECTORS as f64 * 8.0).round() as usize % 8]
}

/// Creux de quatre secteurs entiers au plus (40 à 60° selon sa position), nettement plus courts que la butée des deux côtés. Une butée, même usée ou carrée, varie
/// progressivement : un tel creux vient presque toujours d'un tour mal appuyé. Près de 1, rien n'est douteux.
pub fn dips(sectors: &[f64]) -> Vec<usize> {
    let n = sectors.len();
    let at = |i: usize| sectors[i % n];
    let mut low = vec![false; n];
    for i in 0..n {
        for w in 1..=4 {
            let run = || (i..i + w).map(at);
            let top = run().fold(0.0, f64::max);
            // Le voisin peut être un bord en pente, ou ne pas avoir été parcouru : le suivant compte alors aussi.
            // Resté près du fond, il fait partie d'un creux plus large, jugé dans une autre fenêtre.
            let bottom = run().fold(f64::MAX, f64::min);
            let side = |near: f64, far: f64| {
                if near == 0.0 || near > 1.1 * bottom {
                    near.max(far)
                } else {
                    near
                }
            };
            let sides = side(at(i + n - 1), at(i + n - 2)).min(side(at(i + w), at(i + w + 1)));
            // Une butée carrée courte creuse déjà ses faces de 15 % sur 30°.
            let share = if w <= 2 { 0.85 } else { 0.8 };
            if run().all(|r| r > 0.0) && top < 0.9 && top < share * sides {
                (i..i + w).for_each(|k| low[k % n] = true);
            }
        }
    }
    (0..n).filter(|&i| low[i]).collect()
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
    // P99, celui de la zone morte proposée : un effleurement de 80 ms suffirait à la fausser.
    if rest_stats.p99 > 0.15 {
        return Err(
            "Étape repos : le stick a bougé. Recommencez cette étape sans le toucher. S’il ne l’était pas, c’est un défaut matériel.".into(),
        );
    }
    if center.norm() > 0.3 {
        return Err(format!("Étape repos : le stick s’arrête à {:.0} % du centre, trop loin pour une correction. S’il n’était pas tenu, c’est un défaut matériel.", center.norm() * 100.0));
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
    let low = dips(&sectors);
    let clean = Summary::of(
        (0..SECTORS)
            .filter(|i| !low.contains(i))
            .map(|i| sectors[i])
            .filter(|r| *r > 0.0),
    )
    .unwrap_or_default();
    let circularity_error = 100.0 * clean.std_dev / clean.mean.max(1e-9);

    // À moins de 25° de la direction demandée : une diagonale ne compte pas pour deux directions.
    let max_dot = |step: Step, dx: f64, dy: f64| {
        rec.samples(step)
            .iter()
            .map(|v| Vec2::new(v.x - center.x, v.y - center.y))
            .map(|d| (d.x * dx + d.y * dy, d.norm()))
            .filter(|(along, r)| *along >= 0.906 * r)
            .fold(0.0, |m, (along, _)| f64::max(m, along))
    };
    let cardinals = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .map(|(x, y)| max_dot(Step::Cardinals, x, y));
    // Une direction oubliée donnerait un maximum proche de zéro, affiché comme une mesure.
    let missed = |v: &[f64; 4], first: usize| {
        let names: Vec<_> = (0..4)
            .filter(|&i| v[i] < 0.5 * s.median)
            .map(|i| way(first + i * 9))
            .collect();
        (!names.is_empty()).then(|| names.join(", "))
    };
    if let Some(w) = missed(&cardinals, 0) {
        return Err(format!(
            "Étape directions : poussez à fond et bien droit vers {w}."
        ));
    }
    let k = std::f64::consts::FRAC_1_SQRT_2;
    let diagonals =
        [(k, k), (-k, k), (-k, -k), (k, -k)].map(|(x, y)| max_dot(Step::Diagonals, x, y));
    if let Some(w) = missed(&diagonals, 4) {
        return Err(format!(
            "Étape diagonales : poussez à fond vers {w}, à mi-chemin entre les deux axes."
        ));
    }

    let rel = rec.samples(Step::Release);
    if rel.len() < 100 {
        return Err("Étape relâchement : capture trop courte. Recommencez cette étape.".into());
    }
    let (before, tail) = rel.split_at(rel.len() - rel.len() / 4);
    // Sans poussée, « erreur de retour 0 % » serait une fausse mesure.
    let from_center = |v: &Vec2| (v.x - center.x).hypot(v.y - center.y);
    let pushed = |v: &[Vec2]| v.iter().map(from_center).fold(0.0, f64::max) >= 0.5 * s.median;
    if !pushed(before) && pushed(tail) {
        return Err("Étape relâchement : le stick a été poussé trop tard. Poussez-le et lâchez-le dès le début, puis n’y touchez plus.".into());
    }
    if !pushed(before) {
        return Err("Étape relâchement : le stick n’a pas été poussé. Poussez-le à fond, lâchez-le d’un coup, puis n’y touchez plus.".into());
    }
    // Médiane : la fin d'un relâchement tardif ne s'y mélange pas au repos.
    let med = |f: fn(&Vec2) -> f64| Summary::of(tail.iter().map(f)).map_or(0.0, |s| s.median);
    let end = Vec2::new(med(|v| v.x), med(|v| v.y));
    let release_error = from_center(&end);

    if release_error > 0.15 {
        return Err("Étape relâchement : le stick n’est pas revenu au centre. Lâchez-le complètement avant la fin de la capture. S’il l’était, c’est un défaut matériel.".into());
    }
    let spread = Summary::of(tail.iter().map(|v| (v.x - end.x).hypot(v.y - end.y)));
    if spread.is_some_and(|d| d.p95 > 0.05 + rest_stats.p99) {
        return Err("Étape relâchement : le stick bougeait encore à la fin. Lâchez-le plus tôt, puis n’y touchez plus.".into());
    }

    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    let mut proposal = base.clone();
    let mut notes = Vec::new();
    proposal.center = Vec2::new(round(center.x), round(center.y));
    // Le recentrage étire chaque demi-axe : zone morte et butée la plus faible se mesurent après cette étape.
    let mut centering = StickPipeline::new(&StickConfig {
        center: proposal.center,
        ..StickConfig::default()
    });
    let mut recentered = |v: &Vec2| centering.process(*v, 0.0).centered;
    let noise = Summary::of(rest.iter().map(|v| recentered(v).norm())).map_or(0.0, |s| s.p99);
    let back = recentered(&end).norm();
    // Zone morte : bruit P99 ou erreur de retour (le plus grand), marge de 25 %.
    let dz = (noise.max(back) * 1.25 * 1000.0).ceil() / 1000.0;
    if dz >= 0.002 {
        proposal.deadzone.mode = DeadzoneMode::Radial;
        // 27 % au plus : bruit et erreur de retour dépassant 15 %, ou centre dépassant 30 %, sont refusés plus haut.
        proposal.deadzone.inner_x = dz;
        proposal.deadzone.inner_y = dz;
        notes.push(format!("Zone morte radiale proposée : {:.1} %, soit le plus grand du bruit P99 et de l’erreur de retour une fois le centre corrigé, avec 25 % de marge.", dz * 100.0));
    } else {
        notes.push(
            "Bruit et erreur de retour inférieurs à 0,2 % : aucune zone morte n’est proposée."
                .into(),
        );
    }
    let inner = match proposal.deadzone.mode {
        DeadzoneMode::None => 0.0,
        _ => proposal.deadzone.inner_x.min(proposal.deadzone.inner_y),
    };
    // Un tremblement ordinaire a un P99 voisin de trois fois sa médiane. Bien au-delà, quelques instants ont décidé.
    if rest_stats.p99 > 0.03 && rest_stats.p99 > 5.0 * rest_stats.median {
        notes.push("Cette zone morte vient de quelques instants agités, pas d’un tremblement régulier. Si le stick a été effleuré pendant l’étape repos, recommencez avant d’appliquer.".into());
    } else if rest_stats.max > 0.01_f64.max(2.0 * dz).max(inner) {
        // Le P99 ignore 1 % des lectures, soit dix par seconde : un pic bien plus haut se dit.
        notes.push(format!("Au repos, de rares pics atteignent {:.1} % et ne sont pas couverts. S’ils reviennent à chaque calibration, montez la zone morte à la main.", rest_stats.max * 100.0));
    }
    if seen.len() < SECTORS {
        notes.push(format!("{} secteurs sur {SECTORS} n’ont pas été parcourus pendant la rotation : rien n’est dit de la butée à ces endroits.", SECTORS - seen.len()));
    }
    let turned: Vec<Vec2> = rot.iter().map(recentered).collect();
    let reach = sector_maxima(&turned, Vec2::ZERO);
    if let Some(&i) = low
        .iter()
        .min_by(|a, b| sectors[**a].total_cmp(&sectors[**b]))
    {
        notes.push(format!("Vers {}, le stick est allé nettement moins loin que juste à côté : {:.0} %. Ce creux n’est pas compté dans la correction. Recommencez en gardant le stick appuyé contre le bord ; s’il revient, la butée est abîmée à cet endroit.", way(i), sectors[i] * 100.0));
    }
    let (short, weakest) = (0..SECTORS)
        .filter(|i| reach[*i] > 0.0 && !low.contains(i))
        .map(|i| (i, reach[i]))
        .fold((0, f64::MAX), |m, v| if v.1 < m.1 { v } else { m });
    // Trop large pour être écarté, mais rien ne distingue une usure d'un stick mal appuyé : la personne, elle, le sait.
    if weakest < 0.85 * s.median {
        notes.push(format!("Vers {}, le stick va nettement moins loin sur une large zone : {:.0} %. Si vous ne l’y appuyiez pas contre le bord, refaites la rotation avant d’appliquer.", way(short), weakest * 100.0));
    }
    if weakest < 0.995 {
        let o = ((1.0 - weakest + 0.005) * 1000.0).ceil() / 1000.0;
        proposal.deadzone.outer_x = o.min(0.3);
        proposal.deadzone.outer_y = o.min(0.3);
        if proposal.deadzone.mode == DeadzoneMode::Axial {
            proposal.deadzone.mode = DeadzoneMode::Radial;
        }
        let but = if low.is_empty() {
            ""
        } else {
            ", hors creux signalé"
        };
        // Course obtenue avant la courbe, avec la zone morte intérieure.
        let gets = (weakest - inner) / (0.7 - inner);
        notes.push(if gets >= 0.995 {
            format!("Zone morte extérieure proposée : {:.1} %, pour atteindre 100 % même dans la direction la plus faible{but}.", o.min(0.3) * 100.0)
        } else {
            format!("Zone morte extérieure proposée : 30 %, le maximum conseillé. La direction la plus faible{but} n’atteindra que {:.0} % de course.", gets * 100.0)
        });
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
        dips: low,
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
