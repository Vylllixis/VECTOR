//! Analyse des arguments.

pub const AIDE: &str = "\
vector-verify : vérification indépendante des manettes vues par Windows (lecture seule)

  liste                                  emplacements XInput, périphériques de jeu HID, diagnostic
  lire      --slot N                     affichage direct sur une ligne (30 Hz par défaut)
  comparer  --entree A --sortie B        écart entre deux emplacements (250 Hz)
            [--csv fichier]              exporte les échantillons ; refuse d'écraser un fichier
  attendu   --slot N --lx v --ly v       vérifie que le stick gauche tient une position (100 Hz)
            ou  --rx v --ry v            même contrôle sur le stick droit
            [--tol v]                    tolérance par axe, 0.02 par défaut
  double                                 cherche deux emplacements qui bougent ensemble (100 Hz)
  cadence   --slot N                     lectures API, paquets XInput, messages WM_INPUT (1000 Hz)

Options communes :
  --duree s    durée en secondes, 0.1 à 600 (10 par défaut, 1 pour attendu)
  --hz n       lectures par seconde, 1 à 1000
  --aide       cette aide

Emplacements : 0 à 3. Décimales : point ou virgule. Ctrl+C arrête et affiche le bilan partiel.
Codes de sortie : 0 conforme ou terminé, 1 échec ou manette absente, 2 double entrée probable,
3 non concluant, 64 arguments invalides, 130 interrompu.";

#[derive(Debug, PartialEq)]
pub enum Action {
    Aide,
    Liste,
    Lire { slot: u32 },
    Comparer { entree: u32, sortie: u32, csv: Option<String> },
    Attendu { slot: u32, droit: bool, x: f64, y: f64, tol: f64 },
    Double,
    Cadence { slot: u32 },
}

#[derive(Debug, PartialEq)]
pub struct Demande {
    pub action: Action,
    pub duree: f64,
    pub hz: f64,
}

/// Options `--nom valeur`, retirées au fur et à mesure pour repérer les intruses.
struct Options(Vec<(String, String)>);

impl Options {
    fn texte(&mut self, nom: &str) -> Option<String> {
        let i = self.0.iter().position(|o| o.0 == nom)?;
        Some(self.0.remove(i).1)
    }

    fn nombre(&mut self, nom: &str, min: f64, max: f64) -> Result<Option<f64>, String> {
        let Some(t) = self.texte(nom) else { return Ok(None) };
        match t.replace(',', ".").parse::<f64>() {
            Ok(v) if (min..=max).contains(&v) => Ok(Some(v)),
            _ => Err(format!("{nom} : « {t} » n'est pas un nombre entre {min} et {max}")),
        }
    }

    fn slot(&mut self, nom: &str) -> Result<u32, String> {
        let t = self.texte(nom).ok_or(format!("option obligatoire absente : {nom}"))?;
        match t.parse() {
            Ok(v) if v < 4 => Ok(v),
            _ => Err(format!("{nom} : « {t} » n'est pas un emplacement de 0 à 3")),
        }
    }
}

pub fn analyser(args: &[String]) -> Result<Demande, String> {
    let demande = |action, duree, hz| Demande { action, duree, hz };
    if args.iter().any(|a| a == "--aide") {
        return Ok(demande(Action::Aide, 0.0, 0.0));
    }
    let (commande, reste) = args.split_first().ok_or("aucune commande indiquée")?;

    let mut o = Options(Vec::new());
    let mut it = reste.iter();
    while let Some(nom) = it.next() {
        if !nom.starts_with("--") {
            return Err(format!("argument inattendu : « {nom} »"));
        }
        let valeur = it.next().ok_or(format!("valeur absente après {nom}"))?;
        if o.0.iter().any(|x| x.0 == *nom) {
            return Err(format!("option répétée : {nom}"));
        }
        o.0.push((nom.clone(), valeur.clone()));
    }

    let axe = |o: &mut Options, nom: &str| {
        o.nombre(nom, -1.0, 1.0)?.ok_or(format!("option obligatoire absente : {nom}"))
    };
    let (action, duree, hz) = match commande.as_str() {
        "liste" => (Action::Liste, 0.0, 0.0),
        "lire" => (Action::Lire { slot: o.slot("--slot")? }, 10.0, 30.0),
        "comparer" => {
            let (entree, sortie) = (o.slot("--entree")?, o.slot("--sortie")?);
            (Action::Comparer { entree, sortie, csv: o.texte("--csv") }, 10.0, 250.0)
        }
        "attendu" => {
            let slot = o.slot("--slot")?;
            let droit = o.0.iter().any(|x| x.0 == "--rx" || x.0 == "--ry");
            let (nx, ny) = if droit { ("--rx", "--ry") } else { ("--lx", "--ly") };
            let (x, y) = (axe(&mut o, nx)?, axe(&mut o, ny)?);
            let tol = o.nombre("--tol", 0.0, 1.0)?.unwrap_or(0.02);
            (Action::Attendu { slot, droit, x, y, tol }, 1.0, 100.0)
        }
        "double" => (Action::Double, 10.0, 100.0),
        "cadence" => (Action::Cadence { slot: o.slot("--slot")? }, 10.0, 1000.0),
        autre => return Err(format!("commande inconnue : « {autre} »")),
    };
    // `liste` est instantanée : --duree et --hz y sont des options inconnues.
    let (duree, hz) = if action == Action::Liste {
        (duree, hz)
    } else {
        (
            o.nombre("--duree", 0.1, 600.0)?.unwrap_or(duree),
            o.nombre("--hz", 1.0, 1000.0)?.unwrap_or(hz),
        )
    };
    match o.0.first() {
        Some(o) => Err(format!("option inconnue pour {commande} : {}", o.0)),
        None => Ok(demande(action, duree, hz)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(ligne: &str) -> Result<Demande, String> {
        analyser(&ligne.split_whitespace().map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn commandes_valides() {
        assert_eq!(a("liste").unwrap().action, Action::Liste);
        let d = a("lire --slot 3 --duree 2,5 --hz 60").unwrap();
        assert_eq!(d, Demande { action: Action::Lire { slot: 3 }, duree: 2.5, hz: 60.0 });
        let d = a("attendu --slot 0 --lx -0.5 --ly 0,854").unwrap();
        let voulu = Action::Attendu { slot: 0, droit: false, x: -0.5, y: 0.854, tol: 0.02 };
        assert_eq!(d.action, voulu);
        assert_eq!(d.duree, 1.0);
        let d = a("attendu --slot 1 --rx 1 --ry 0").unwrap();
        assert_eq!(d.action, Action::Attendu { slot: 1, droit: true, x: 1.0, y: 0.0, tol: 0.02 });
        assert!(a("attendu --slot 1 --rx 1 --ly 0").is_err());
        let d = a("comparer --sortie 1 --entree 0 --csv x.csv").unwrap();
        let csv = Some("x.csv".into());
        assert_eq!(d.action, Action::Comparer { entree: 0, sortie: 1, csv });
        assert_eq!(a("double").unwrap().action, Action::Double);
        assert_eq!(a("cadence --slot 1").unwrap().action, Action::Cadence { slot: 1 });
        assert_eq!(a("lire --aide").unwrap().action, Action::Aide);
    }

    #[test]
    fn commandes_invalides() {
        for ligne in [
            "",
            "inconnue",
            "lire",
            "lire --slot 4",
            "lire --slot -1",
            "lire --slot",
            "lire 0",
            "lire --slot 0 --slot 1",
            "lire --slot 0 --duree 0",
            "lire --slot 0 --duree 601",
            "lire --slot 0 --duree NaN",
            "lire --slot 0 --hz 5000",
            "lire --slot 0 --csv x",
            "liste --duree 3",
            "attendu --slot 0 --lx 1",
            "attendu --slot 0 --lx 1.5 --ly 0",
            "comparer --entree 0",
        ] {
            assert!(a(ligne).is_err(), "accepté à tort : {ligne}");
        }
    }
}
