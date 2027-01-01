//! Vue compacte : une petite fenêtre, gardée devant les autres, avec le seul graphique du stick.
use std::sync::Mutex;
use tauri::{LogicalSize, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Taille minimale de la fenêtre complète.
pub const MIN: (f64, f64) = (760.0, 440.0);
const MINI: (f64, f64) = (300.0, 360.0);
const MARGIN: i32 = 16;

/// Fenêtre complète à retrouver : taille, position, agrandie ou non.
type Full = (PhysicalSize<u32>, PhysicalPosition<i32>, bool);
static FULL: Mutex<Option<Full>> = Mutex::new(None);

pub fn set(w: &WebviewWindow, on: bool) -> Result<(), String> {
    let done = if on { shrink(w) } else { grow(w) };
    done.map_err(|e| {
        // Jamais une petite fenêtre avec toute l'interface, ou l'inverse.
        let _ = grow(w);
        format!("Windows a refusé de changer la fenêtre. Détail : {e}")
    })
}

fn full() -> std::sync::MutexGuard<'static, Option<Full>> {
    FULL.lock().unwrap_or_else(|e| e.into_inner())
}

fn shrink(w: &WebviewWindow) -> tauri::Result<()> {
    if full().is_some() {
        return Ok(());
    }
    let max = w.is_maximized()?;
    if max {
        w.unmaximize()?;
    }
    *full() = Some((w.inner_size()?, w.outer_position()?, max));
    w.set_min_size(Some(LogicalSize::new(220.0, 260.0)))?;
    w.set_size(LogicalSize::new(MINI.0, MINI.1))?;
    w.set_always_on_top(true)?;
    if let Some(m) = w.current_monitor()? {
        // En haut à droite de l'écran de VECTOR, hors de la barre des tâches.
        let area = m.work_area();
        let width = (MINI.0 * m.scale_factor()) as i32;
        let x = area.position.x + area.size.width as i32 - width - 2 * MARGIN;
        w.set_position(PhysicalPosition::new(x, area.position.y + MARGIN))?;
    }
    Ok(())
}

fn grow(w: &WebviewWindow) -> tauri::Result<()> {
    w.set_always_on_top(false)?;
    let Some((size, at, max)) = full().take() else {
        return Ok(());
    };
    w.set_position(at)?;
    w.set_size(size)?;
    w.set_min_size(Some(LogicalSize::new(MIN.0, MIN.1)))?;
    if max {
        w.maximize()?;
    }
    Ok(())
}
