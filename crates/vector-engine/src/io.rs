//! Contrats d'entrée et de sortie. Remplacer une API revient à écrire une nouvelle implémentation.
use serde::Serialize;
use vector_core::PadState;

pub const SLOTS: u32 = 4;

/// Un état lu, avec le compteur de rapports de l'API.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    pub state: PadState,
    pub packet: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotInfo {
    pub slot: u32,
    pub wireless: bool,
    pub vibration: bool,
}

pub trait Input: Send {
    /// None si l'emplacement est vide.
    fn read(&mut self, slot: u32) -> Option<Reading>;
    fn info(&mut self, slot: u32) -> Option<SlotInfo>;
    fn vibrate(&mut self, slot: u32, low: f64, high: f64) -> bool;
    /// Charge d'une manette sans fil, de 0 (vide) à 3 (pleine). None : filaire, ou non communiquée.
    fn battery(&mut self, _slot: u32) -> Option<u8> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputError {
    DriverMissing,
    AccessDenied,
    VersionMismatch,
    Failed,
    /// État non pris à cet instant : la manette virtuelle garde le précédent, l'envoi est à refaire.
    Busy,
    HideBusy,
    HideNone,
    HideMany,
    HideInverse,
    HideFailed,
    StillVisible,
}

impl OutputError {
    pub fn message(self) -> &'static str {
        match self {
            Self::DriverMissing => {
                "Le pilote ViGEmBus n’est pas installé. La sortie vers les jeux reste indisponible."
            }
            Self::AccessDenied => {
                "Accès au pilote ViGEmBus refusé par Windows. Redémarrez le PC, puis réessayez."
            }
            Self::VersionMismatch => {
                "La version installée de ViGEmBus n’est pas compatible : installez la 1.22.0."
            }
            Self::HideBusy => "Impossible de cacher la vraie manette : HidHide est occupé. Fermez « HidHide Configuration Client », puis réessayez.",
            Self::HideNone => "Impossible de cacher la vraie manette : Windows ne la montre pas comme une manette XInput. Rebranchez-la, ou décochez « Cacher la vraie manette aux jeux ».",
            Self::HideMany => "Plusieurs manettes sont branchées : VECTOR ne sait pas laquelle cacher. Gardez seulement la vôtre, ou décochez « Cacher la vraie manette aux jeux ».",
            Self::HideInverse => "HidHide est réglé en mode inversé : VECTOR n’y touche pas. Désactivez ce mode dans HidHide, ou décochez « Cacher la vraie manette aux jeux ».",
            Self::HideFailed => "HidHide a refusé de cacher la vraie manette. Redémarrez Windows, ou décochez « Cacher la vraie manette aux jeux ».",
            Self::StillVisible => "La vraie manette reste visible pour les jeux malgré HidHide. Débranchez-la, rebranchez-la, puis réessayez. Si rien ne change, redémarrez Windows.",
            Self::Failed | Self::Busy => "La manette virtuelle n’a pas pu être créée ou mise à jour. Si cela se répète, redémarrez Windows, puis exportez un diagnostic.",
        }
    }
}

/// Manette virtuelle. `connect` crée la manette, l'abandon de l'objet doit la retirer.
pub trait Output: Send {
    /// Avant `connect`, hors de sa durée mesurée.
    fn prepare(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn connect(&mut self) -> Result<(), OutputError>;
    /// Emplacement XInput annoncé par le pilote. Il peut rester inconnu un moment après `connect`.
    fn slot(&mut self) -> Result<u32, String>;
    /// Dernière erreur d'origine, telle que le pilote ou Windows l'a donnée.
    fn detail(&self) -> Option<String> {
        None
    }
    fn send(&mut self, s: &PadState) -> Result<(), OutputError>;
    /// Prochaine vibration demandée par le jeu, moteurs grave et aigu de 0 à 1. N'attend jamais.
    fn rumble(&mut self) -> Option<(f64, f64)>;
    fn disconnect(&mut self);
}
