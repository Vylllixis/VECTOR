//! Couleur de la fenêtre Windows, accordée au thème. Les thèmes sont décrits une seule fois, pour l'interface et ici.
use serde::Deserialize;
use tauri::window::Color;
use tauri::{Theme, WebviewWindow};

const THEMES: &str = include_str!("../../ui/src/lib/themes.json");

#[derive(Deserialize)]
struct Entry {
    id: String,
    light: bool,
    bg: String,
}

fn find(id: &str) -> Option<(bool, Color)> {
    let all: Vec<Entry> = serde_json::from_str(THEMES).ok()?;
    let t = all.into_iter().find(|t| t.id == id)?;
    let part = |i: usize| u8::from_str_radix(t.bg.get(i..i + 2)?, 16).ok();
    Some((t.light, Color(part(1)?, part(3)?, part(5)?, 255)))
}

/// Barre de titre et fond. « system » laisse Windows choisir la barre de titre, et l'interface en suit le choix.
pub fn of(id: &str, windows_light: bool) -> (Option<Theme>, Color) {
    let system = id == "system";
    let id = match (system, windows_light) {
        (true, true) => "light",
        (true, false) => "vector",
        _ => id,
    };
    let (light, bg) = find(id).unwrap_or((false, Color(9, 12, 17, 255)));
    let bar = if light { Theme::Light } else { Theme::Dark };
    ((!system).then_some(bar), bg)
}

/// Un échec ne touche que la barre de titre : il ne mérite pas d'interrompre l'enregistrement.
pub fn apply(w: &WebviewWindow, id: &str) {
    let _ = w.set_theme(of(id, false).0);
    ground(w, id);
}

/// Fond seul : suit Windows quand son mode change pendant que VECTOR tourne.
pub fn ground(w: &WebviewWindow, id: &str) {
    let light = w.theme().is_ok_and(|t| t == Theme::Light);
    let _ = w.set_background_color(Some(of(id, light).1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector_engine::store;

    #[test]
    fn every_theme_offered_is_described_and_accepted() {
        let all: Vec<Entry> = serde_json::from_str(THEMES).unwrap();
        let mut ids: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        assert!(ids.iter().all(|id| find(id).is_some()));
        ids.push("system");
        assert_eq!(ids, store::THEMES);
    }

    #[test]
    fn window_follows_the_theme() {
        let (bar, bg) = of("light", false);
        assert!(bar == Some(Theme::Light) && (bg.0, bg.1, bg.2) == (0xf3, 0xf5, 0xf8));
        let (bar, bg) = of("vector", true);
        assert!(bar == Some(Theme::Dark) && (bg.0, bg.1, bg.2) == (9, 12, 17));
        assert!(of("system", true).0.is_none());
        assert_eq!(of("system", true).1 .0, 0xf3);
        assert_eq!(of("system", false).1 .0, 9);
    }
}
