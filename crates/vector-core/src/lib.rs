//! Cœur de VECTOR : aucune dépendance système, tout est déterministe et testable.
//! Les algorithmes et constantes sont décrits dans docs/MATHEMATIQUES.md.
#![forbid(unsafe_code)]

pub mod calib;
pub mod curve;
pub mod measure;
pub mod pipeline;
pub mod presses;
pub mod profile;
pub mod shape;
pub mod sim;
pub mod state;
pub mod stats;

pub use curve::{Curve, CurveKind, Point};
pub use pipeline::{PadPipeline, StickPipeline, StickTrace, TriggerPipeline};
pub use profile::{Profile, StickConfig, TriggerConfig, SCHEMA};
pub use shape::{Shape, ShapeKind};
pub use state::{PadState, Vec2};
