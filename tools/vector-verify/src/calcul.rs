//! Fonctions pures : aucune ne touche à Windows, toutes sont testées.

/// Position d'un stick, normalisée.
pub type Point = (f64, f64);

/// Négatif / 32768, positif / 32767 : les deux extrêmes donnent exactement -1 et +1.
pub fn normaliser(brut: i16) -> f64 {
    let v = f64::from(brut);
    if brut < 0 { v / 32768.0 } else { v / 32767.0 }
}

pub fn norme((x, y): Point) -> f64 {
    x.hypot(y)
}

/// Angle en degrés : 0 = droite, 90 = haut, ]-180 ; 180].
pub fn angle((x, y): Point) -> f64 {
    y.atan2(x).to_degrees()
}

pub fn ecart(a: Point, b: Point) -> f64 {
    norme((a.0 - b.0, a.1 - b.1))
}

pub const SECTEURS: [&str; 8] =
    ["droite", "haut-droite", "haut", "haut-gauche", "gauche", "bas-gauche", "bas", "bas-droite"];

/// Secteur de 45° centré sur chacune des huit directions.
pub fn secteur(p: Point) -> usize {
    (angle(p) / 45.0).round().rem_euclid(8.0) as usize
}

/// Norme maximale atteinte dans chaque secteur ; `None` si le secteur n'a pas été visité.
/// Sous 0,05 l'angle n'a pas de sens : ces points sont ignorés.
pub fn norme_max_par_secteur(points: impl Iterator<Item = Point>) -> [Option<f64>; 8] {
    let mut max = [None; 8];
    for p in points.filter(|p| norme(*p) >= 0.05) {
        let case: &mut Option<f64> = &mut max[secteur(p)];
        *case = Some(case.map_or(norme(p), |m| m.max(norme(p))));
    }
    max
}

pub fn min_max(valeurs: impl Iterator<Item = f64>) -> (f64, f64) {
    valeurs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
}

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub n: usize,
    pub moyenne: f64,
    pub mediane: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
}

/// Centiles par rang le plus proche : toujours une valeur réellement observée.
pub fn statistiques(valeurs: &[f64]) -> Option<Stats> {
    if valeurs.is_empty() {
        return None;
    }
    let mut v = valeurs.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let centile = |pour_cent: usize| v[(n * pour_cent).div_ceil(100).max(1) - 1];
    Some(Stats {
        n,
        moyenne: v.iter().sum::<f64>() / n as f64,
        mediane: centile(50),
        p95: centile(95),
        p99: centile(99),
        max: v[n - 1],
    })
}

/// Un échantillon est stable si l'entrée et la sortie n'ont pas bougé de plus de `seuil`
/// pendant les `fenetre` échantillons précédents : l'écart n'y vient plus du décalage temporel.
pub fn stables(paires: &[(Point, Point)], fenetre: usize, seuil: f64) -> Vec<bool> {
    (0..paires.len())
        .map(|i| {
            i >= fenetre
                && paires[i - fenetre..i]
                    .iter()
                    .all(|p| ecart(p.0, paires[i].0) <= seuil && ecart(p.1, paires[i].1) <= seuil)
        })
        .collect()
}

/// Écart au-delà duquel entrée et sortie sont dites différentes.
pub const SEUIL_ECART: f64 = 0.02;

/// Parmi les positions tenues hors du centre (norme > 0,1), rend (part qui diffère, nombre).
/// `None` si aucune n'a été tenue : au centre, toutes les courbes se ressemblent.
pub fn part_differente(paires: &[(Point, Point)], fenetre: usize) -> Option<(f64, usize)> {
    let retenues: Vec<f64> = paires
        .iter()
        .zip(stables(paires, fenetre, 0.01))
        .filter(|(p, stable)| *stable && norme(p.0).max(norme(p.1)) > 0.1)
        .map(|(p, _)| ecart(p.0, p.1))
        .collect();
    let n = retenues.len();
    let differentes = retenues.iter().filter(|e| **e > SEUIL_ECART).count();
    (n > 0).then_some((differentes as f64 / n as f64, n))
}

/// Un axe a bougé si son amplitude atteint 0,1.
pub fn bouge(serie: &[f64]) -> bool {
    let (min, max) = min_max(serie.iter().copied());
    max - min >= 0.1
}

/// Corrélation de Pearson ; `None` si l'une des séries est constante ou trop courte.
pub fn correlation(a: &[f64], b: &[f64]) -> Option<f64> {
    let n = a.len().min(b.len());
    if n < 3 {
        return None;
    }
    let (a, b) = (&a[..n], &b[..n]);
    let ma = a.iter().sum::<f64>() / n as f64;
    let mb = b.iter().sum::<f64>() / n as f64;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    (aa > 1e-12 && bb > 1e-12).then(|| ab / (aa * bb).sqrt())
}

/// Meilleure corrélation (en valeur absolue) pour des décalages de ± `max` échantillons.
/// Rend (corrélation, décalage) ; décalage positif : `b` suit `a`.
pub fn correlation_decalee(a: &[f64], b: &[f64], max: usize) -> Option<(f64, isize)> {
    let n = a.len().min(b.len());
    let max = max.min(n / 4) as isize;
    (-max..=max)
        .filter_map(|d| {
            let (da, db) = ((-d).max(0) as usize, d.max(0) as usize);
            correlation(&a[da..n - db], &b[db..n - da]).map(|r| (r, d))
        })
        .max_by(|x, y| x.0.abs().total_cmp(&y.0.abs()))
}

/// Extrait VID et PID d'un nom de périphérique (`...VID_1532&PID_0A74...`).
pub fn vid_pid(nom: &str) -> Option<(u16, u16)> {
    let nom = nom.to_ascii_uppercase();
    let champ = |cle: &str| {
        let debut = nom.find(cle)? + cle.len();
        u16::from_str_radix(nom.get(debut..debut + 4)?, 16).ok()
    };
    Some((champ("VID_")?, champ("PID_")?))
}

/// `IG_` dans le nom : interface HID d'une manette également exposée par XInput.
pub fn est_xinput(nom: &str) -> bool {
    nom.to_ascii_uppercase().contains("IG_")
}

const BOUTONS: [(u16, &str); 14] = [
    (0x1000, "A"),
    (0x2000, "B"),
    (0x4000, "X"),
    (0x8000, "Y"),
    (0x0100, "LB"),
    (0x0200, "RB"),
    (0x0040, "L3"),
    (0x0080, "R3"),
    (0x0020, "Back"),
    (0x0010, "Start"),
    (0x0001, "Haut"),
    (0x0002, "Bas"),
    (0x0004, "Gauche"),
    (0x0008, "Droite"),
];

pub fn noms_boutons(masque: u16) -> String {
    let noms: Vec<_> = BOUTONS.iter().filter(|b| masque & b.0 != 0).map(|b| b.1).collect();
    if noms.is_empty() { "-".into() } else { noms.join("+") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proche(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn normalisation_aux_bornes() {
        assert_eq!(normaliser(i16::MIN), -1.0);
        assert_eq!(normaliser(i16::MAX), 1.0);
        assert_eq!(normaliser(0), 0.0);
        proche(normaliser(-16384), -0.5);
    }

    #[test]
    fn angles_et_secteurs() {
        proche(angle((0.0, 1.0)), 90.0);
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let points =
            [(1.0, 0.0), (d, d), (0.0, 1.0), (-d, d), (-1.0, 0.0), (-d, -d), (0.0, -1.0), (d, -d)];
        for (i, p) in points.into_iter().enumerate() {
            assert_eq!(secteur(p), i);
        }
        assert_eq!(secteur((-1.0, -0.001)), 4);
        assert_eq!(secteur((1.0, -0.001)), 0);
    }

    #[test]
    fn maximum_par_secteur() {
        let m = norme_max_par_secteur([(0.5, 0.0), (0.9, 0.0), (0.0, 0.01)].into_iter());
        assert_eq!(m[0], Some(0.9));
        assert!(m[1..].iter().all(Option::is_none));
    }

    #[test]
    fn statistiques_connues() {
        let v: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        let s = statistiques(&v).unwrap();
        assert_eq!((s.n, s.mediane, s.p95, s.p99, s.max), (100, 50.0, 95.0, 99.0, 100.0));
        proche(s.moyenne, 50.5);
        assert_eq!(statistiques(&[]), None);
        assert_eq!(statistiques(&[7.0]).unwrap().p99, 7.0);
    }

    #[test]
    fn stabilite() {
        let p = |x: f64| ((x, 0.0), (x, 0.0));
        let s = stables(&[p(0.0), p(0.0), p(0.5), p(0.5), p(0.5)], 2, 0.01);
        assert_eq!(s, [false, false, false, false, true]);
        // La sortie qui bouge encore suffit à rendre l'échantillon instable.
        let s = stables(&[((1.0, 0.0), (0.0, 0.0)), ((1.0, 0.0), (1.0, 0.0))], 1, 0.01);
        assert_eq!(s, [false, false]);
    }

    #[test]
    fn verdict_de_comparaison() {
        let d = std::f64::consts::FRAC_1_SQRT_2;
        assert_eq!(part_differente(&[((0.0, 0.0), (0.0, 0.0)); 20], 5), None);
        assert_eq!(part_differente(&[((d, d), (d, d)); 20], 5), Some((0.0, 15)));
        assert_eq!(part_differente(&[((d, d), (1.0, 1.0)); 20], 5), Some((1.0, 15)));
        // Identité retardée de 2 échantillons : seules les transitions diffèrent, exclues ici.
        let x = |i: usize| if (i / 20).is_multiple_of(2) { (0.0, 0.0) } else { (0.8, 0.0) };
        let retard: Vec<_> = (2..100).map(|i| (x(i), x(i - 2))).collect();
        assert_eq!(part_differente(&retard, 5).unwrap().0, 0.0);
    }

    #[test]
    fn mouvement() {
        assert!(!bouge(&[]));
        assert!(!bouge(&[0.5, 0.55]));
        assert!(bouge(&[0.0, 0.2]));
    }

    #[test]
    fn correlations() {
        let a: Vec<f64> = (0..400).map(|i| (f64::from(i) * 0.05).sin()).collect();
        let inverse: Vec<f64> = a.iter().map(|v| 0.3 - 2.0 * v).collect();
        proche(correlation(&a, &inverse).unwrap(), -1.0);
        assert_eq!(correlation(&a, &[1.0; 400]), None);
        assert_eq!(correlation(&[1.0], &[1.0]), None);
        assert_eq!(correlation_decalee(&[], &[], 10), None);

        // b suit a de 5 échantillons.
        let b: Vec<f64> = (0..400).map(|i| (f64::from(i - 5) * 0.05).sin()).collect();
        let (r, d) = correlation_decalee(&a, &b, 10).unwrap();
        proche(r, 1.0);
        assert_eq!(d, 5);
        assert_eq!(correlation_decalee(&b, &a, 10).unwrap().1, -5);

        let autre: Vec<f64> = (0..400).map(|i| (f64::from(i) * 0.21).sin()).collect();
        assert!(correlation_decalee(&a, &autre, 10).unwrap().0.abs() < 0.5);
    }

    #[test]
    fn identifiants() {
        let nom = r"\\?\HID#VID_1532&PID_0A74&IG_00#instance#{guid}";
        assert_eq!(vid_pid(nom), Some((0x1532, 0x0A74)));
        assert!(est_xinput(nom));
        assert_eq!(vid_pid(r"\\?\hid#vid_045e&pid_028e#x"), Some((0x045E, 0x028E)));
        assert!(!est_xinput(r"\\?\hid#vid_045e&pid_028e#x"));
        assert_eq!(vid_pid("VID_12"), None);
        assert_eq!(vid_pid("VID_1234 seul"), None);
        assert_eq!(vid_pid("VID_éé&PID_0001"), None);
    }

    #[test]
    fn boutons() {
        assert_eq!(noms_boutons(0), "-");
        assert_eq!(noms_boutons(0x1001), "A+Haut");
    }
}
