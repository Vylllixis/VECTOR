//! État normalisé d'une manette et quantification XInput.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn norm(self) -> f64 {
        self.x.hypot(self.y)
    }
    /// Remplace toute composante non finie par 0 et borne chaque axe à [-1, 1].
    pub fn sanitized(self) -> Self {
        let f = |v: f64| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        Self::new(f(self.x), f(self.y))
    }
}

/// Bits des boutons, identiques à XINPUT_GAMEPAD_*.
pub mod button {
    pub const UP: u16 = 0x0001;
    pub const DOWN: u16 = 0x0002;
    pub const LEFT: u16 = 0x0004;
    pub const RIGHT: u16 = 0x0008;
    pub const START: u16 = 0x0010;
    pub const BACK: u16 = 0x0020;
    pub const LS: u16 = 0x0040;
    pub const RS: u16 = 0x0080;
    pub const LB: u16 = 0x0100;
    pub const RB: u16 = 0x0200;
    pub const A: u16 = 0x1000;
    pub const B: u16 = 0x2000;
    pub const X: u16 = 0x4000;
    pub const Y: u16 = 0x8000;
    /// Ordre canonique utilisé par le remappage et l'interface.
    pub const ALL: [u16; 14] = [
        A, B, X, Y, LB, RB, BACK, START, LS, RS, UP, DOWN, LEFT, RIGHT,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PadState {
    pub left: Vec2,
    pub right: Vec2,
    pub lt: f64,
    pub rt: f64,
    pub buttons: u16,
}

/// Axe signé 16 bits vers [-1, 1]. Les deux demi-axes ont leur propre diviseur
/// (32768 côté négatif, 32767 côté positif) : les deux extrêmes valent exactement ±1.
pub fn axis_from_i16(v: i16) -> f64 {
    if v < 0 {
        f64::from(v) / 32768.0
    } else {
        f64::from(v) / 32767.0
    }
}

/// Inverse exact de [`axis_from_i16`] : l'aller-retour restitue les 65 536 valeurs.
pub fn axis_to_i16(v: f64) -> i16 {
    if !v.is_finite() {
        return 0;
    }
    let v = v.clamp(-1.0, 1.0);
    if v < 0.0 {
        (v * 32768.0).round() as i16
    } else {
        (v * 32767.0).round() as i16
    }
}

pub fn trigger_from_u8(v: u8) -> f64 {
    f64::from(v) / 255.0
}

pub fn trigger_to_u8(v: f64) -> u8 {
    if v.is_finite() {
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    } else {
        0
    }
}
