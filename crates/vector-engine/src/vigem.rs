//! Sortie par ViGEmBus. Le pilote n'est jamais installé ni démarré par VECTOR.
//! Si le processus s'arrête, Windows ferme la connexion et le pilote retire la manette.
use crate::io::{Output, OutputError};
use std::pin::Pin;
use vector_core::state::{axis_to_i16, trigger_to_u8, PadState};
use vigem_client::{
    Client, Error, TargetId, XButtons, XGamepad, XRequestNotification, Xbox360Wired,
};

#[derive(Default)]
pub struct Vigem {
    target: Option<Xbox360Wired<Client>>,
    /// Demande en attente chez le pilote. Absente, le jeu fonctionne sans vibrations.
    rumble: Option<Pin<Box<XRequestNotification>>>,
    /// Erreurs de suite sur les vibrations.
    rumble_errors: u8,
    last_error: Option<Error>,
}

impl Vigem {
    /// Traduit une erreur pour l'utilisateur et garde l'originale pour le diagnostic.
    fn keep(&mut self, e: Error) -> OutputError {
        self.last_error = Some(e);
        map(e)
    }

    fn plug() -> Result<Xbox360Wired<Client>, Error> {
        let mut t = Xbox360Wired::new(Client::connect()?, TargetId::XBOX360_WIRED);
        t.plugin()?;
        t.wait_ready()?;
        match t.update(&XGamepad::default()) {
            Ok(()) | Err(NOT_ASKED) => Ok(t), // elle naît au neutre
            Err(e) => Err(e),
        }
    }
}

/// `ERROR_NO_MORE_ITEMS` : Windows n'avait pas encore redemandé d'état à la manette virtuelle, qui va bien.
const NOT_ASKED: Error = Error::WinError(259);

fn map(e: Error) -> OutputError {
    match e {
        NOT_ASKED => OutputError::Busy,
        Error::BusNotFound => OutputError::DriverMissing,
        Error::BusVersionMismatch => OutputError::VersionMismatch,
        Error::BusAccessFailed(_) => OutputError::AccessDenied,
        _ => OutputError::Failed,
    }
}

/// Manette retirée, accès refusé ou erreurs répétées : les vibrations sont abandonnées, pas la sortie.
fn gives_up(e: &Error, in_a_row: u8) -> bool {
    const ACCESS_DENIED: u32 = 5;
    matches!(e, Error::OperationAborted | Error::WinError(ACCESS_DENIED)) || in_a_row >= 20
}

impl Output for Vigem {
    fn connect(&mut self) -> Result<(), OutputError> {
        self.last_error = None;
        let mut t = Self::plug().map_err(|e| self.keep(e))?;
        self.rumble_errors = 0;
        self.rumble = t.request_notification().ok().map(Box::pin);
        if let Some(r) = &mut self.rumble {
            r.as_mut().request();
        }
        self.target = Some(t);
        Ok(())
    }

    fn slot(&mut self) -> Result<u32, String> {
        let t = self.target.as_mut().ok_or("manette virtuelle absente")?;
        t.get_user_index().map_err(|e| e.to_string())
    }

    fn detail(&self) -> Option<String> {
        self.last_error.map(|e| e.to_string())
    }

    fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
        let g = XGamepad {
            buttons: XButtons { raw: s.buttons },
            left_trigger: trigger_to_u8(s.lt),
            right_trigger: trigger_to_u8(s.rt),
            thumb_lx: axis_to_i16(s.left.x),
            thumb_ly: axis_to_i16(s.left.y),
            thumb_rx: axis_to_i16(s.right.x),
            thumb_ry: axis_to_i16(s.right.y),
        };
        let t = self.target.as_mut().ok_or(OutputError::Failed)?;
        t.update(&g).map_err(|e| self.keep(e))
    }

    fn rumble(&mut self) -> Option<(f64, f64)> {
        match self.rumble.as_mut()?.as_mut().poll(false) {
            Ok(None) => None,
            Ok(Some(n)) => {
                self.rumble_errors = 0;
                // Redemandée aussitôt : le pilote ne répond qu'une fois par demande.
                self.rumble.as_mut()?.as_mut().request();
                let q = |v: u8| f64::from(v) / 255.0;
                Some((q(n.large_motor), q(n.small_motor)))
            }
            Err(e) => {
                self.rumble_errors += 1;
                if gives_up(&e, self.rumble_errors) {
                    self.rumble = None;
                } else {
                    self.rumble.as_mut()?.as_mut().request();
                }
                // L'ordre perdu était peut-être un arrêt : ne jamais laisser la manette vibrer.
                Some((0.0, 0.0))
            }
        }
    }

    fn disconnect(&mut self) {
        // Libérée après le retrait de la manette, qui annule la demande. Elle tient aussi une connexion au
        // pilote : oubliée ici, elle garderait la manette virtuelle en vie.
        let _rumble = self.rumble.take();
        if let Some(mut t) = self.target.take() {
            // Neutre d'abord : aucun bouton ne reste enfoncé côté jeu.
            for _ in 0..5 {
                if t.update(&XGamepad::default()) != Err(NOT_ASKED) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            let _ = t.unplug();
        }
    }
}

impl Drop for Vigem {
    fn drop(&mut self) {
        self.disconnect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etat_non_pris_distingue_d_une_panne() {
        assert_eq!(map(Error::WinError(259)), OutputError::Busy);
        assert_eq!(map(Error::WinError(31)), OutputError::Failed);
        assert_eq!(map(Error::TargetNotReady), OutputError::Failed);
    }

    #[test]
    fn vibrations_reprises_apres_une_erreur_isolee() {
        assert!(!gives_up(&Error::WinError(122), 1));
        assert!(gives_up(&Error::WinError(122), 20));
        assert!(gives_up(&Error::WinError(5), 1));
        assert!(gives_up(&Error::OperationAborted, 1));
    }
}
