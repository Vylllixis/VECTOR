//! Sortie par ViGEmBus. Le pilote n'est jamais installé ni démarré par VECTOR.
//! Si le processus s'arrête, Windows ferme la connexion et le pilote retire la manette.
use crate::io::{Output, OutputError};
use vector_core::state::{axis_to_i16, trigger_to_u8, PadState};
use vigem_client::{Client, Error, TargetId, XButtons, XGamepad, Xbox360Wired};

#[derive(Default)]
pub struct Vigem {
    target: Option<Xbox360Wired<Client>>,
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
    fn connect(&mut self) -> Result<Option<u32>, OutputError> {
        let mut t = Xbox360Wired::new(Client::connect().map_err(map)?, TargetId::XBOX360_WIRED);
        t.plugin().map_err(map)?;
        t.wait_ready().map_err(map)?;
        t.update(&XGamepad::default()).map_err(map)?;
        let slot = t.get_user_index().ok();
        self.target = Some(t);
        Ok(slot)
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
        self.target
            .as_mut()
            .ok_or(OutputError::Failed)?
            .update(&g)
            .map_err(map)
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
