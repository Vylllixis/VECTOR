//! Appuis de chaque bouton, et réappuis trop rapprochés : le signe d'un contact usé qui rebondit.
use crate::state::button;
use serde::Serialize;

/// Relâchement plus court que cette durée avant un nouvel appui : signalé. Une convention, pas une norme.
pub const QUICK_S: f64 = 0.030;
const N: usize = button::ALL.len();

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Press {
    pub count: u32,
    /// Appuis venus moins de `QUICK_S` après le relâchement précédent.
    pub quick: u32,
    /// Plus court relâchement entre deux appuis, en millisecondes : majoré d'une période de lecture au plus.
    pub shortest_ms: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Presses {
    /// Dernier état lu ; absent après une coupure, où rien ne peut se déduire.
    last: Option<u16>,
    /// Heure de la dernière lecture.
    seen: f64,
    /// Dernière lecture où le bouton était encore enfoncé : le relâchement est venu après. Dater de la lecture
    /// qui le découvre raccourcirait l'écart quand la boucle prend du retard, et inventerait un rebond.
    up: [Option<f64>; N],
    keys: [Press; N],
}

impl Presses {
    /// Dans l'ordre de `button::ALL`.
    pub fn keys(&self) -> [Press; N] {
        self.keys
    }
    /// Lecture interrompue : un bouton revenu enfoncé n'a pas été vu s'enfoncer.
    pub fn pause(&mut self) {
        self.last = None;
        self.up = [None; N];
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// `t` en secondes, croissant.
    pub fn push(&mut self, t: f64, buttons: u16) {
        let held = std::mem::replace(&mut self.seen, t);
        let Some(old) = self.last.replace(buttons) else {
            return;
        };
        if old == buttons {
            return;
        }
        for (i, bit) in button::ALL.into_iter().enumerate() {
            match (old & bit != 0, buttons & bit != 0) {
                (true, false) => self.up[i] = Some(held),
                (false, true) => {
                    let k = &mut self.keys[i];
                    k.count = k.count.saturating_add(1);
                    if let Some(gap) = self.up[i].map(|u| t - u) {
                        if gap < QUICK_S {
                            k.quick = k.quick.saturating_add(1);
                        }
                        let ms = gap * 1e3;
                        k.shortest_ms = Some(k.shortest_ms.map_or(ms, |s| s.min(ms)));
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use button::{A, B};

    fn run(steps: &[(f64, u16)]) -> Presses {
        let mut p = Presses::default();
        for &(t, b) in steps {
            p.push(t, b);
        }
        p
    }

    #[test]
    fn rebond_compte_et_mesure() {
        let p = run(&[
            (0.0, 0),
            (1.0, A),
            (1.1, A),
            (1.101, 0),
            (1.106, A),
            (1.5, 0),
            (2.0, A),
        ]);
        let a = p.keys()[0];
        assert_eq!((a.count, a.quick), (3, 1));
        assert!((a.shortest_ms.unwrap() - 6.0).abs() < 1e-6);
        assert_eq!(p.keys()[1], Press::default());
    }

    #[test]
    fn appuis_normaux_et_boutons_independants() {
        // B s'enfonce juste après le relâchement de A : deux boutons, aucun rebond.
        let p = run(&[
            (0.0, 0),
            (1.0, A),
            (1.1, 0),
            (1.105, B),
            (1.3, B),
            (1.301, 0),
            (1.34, B),
        ]);
        let k = p.keys();
        assert_eq!((k[0].count, k[0].quick, k[0].shortest_ms), (1, 0, None));
        assert_eq!((k[1].count, k[1].quick), (2, 0));
        assert!((k[1].shortest_ms.unwrap() - 40.0).abs() < 1e-6);
    }

    #[test]
    fn boucle_en_retard_sans_faux_rebond() {
        // Rien n'est lu pendant 80 ms : relâché à un moment inconnu, réappuyé 20 ms après la lecture suivante.
        let p = run(&[(0.9, 0), (0.95, A), (1.0, A), (1.08, 0), (1.1, A)]);
        assert_eq!((p.keys()[0].count, p.keys()[0].quick), (2, 0));
    }

    #[test]
    fn enfonce_au_branchement_ou_apres_une_coupure() {
        let mut p = run(&[(0.0, A), (1.0, A)]);
        assert_eq!(p.keys()[0].count, 0);
        p.push(1.1, 0);
        p.pause();
        // Revenue enfoncée 5 ms plus tard : ni appui, ni rebond.
        p.push(1.105, A);
        assert_eq!(p.keys()[0], Press::default());
        p.push(1.2, 0);
        p.push(1.4, A);
        assert_eq!(p.keys()[0].count, 1);
        p.clear();
        assert_eq!(p.keys()[0], Press::default());
    }
}
