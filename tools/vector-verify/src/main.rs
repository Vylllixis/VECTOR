//! Outil de vérification indépendant : lit ce que Windows expose, sans rien partager avec VECTOR.
//! Les accents passent dans toute console : la bibliothèque standard y écrit en UTF-16, et en
//! UTF-8 quand la sortie est redirigée.
#![deny(clippy::undocumented_unsafe_blocks)]

mod args;
mod calcul;
mod commandes;
mod systeme;

use args::Action;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> =
        std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let demande = match args::analyser(&args) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Erreur : {e}\nVoir « vector-verify --aide ».");
            return ExitCode::from(64);
        }
    };
    let (duree, hz) = (demande.duree, demande.hz);
    let resultat = systeme::installer_arret().and_then(|()| match demande.action {
        Action::Aide => {
            println!("{}", args::AIDE);
            Ok(commandes::OK)
        }
        Action::Liste => commandes::liste(),
        Action::Lire { slot } => commandes::lire(slot, duree, hz),
        Action::Comparer { entree, sortie, csv } => {
            commandes::comparer(entree, sortie, csv.as_deref(), duree, hz)
        }
        Action::Attendu { slot, droit, x, y, tol } => {
            commandes::attendu(slot, droit, (x, y), tol, duree, hz)
        }
        Action::Double => commandes::double(duree, hz),
        Action::Cadence { slot } => commandes::cadence(slot, duree, hz),
    });
    ExitCode::from(resultat.unwrap_or_else(|e| {
        eprintln!("Erreur : {e}");
        commandes::ECHEC
    }))
}
