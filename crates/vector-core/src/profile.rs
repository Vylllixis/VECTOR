//! Profils versionnés, validation et profils fournis.
use crate::curve::{Curve, CurveKind};
use crate::shape::{Shape, ShapeKind};
use crate::state::Vec2;
use serde::{Deserialize, Serialize};

/// Version du format JSON. L'incrémenter impose d'ajouter une migration dans [`Profile::from_json`].
///
/// 1 : format initial. 2 : ajout de l'aimant d'angle (`magnet`).
pub const SCHEMA: u32 = 2;
/// Taille maximale d'un profil importé.
pub const MAX_JSON: usize = 256 * 1024;
pub const NATIVE_ID: &str = "native";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeadzoneMode {
    #[default]
    None,
    Radial,
    Axial,
    Square,
    Custom,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Deadzone {
    pub mode: DeadzoneMode,
    pub inner_x: f64,
    pub inner_y: f64,
    pub outer_x: f64,
    pub outer_y: f64,
    pub custom: Shape,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct AntiDeadzone {
    pub axial: bool,
    pub x: f64,
    pub y: f64,
    /// Portion de course sur laquelle l'anti-zone morte s'installe ; 0 = seuil franc.
    pub ramp: f64,
}
impl Default for AntiDeadzone {
    fn default() -> Self {
        Self {
            axial: false,
            x: 0.0,
            y: 0.0,
            ramp: 0.02,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sensitivity {
    pub x: f64,
    pub y: f64,
    pub global: f64,
}
impl Default for Sensitivity {
    fn default() -> Self {
        Self {
            x: 1.0,
            y: 1.0,
            global: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub right: f64,
    pub up: f64,
    pub left: f64,
    pub down: f64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            right: 1.0,
            up: 1.0,
            left: 1.0,
            down: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Drift {
    pub enabled: bool,
    pub window: f64,
}
impl Default for Drift {
    fn default() -> Self {
        Self {
            enabled: false,
            window: 0.06,
        }
    }
}

/// Aimant d'angle : cale la direction sur 4 ou 8 axes sans toucher à la course.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Magnet {
    pub enabled: bool,
    /// 4 (cardinales) ou 8 (cardinales et diagonales).
    pub directions: u8,
    /// Écart maximal, de chaque côté de l'axe, ramené exactement sur l'axe.
    pub angle_deg: f64,
    /// Transition au-delà de cet écart, pour revenir à la direction réelle sans saut.
    pub blend_deg: f64,
}
impl Default for Magnet {
    fn default() -> Self {
        Self {
            enabled: false,
            directions: 4,
            angle_deg: 8.0,
            blend_deg: 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClampMode {
    #[default]
    Axis,
    PreserveAngle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct StickConfig {
    pub center: Vec2,
    pub drift: Drift,
    pub noise: f64,
    pub smoothing_ms: f64,
    pub rotation_deg: f64,
    pub magnet: Magnet,
    pub deadzone: Deadzone,
    /// Contour d'entrée considéré comme 100 % de course.
    pub limit: Shape,
    pub curve: Curve,
    pub output: Shape,
    pub anti_deadzone: AntiDeadzone,
    pub sensitivity: Sensitivity,
    pub limits: Limits,
    /// Plafond de chaque axe en sortie.
    pub saturation: f64,
    pub clamp: ClampMode,
    pub invert_x: bool,
    pub invert_y: bool,
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            drift: Drift::default(),
            noise: 0.0,
            smoothing_ms: 0.0,
            rotation_deg: 0.0,
            magnet: Magnet::default(),
            deadzone: Deadzone::default(),
            limit: Shape::of(ShapeKind::Circle),
            curve: Curve::default(),
            output: Shape::of(ShapeKind::Native),
            anti_deadzone: AntiDeadzone::default(),
            sensitivity: Sensitivity::default(),
            limits: Limits::default(),
            saturation: 1.0,
            clamp: ClampMode::Axis,
            invert_x: false,
            invert_y: false,
        }
    }
}

fn range(errors: &mut Vec<String>, what: &str, v: f64, lo: f64, hi: f64) {
    if !(lo..=hi).contains(&v) {
        let bounds = format!("{lo} et {hi}").replace('.', ",");
        errors.push(format!("{what} : valeur attendue entre {bounds}"));
    }
}

impl StickConfig {
    pub fn validate(&self, side: &str, e: &mut Vec<String>) {
        let w = |s: &str| format!("{side}, {s}");
        range(e, &w("centre X"), self.center.x, -0.3, 0.3);
        range(e, &w("centre Y"), self.center.y, -0.3, 0.3);
        range(e, &w("fenêtre de drift"), self.drift.window, 0.0, 0.2);
        range(e, &w("filtre de bruit"), self.noise, 0.0, 0.05);
        range(e, &w("lissage (ms)"), self.smoothing_ms, 0.0, 50.0);
        range(e, &w("rotation (°)"), self.rotation_deg, -180.0, 180.0);
        let m = &self.magnet;
        range(e, &w("angle d’aimant (°)"), m.angle_deg, 0.0, 30.0);
        range(e, &w("transition d’aimant (°)"), m.blend_deg, 1.0, 30.0);
        if m.directions != 4 && m.directions != 8 {
            e.push(w("aimant : 4 ou 8 directions attendues"));
        } else if m.enabled && m.angle_deg + m.blend_deg > 180.0 / f64::from(m.directions) {
            e.push(format!(
                "{side} : l’angle et la transition de l’aimant dépassent ensemble {}°, la moitié de l’écart entre deux directions.",
                if m.directions == 4 { "45" } else { "22,5" }
            ));
        }
        let d = &self.deadzone;
        for (n, v) in [
            ("zone morte intérieure X", d.inner_x),
            ("zone morte intérieure Y", d.inner_y),
        ] {
            range(e, &w(n), v, 0.0, 0.9);
        }
        for (n, v) in [
            ("zone morte extérieure X", d.outer_x),
            ("zone morte extérieure Y", d.outer_y),
        ] {
            range(e, &w(n), v, 0.0, 0.5);
        }
        self.limit.validate(&w("limite extérieure"), e);
        self.output.validate(&w("forme de sortie"), e);
        d.custom.validate(&w("zone morte personnalisée"), e);
        self.curve.validate(&w("courbe"), e);
        let a = &self.anti_deadzone;
        range(e, &w("anti-zone morte X"), a.x, 0.0, 0.5);
        range(e, &w("anti-zone morte Y"), a.y, 0.0, 0.5);
        range(e, &w("rampe d’anti-zone morte"), a.ramp, 0.0, 0.5);
        for (n, v) in [
            ("sensibilité X", self.sensitivity.x),
            ("sensibilité Y", self.sensitivity.y),
            ("sensibilité globale", self.sensitivity.global),
        ] {
            range(e, &w(n), v, 0.1, 3.0);
        }
        let l = &self.limits;
        for (n, v) in [
            ("limite droite", l.right),
            ("limite haut", l.up),
            ("limite gauche", l.left),
            ("limite bas", l.down),
        ] {
            range(e, &w(n), v, 0.1, 1.0);
        }
        range(e, &w("saturation"), self.saturation, 0.1, 1.0);
        if e.is_empty() {
            self.check_coherence(side, e);
        }
    }

    /// La zone active (entre zone morte et limite) doit garder au moins 5 % de course partout.
    fn check_coherence(&self, side: &str, e: &mut Vec<String>) {
        const MIN_SPAN: f64 = 0.05;
        const ANGLES: u32 = 360;
        let d = &self.deadzone;
        let pipe = crate::pipeline::StickPipeline::new(self);
        let any = |f: &dyn Fn(f64, f64) -> bool| {
            (0..ANGLES).any(|i| {
                let (s, c) = (f64::from(i) / f64::from(ANGLES) * std::f64::consts::TAU).sin_cos();
                f(c, s)
            })
        };
        if !self.anti_deadzone.axial
            && any(&|x, y| pipe.anti_radius(x, y) + MIN_SPAN > pipe.reach(x, y))
        {
            e.push(format!("{side} : l’anti-zone morte atteint le contour de sortie dans au moins une direction. Pousser le stick réduirait la sortie : baissez l’anti-zone morte ou agrandissez la forme de sortie."));
        }
        if d.mode == DeadzoneMode::Axial {
            if d.inner_x + d.outer_x > 1.0 - MIN_SPAN || d.inner_y + d.outer_y > 1.0 - MIN_SPAN {
                e.push(format!(
                    "{side} : les zones mortes intérieure et extérieure se rejoignent sur un axe. Réduisez l’une des deux."
                ));
            }
            return;
        }
        let thin = any(&|x, y| {
            let (inner, outer) = pipe.zone(x, y);
            inner + MIN_SPAN > outer
        });
        if thin {
            e.push(format!("{side} : la zone morte intérieure atteint la limite extérieure dans au moins une direction. Réduisez la zone morte intérieure ou extérieure."));
        }
    }

    pub fn warnings(&self) -> Vec<String> {
        let mut w = self.curve.warnings();
        let a = &self.anti_deadzone;
        if (a.x > 0.0) != (a.y > 0.0) && !a.axial {
            w.push("Anti-zone morte radiale : un axe à zéro l’annule. Réglez les deux axes ou passez en mode axial.".into());
        }
        if (a.x > 0.0 || a.y > 0.0) && a.ramp == 0.0 {
            w.push("Anti-zone morte sans rampe : la sortie saute directement au seuil dès que le stick quitte la zone morte.".into());
        }
        let d = &self.deadzone;
        if matches!(
            d.mode,
            DeadzoneMode::Radial | DeadzoneMode::Square | DeadzoneMode::Custom
        ) && (d.inner_x > 0.0) != (d.inner_y > 0.0)
        {
            w.push("Ce mode combine X et Y : une valeur nulle sur un axe annule la zone morte intérieure. Utilisez le mode axial pour un seul axe.".into());
        }
        if d.mode == DeadzoneMode::None && d.inner_x + d.inner_y > 0.0 {
            w.push("Le mode « Aucune » ignore la zone morte intérieure réglée.".into());
        }
        if self.smoothing_ms > 0.0 {
            w.push(format!(
                "Lissage actif : retard d’environ {} ms sur un mouvement continu.",
                format!("{:.1}", self.smoothing_ms).replace('.', ",")
            ));
        }
        w
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct TriggerConfig {
    pub inner: f64,
    pub outer: f64,
    pub min: f64,
    pub max: f64,
    pub curve: Curve,
    pub digital: bool,
    pub threshold: f64,
}
impl Default for TriggerConfig {
    fn default() -> Self {
        Self {
            inner: 0.0,
            outer: 0.0,
            min: 0.0,
            max: 1.0,
            curve: Curve::default(),
            digital: false,
            threshold: 0.5,
        }
    }
}
impl TriggerConfig {
    pub fn validate(&self, side: &str, e: &mut Vec<String>) {
        range(
            e,
            &format!("{side}, zone morte basse"),
            self.inner,
            0.0,
            0.9,
        );
        range(
            e,
            &format!("{side}, zone morte haute"),
            self.outer,
            0.0,
            0.9,
        );
        range(e, &format!("{side}, sortie minimale"), self.min, 0.0, 1.0);
        range(e, &format!("{side}, sortie maximale"), self.max, 0.0, 1.0);
        range(
            e,
            &format!("{side}, seuil numérique"),
            self.threshold,
            0.01,
            1.0,
        );
        self.curve.validate(&format!("{side}, courbe"), e);
        if self.inner + self.outer > 0.95 + 1e-9 {
            e.push(format!(
                "{side} : les zones mortes basse et haute couvrent plus de 95 % de la course. Réduisez l’une des deux."
            ));
        }
        if self.min >= self.max {
            e.push(format!(
                "{side} : la sortie minimale doit rester inférieure à la sortie maximale."
            ));
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub schema: u32,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Fourni avec l'application. Seul le profil neutre est totalement verrouillé.
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub updated_at: u64,
    pub left: StickConfig,
    pub right: StickConfig,
    pub lt: TriggerConfig,
    pub rt: TriggerConfig,
    /// buttons[source] = cible (indices de `button::ALL`) ou null pour désactiver.
    pub buttons: Vec<Option<u8>>,
}

impl Profile {
    pub fn neutral(id: &str, name: &str, description: &str) -> Self {
        Self {
            schema: SCHEMA,
            id: id.into(),
            name: name.into(),
            description: description.into(),
            builtin: true,
            updated_at: 0,
            left: StickConfig::default(),
            right: StickConfig::default(),
            lt: TriggerConfig::default(),
            rt: TriggerConfig::default(),
            buttons: (0..14).map(Some).collect(),
        }
    }

    pub fn is_locked(&self) -> bool {
        self.id == NATIVE_ID
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut e = Vec::new();
        if self.schema != SCHEMA {
            e.push(format!(
                "Version de format {} non prise en charge (attendue : {SCHEMA}).",
                self.schema
            ));
        }
        if !valid_id(&self.id) {
            e.push("Identifiant de profil invalide.".into());
        }
        let n = self.name.trim().chars().count();
        if !(1..=60).contains(&n) {
            e.push("Le nom doit contenir entre 1 et 60 caractères.".into());
        } else if self.name.chars().any(char::is_control) {
            e.push(
                "Le nom contient un caractère invisible, comme une tabulation. Retapez-le.".into(),
            );
        }
        if self.description.chars().count() > 500 {
            e.push("La description dépasse 500 caractères.".into());
        }
        if self.buttons.len() != 14 || self.buttons.iter().flatten().any(|&b| b >= 14) {
            e.push("Table de remappage invalide.".into());
        }
        let mut s = Vec::new();
        self.left.validate("Stick gauche", &mut s);
        e.append(&mut s);
        self.right.validate("Stick droit", &mut s);
        e.append(&mut s);
        self.lt.validate("Gâchette LT", &mut e);
        self.rt.validate("Gâchette RT", &mut e);
        if e.is_empty() {
            Ok(())
        } else {
            Err(e)
        }
    }

    /// Profil écrit par une version plus récente de VECTOR : intact, mais illisible ici.
    pub fn is_newer(text: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
            .ok()
            .and_then(|v| v.get("schema")?.as_u64())
            .is_some_and(|s| s > u64::from(SCHEMA))
    }

    pub fn from_json(text: &str) -> Result<Self, Vec<String>> {
        if text.len() > MAX_JSON {
            return Err(vec!["Fichier trop volumineux pour un profil.".into()]);
        }
        let mut v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|e| vec![format!("Ce fichier est abîmé, ou a été modifié à la main : demandez une nouvelle copie, ou exportez-le à nouveau. Détail : {e}")])?;
        match v.get("schema").and_then(serde_json::Value::as_u64) {
            Some(s) if s == u64::from(SCHEMA) => {}
            // 1 → 2 : l'aimant absent prend sa valeur par défaut, désactivé. La réponse ne change pas.
            Some(1) => v["schema"] = SCHEMA.into(),
            Some(s) => {
                return Err(vec![format!(
                    "Ce profil vient d’une version plus récente de VECTOR : mettez VECTOR à jour pour l’ouvrir. Version de format {s}, attendue : {SCHEMA}."
                )])
            }
            None => {
                return Err(vec![
                    "Ce fichier n’est pas un profil VECTOR (champ « schema » absent).".into(),
                ])
            }
        }
        // L'erreur recopie des morceaux du fichier, peut-être reçu d'un inconnu : ni long texte, ni mise en page.
        let mut p: Profile = serde_json::from_value(v).map_err(|e| {
            let e = e.to_string();
            let mut short: String = e.chars().filter(|c| !c.is_control()).take(160).collect();
            if short.len() < e.len() {
                short.push('…');
            }
            vec![format!("Profil invalide : {short}")]
        })?;
        // Un espace invisible ferait passer deux noms identiques pour différents.
        p.name = p.name.trim().into();
        p.validate()?;
        Ok(p)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("un profil est toujours sérialisable")
    }
}

/// Identifiants utilisables comme noms de fichiers sans risque de traversée de dossier.
pub fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Profils fournis. Ce sont des points de départ expérimentaux, aucun gain n'est mesuré ni promis.
pub fn builtin_profiles() -> Vec<Profile> {
    let with = |id: &str, name: &str, desc: &str, f: &dyn Fn(&mut StickConfig)| {
        let mut p = Profile::neutral(id, name, desc);
        f(&mut p.left);
        p
    };
    vec![
        Profile::neutral(NATIVE_ID, "Native", "Aucune transformation : la sortie est identique à l’entrée. Profil de référence, verrouillé."),
        with("rl-circular", "Rocket League Circular", "Stick gauche ramené dans un cercle de rayon 1 : diagonales limitées à environ 0,71 par axe.", &|s| s.output = Shape::of(ShapeKind::Circle)),
        with("rl-hybrid-25", "Rocket League Hybrid 25", "Stick gauche, 25 % du chemin entre cercle et carré : diagonales à environ 0,78 par axe.", &|s| s.output = Shape::hybrid(0.25)),
        with("rl-hybrid-50", "Rocket League Hybrid 50", "Stick gauche, à mi-chemin entre cercle et carré : diagonales à environ 0,85 par axe.", &|s| s.output = Shape::hybrid(0.5)),
        with("rl-hybrid-75", "Rocket League Hybrid 75", "Stick gauche, 75 % du chemin entre cercle et carré : diagonales à environ 0,93 par axe.", &|s| s.output = Shape::hybrid(0.75)),
        with("rl-square", "Rocket League Square", "Cercle étendu au carré sur le stick gauche : les diagonales atteignent 1 sur les deux axes.", &|s| s.output = Shape::of(ShapeKind::Square)),
        with("precision", "Precision", "Courbe progressive légère et petite zone morte sur le stick gauche : plus de résolution près du centre, réponse plus vive en fin de course.", &|s| {
            s.curve = Curve::of(CurveKind::Progressive, 0.2);
            s.deadzone.mode = DeadzoneMode::Radial;
            s.deadzone.inner_x = 0.03;
            s.deadzone.inner_y = 0.03;
        }),
        with("custom", "Custom", "Base libre, identique à Native au départ.", &|_| {}),
    ]
}
