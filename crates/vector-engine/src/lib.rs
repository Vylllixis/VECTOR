//! Tout ce qui touche au système : lecture, sortie, boucle de traitement, fichiers.
//! Les mathématiques restent dans `vector-core` et ignorent ces interfaces.
#![deny(clippy::undocumented_unsafe_blocks)]
pub mod arret;
pub mod engine;
pub mod io;
pub mod maj;
pub mod masquage;
pub mod reprise;
pub mod sauvegarde;
pub mod store;
pub mod suivi;
pub mod vigem;
pub mod win;
pub mod xinput;

pub use engine::{Engine, Mode};
