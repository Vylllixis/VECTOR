//! Vue compacte : une petite fenêtre, gardée devant les autres, avec le seul graphique du stick.
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{LogicalSize, PhysicalPosition, PhysicalSize, WebviewWindow};

/// Taille minimale de la fenêtre complète.
pub const MIN: (f64, f64) = (760.0, 440.0);
const MINI: (f64, f64) = (300.0, 360.0);
const MARGIN: i32 = 16;

/// Fenêtre à retrouver, en pixels de l'écran où elle était.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Full {
    size: (f64, f64),
    at: (f64, f64),
    scale: f64,
    max: bool,
}
/// Partie utile d'un écran, hors barre des tâches.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Area {
    at: (f64, f64),
    size: (f64, f64),
    scale: f64,
}
impl From<&tauri::Monitor> for Area {
    fn from(m: &tauri::Monitor) -> Self {
        let a = m.work_area();
        Self {
            at: (a.position.x.into(), a.position.y.into()),
            size: (a.size.width.into(), a.size.height.into()),
            scale: m.scale_factor(),
        }
    }
}

/// Écran où la barre de titre peut encore être saisie, celui qui en montre le plus.
fn visible(f: &Full, all: &[Area]) -> Option<Area> {
    let seen = |a: &Area| {
        let w = (f.at.0 + f.size.0).min(a.at.0 + a.size.0) - f.at.0.max(a.at.0);
        let y = f.at.1 - a.at.1;
        let ok = w >= 100.0 && y >= -10.0 && y <= a.size.1 - 30.0;
        if ok {
            w
        } else {
            0.0
        }
    };
    let best = all.iter().max_by(|a, b| seen(a).total_cmp(&seen(b)));
    best.filter(|a| seen(a) > 0.0).copied()
}

/// Place gardée de la petite fenêtre, si elle est plausible et encore visible. Le fichier a pu être modifié à la main.
fn remembered(text: &str, all: &[Area]) -> Option<Full> {
    let f: Full = serde_json::from_str(text).ok()?;
    let sane = |v: f64| (100.0..=10_000.0).contains(&v);
    let ok = sane(f.size.0) && sane(f.size.1) && (0.5..=8.0).contains(&f.scale) && !f.max;
    (ok && visible(&f, all).is_some()).then_some(f)
}

/// Position et taille au retour. Si l'écran d'origine a disparu, la fenêtre se centre sur celui-ci : hors écran,
/// elle serait perdue. La taille suit l'échelle de l'écran d'arrivée.
fn target(f: &Full, all: &[Area], here: Area) -> ((f64, f64), (f64, f64)) {
    if let Some(a) = visible(f, all) {
        let k = a.scale / f.scale;
        return (f.at, (f.size.0 * k, f.size.1 * k));
    }
    let k = here.scale / f.scale;
    let bar = 40.0 * here.scale;
    let size = (
        (f.size.0 * k).min(here.size.0),
        (f.size.1 * k).min(here.size.1 - bar),
    );
    let at = (
        here.at.0 + (here.size.0 - size.0) / 2.0,
        here.at.1 + (here.size.1 - bar - size.1) / 2.0,
    );
    (at, size)
}
static FULL: Mutex<Option<Full>> = Mutex::new(None);

/// `place` : dernière place de la petite fenêtre. Au retour, renvoie celle qu'elle vient de quitter.
pub fn set(w: &WebviewWindow, on: bool, place: Option<&str>) -> Result<Option<String>, String> {
    let left = if on { None } else { leaving(w) };
    let done = if on { shrink(w, place) } else { grow(w) };
    done.map(|()| left).map_err(|e| {
        // Jamais une petite fenêtre avec toute l'interface, ou l'inverse.
        let _ = grow(w);
        format!("Windows a refusé de changer la fenêtre. Détail : {e}")
    })
}

fn full() -> std::sync::MutexGuard<'static, Option<Full>> {
    FULL.lock().unwrap_or_else(|e| e.into_inner())
}

fn spot(w: &WebviewWindow, max: bool) -> tauri::Result<Full> {
    let (size, at) = (w.inner_size()?, w.outer_position()?);
    Ok(Full {
        size: (size.width.into(), size.height.into()),
        at: (at.x.into(), at.y.into()),
        scale: w.scale_factor()?,
        max,
    })
}
fn screens(w: &WebviewWindow) -> tauri::Result<Vec<Area>> {
    Ok(w.available_monitors()?.iter().map(Area::from).collect())
}
/// Réduite ou agrandie, la petite fenêtre n'a pas de place à retenir.
pub fn leaving(w: &WebviewWindow) -> Option<String> {
    if full().is_none() || w.is_minimized().ok()? || w.is_maximized().ok()? {
        return None;
    }
    serde_json::to_string(&spot(w, false).ok()?).ok()
}

fn shrink(w: &WebviewWindow, place: Option<&str>) -> tauri::Result<()> {
    if full().is_some() {
        return Ok(());
    }
    let max = w.is_maximized()?;
    if max {
        w.unmaximize()?;
    }
    *full() = Some(spot(w, max)?);
    w.set_min_size(Some(LogicalSize::new(220.0, 260.0)))?;
    w.set_always_on_top(true)?;
    let all = screens(w)?;
    if let Some(f) = place.and_then(|t| remembered(t, &all)) {
        let (at, size) = target(&f, &all, all[0]);
        return put(w, at, size);
    }
    w.set_size(LogicalSize::new(MINI.0, MINI.1))?;
    if let Some(m) = w.current_monitor()? {
        // En haut à droite de l'écran de VECTOR, hors de la barre des tâches.
        let area = m.work_area();
        let width = (MINI.0 * m.scale_factor()) as i32;
        let x = area.position.x + area.size.width as i32 - width - 2 * MARGIN;
        w.set_position(PhysicalPosition::new(x, area.position.y + MARGIN))?;
    }
    Ok(())
}

fn put(w: &WebviewWindow, at: (f64, f64), size: (f64, f64)) -> tauri::Result<()> {
    w.set_position(PhysicalPosition::new(at.0 as i32, at.1 as i32))?;
    w.set_size(PhysicalSize::new(size.0 as u32, size.1 as u32))
}

fn grow(w: &WebviewWindow) -> tauri::Result<()> {
    w.set_always_on_top(false)?;
    let Some(f) = full().take() else {
        return Ok(());
    };
    if w.is_maximized()? {
        w.unmaximize()?;
    }
    let all = screens(w)?;
    let here = w.current_monitor()?.as_ref().map(Area::from);
    if let Some(here) = here.or(all.first().copied()) {
        let (at, size) = target(&f, &all, here);
        put(w, at, size)?;
    }
    w.set_min_size(Some(LogicalSize::new(MIN.0, MIN.1)))?;
    if f.max {
        w.maximize()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Area = Area {
        at: (0.0, 0.0),
        size: (1920.0, 1040.0),
        scale: 1.0,
    };
    const TWO: Area = Area {
        at: (1920.0, 0.0),
        size: (2880.0, 1700.0),
        scale: 1.5,
    };
    fn full(at: (f64, f64), size: (f64, f64), scale: f64) -> Full {
        Full {
            size,
            at,
            scale,
            max: false,
        }
    }

    #[test]
    fn la_fenetre_revient_exactement_a_sa_place() {
        let f = full((200.0, 50.0), (1360.0, 860.0), 1.0);
        assert_eq!(target(&f, &[ONE, TWO], ONE), (f.at, f.size));
        let f = full((2000.0, 50.0), (2040.0, 1290.0), 1.5);
        assert_eq!(target(&f, &[ONE, TWO], ONE), (f.at, f.size));
    }

    #[test]
    fn un_ecran_debranche_ne_perd_pas_la_fenetre() {
        let f = full((2000.0, 50.0), (2040.0, 1290.0), 1.5);
        let (at, size) = target(&f, &[ONE], ONE);
        assert_eq!(
            size,
            (1360.0, 860.0),
            "taille ramenée à l'échelle de l'écran"
        );
        assert!(at.0 >= 0.0 && at.1 >= 0.0 && at.0 + size.0 <= 1920.0 && at.1 + size.1 <= 1040.0);
        // Plus grande que l'écran restant : bornée.
        let f = full((2000.0, 50.0), (2800.0, 1600.0), 1.0);
        let (at, size) = target(&f, &[ONE], ONE);
        assert_eq!((at, size), ((0.0, 0.0), (1920.0, 1000.0)));
    }

    #[test]
    fn la_petite_fenetre_ne_revient_que_la_ou_on_la_voit() {
        let f = full((2000.0, 50.0), (450.0, 540.0), 1.5);
        let text = serde_json::to_string(&f).unwrap();
        assert_eq!(remembered(&text, &[ONE, TWO]), Some(f));
        assert_eq!(remembered(&text, &[ONE]), None, "écran débranché");
        for bad in [
            "",
            "{",
            "{}",
            &text.replace("450", "4"),
            &text.replace("1.5", "0"),
        ] {
            assert_eq!(remembered(bad, &[ONE, TWO]), None, "{bad}");
        }
    }
}
