//! Sortie par ViGEmBus. Le pilote n'est jamais installé ni démarré par VECTOR.
//! Si le processus s'arrête, Windows ferme la connexion et le pilote retire la manette.
use crate::io::{Output, OutputError};
use vector_core::state::{axis_to_i16, trigger_to_u8, PadState};
use vigem_client::{Client, Error, TargetId, XButtons, XGamepad, Xbox360Wired};

#[derive(Default)]
pub struct Vigem {
    target: Option<Xbox360Wired<Client>>,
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
        t.update(&XGamepad::default())?;
        Ok(t)
    }
}

fn map(e: Error) -> OutputError {
    match e {
        Error::BusNotFound => OutputError::DriverMissing,
        Error::BusVersionMismatch => OutputError::VersionMismatch,
        Error::BusAccessFailed(_) => OutputError::AccessDenied,
        _ => OutputError::Failed,
    }
}

impl Output for Vigem {
    fn connect(&mut self) -> Result<(), OutputError> {
        self.last_error = None;
        let t = Self::plug().map_err(|e| self.keep(e))?;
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

    fn disconnect(&mut self) {
        if let Some(mut t) = self.target.take() {
            // Neutre d'abord : aucun bouton ne reste enfoncé côté jeu.
            let _ = t.update(&XGamepad::default());
            let _ = t.unplug();
        }
    }
}

impl Drop for Vigem {
    fn drop(&mut self) {
        self.disconnect();
    }
}
