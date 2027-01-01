//! Lecture XInput : API Windows documentée, sans pilote additionnel, active en arrière-plan.
use crate::io::{Input, Reading, SlotInfo};
use vector_core::state::{axis_from_i16, trigger_from_u8, PadState, Vec2};
use windows_sys::Win32::UI::Input::XboxController::*;

#[derive(Default)]
pub struct XInput;

impl Input for XInput {
    fn read(&mut self, slot: u32) -> Option<Reading> {
        // SAFETY: structure C faite d'entiers seulement ; zéro est une valeur valable.
        let mut s: XINPUT_STATE = unsafe { std::mem::zeroed() };
        // SAFETY: structure valide et initialisée, appartenant à cette pile.
        if unsafe { XInputGetState(slot, &mut s) } != 0 {
            return None;
        }
        let g = s.Gamepad;
        let v = |x, y| Vec2::new(axis_from_i16(x), axis_from_i16(y));
        let state = PadState {
            left: v(g.sThumbLX, g.sThumbLY),
            right: v(g.sThumbRX, g.sThumbRY),
            lt: trigger_from_u8(g.bLeftTrigger),
            rt: trigger_from_u8(g.bRightTrigger),
            buttons: g.wButtons,
        };
        Some(Reading {
            state,
            packet: s.dwPacketNumber,
        })
    }

    fn info(&mut self, slot: u32) -> Option<SlotInfo> {
        // SAFETY: structure C faite d'entiers seulement ; zéro est une valeur valable.
        let mut c: XINPUT_CAPABILITIES = unsafe { std::mem::zeroed() };
        // SAFETY: idem.
        if unsafe { XInputGetCapabilities(slot, 0, &mut c) } != 0 {
            return None;
        }
        let vibration = c.Vibration.wLeftMotorSpeed != 0 || c.Vibration.wRightMotorSpeed != 0;
        Some(SlotInfo {
            slot,
            wireless: c.Flags & XINPUT_CAPS_WIRELESS != 0,
            vibration,
        })
    }

    fn battery(&mut self, slot: u32) -> Option<u8> {
        // SAFETY: structure C faite d'entiers seulement ; zéro est une valeur valable.
        let mut b: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: structure valide et initialisée, appartenant à cette pile.
        if unsafe { XInputGetBatteryInformation(slot, BATTERY_DEVTYPE_GAMEPAD, &mut b) } != 0 {
            return None;
        }
        // Windows ne garantit le niveau que pour une manette sans fil au type de batterie connu.
        [BATTERY_TYPE_ALKALINE, BATTERY_TYPE_NIMH]
            .contains(&b.BatteryType)
            .then_some(b.BatteryLevel)
            .filter(|l| *l <= BATTERY_LEVEL_FULL)
    }

    fn vibrate(&mut self, slot: u32, low: f64, high: f64) -> bool {
        let q = |v: f64| (v.clamp(0.0, 1.0) * 65535.0) as u16;
        let v = XINPUT_VIBRATION {
            wLeftMotorSpeed: q(low),
            wRightMotorSpeed: q(high),
        };
        // SAFETY: le pointeur n'est utilisé que pendant l'appel.
        unsafe { XInputSetState(slot, &v) == 0 }
    }
}
