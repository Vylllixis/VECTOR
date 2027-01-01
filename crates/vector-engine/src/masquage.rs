//! Cache la vraie manette aux jeux pendant la sortie, par HidHide, que VECTOR n'installe jamais.
//! Seul ce que VECTOR a ajouté est retiré à l'arrêt : les réglages de la personne restent les siens.
//! Une trace sur le disque, écrite avant tout changement, permet de rendre la manette après un plantage.
use crate::io::{Output, OutputError};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::{fs, io};
use vector_core::state::PadState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    /// Programmes qui voient encore les manettes cachées.
    Apps,
    /// Périphériques cachés, par identifiant d'instance.
    Devices,
}

pub trait Driver {
    fn list(&mut self, l: List) -> io::Result<Vec<String>>;
    fn set_list(&mut self, l: List, v: &[String]) -> io::Result<()>;
    fn active(&mut self) -> io::Result<bool>;
    fn set_active(&mut self, on: bool) -> io::Result<()>;
    /// La liste des programmes désigne alors ceux qui ne voient plus rien.
    fn inverse(&mut self) -> io::Result<bool>;
}

/// Ce que le masquage demande à Windows, remplacé dans les essais.
pub trait Machine: Send + Sync {
    /// `NotFound` : HidHide n'est pas installé. `PermissionDenied` : son programme de réglage est ouvert.
    fn driver(&self) -> io::Result<Box<dyn Driver>>;
    /// Chemin de VECTOR tel que le pilote le connaît.
    fn app(&self) -> Option<String>;
    /// Périphériques de chaque manette XInput branchée.
    fn pads(&self) -> Vec<Vec<String>>;
    /// Manettes XInput vues par un programme ordinaire, donc par un jeu.
    fn seen(&self) -> Option<usize>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HideState {
    #[default]
    Off,
    /// Un programme ordinaire ne voyait plus la manette.
    Hidden,
    /// Le pilote a accepté, sans contrôle possible.
    Unverified,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Undo {
    apps: Vec<String>,
    devices: Vec<String>,
    activated: bool,
}

pub struct Hiding {
    /// Choix de la personne.
    pub wanted: AtomicBool,
    record: PathBuf,
    machine: Box<dyn Machine>,
    /// État affiché, et vrai tant que la sortie tient le masquage.
    state: Mutex<(HideState, bool)>,
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn missing(have: &[String], want: &[String]) -> Vec<String> {
    let absent = |w: &&String| !have.iter().any(|h| same(h, w));
    want.iter().filter(absent).cloned().collect()
}

fn without(d: &mut dyn Driver, l: List, gone: &[String]) -> io::Result<()> {
    let have = d.list(l)?;
    let kept: Vec<_> = have
        .iter()
        .filter(|h| !gone.iter().any(|g| same(g, h)))
        .cloned()
        .collect();
    if kept.len() == have.len() {
        return Ok(());
    }
    d.set_list(l, &kept)
}

impl Hiding {
    pub fn new(record: PathBuf, wanted: bool, machine: Box<dyn Machine>) -> Self {
        Self {
            wanted: AtomicBool::new(wanted),
            record,
            machine,
            state: Mutex::default(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, (HideState, bool)> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn state(&self) -> HideState {
        self.lock().0
    }

    /// Rend la manette si une trace est restée. Sans effet pendant une sortie. Faux : à refaire.
    pub fn repair(&self) -> bool {
        let s = self.lock();
        s.1 || self.undo().is_ok()
    }

    fn undo(&self) -> io::Result<()> {
        let text = match fs::read_to_string(&self.record) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        let u: Undo = serde_json::from_str(&text).unwrap_or_default();
        match self.machine.driver() {
            Ok(mut d) => {
                let d = d.as_mut();
                without(d, List::Devices, &u.devices)?;
                if u.activated {
                    d.set_active(false)?;
                }
                without(d, List::Apps, &u.apps)?;
            }
            // HidHide désinstallé entre-temps : plus rien n'est caché.
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        fs::remove_file(&self.record)
    }

    fn apply(&self) -> Result<HideState, OutputError> {
        if !self.wanted.load(Ordering::Relaxed) {
            return Ok(HideState::Off);
        }
        let open = |e: io::Error| match e.kind() {
            io::ErrorKind::PermissionDenied => OutputError::HideBusy,
            _ => OutputError::HideFailed,
        };
        // Reste d'un arrêt brutal : sans cela, il passerait pour un réglage de la personne.
        self.undo().map_err(open)?;
        let mut d = match self.machine.driver() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(HideState::Off),
            r => r.map_err(open)?,
        };
        let pads = self.machine.pads();
        let pad = match pads.as_slice() {
            [p] => p,
            [] => return Err(OutputError::HideNone),
            _ => return Err(OutputError::HideMany),
        };
        let app = self.machine.app().ok_or(OutputError::HideFailed)?;
        let before = self.machine.seen();
        let changed = (|| {
            if d.inverse()? {
                return Ok(false);
            }
            let (apps, devices) = (d.list(List::Apps)?, d.list(List::Devices)?);
            let u = Undo {
                apps: missing(&apps, &[app]),
                devices: missing(&devices, pad),
                activated: !d.active()?,
            };
            let text = serde_json::to_string(&u)?;
            fs::write(&self.record, text)?;
            // VECTOR d'abord : il ne doit jamais perdre la manette qu'il cache.
            if !u.apps.is_empty() {
                d.set_list(List::Apps, &[apps, u.apps].concat())?;
            }
            if !u.devices.is_empty() {
                d.set_list(List::Devices, &[devices, u.devices].concat())?;
            }
            if u.activated {
                d.set_active(true)?;
            }
            Ok::<_, io::Error>(true)
        })();
        drop(d); // un seul programme à la fois peut parler au pilote
        match changed {
            Ok(true) => {}
            Ok(false) => return Err(OutputError::HideInverse),
            Err(_) => return Err(OutputError::HideFailed),
        }
        match (before, self.machine.seen()) {
            (_, Some(n)) if n > 0 => Err(OutputError::StillVisible),
            (Some(n), Some(0)) if n > 0 => Ok(HideState::Hidden),
            _ => Ok(HideState::Unverified),
        }
    }

    fn hold(&self) -> Result<(), OutputError> {
        let mut s = self.lock();
        let r = self.apply();
        if r.is_err() {
            let _ = self.undo(); // sinon refait en arrière-plan
        }
        *s = (*r.as_ref().unwrap_or(&HideState::Off), r.is_ok());
        r.map(|_| ())
    }

    fn release(&self) {
        let mut s = self.lock();
        if std::mem::take(&mut *s).1 {
            let _ = self.undo();
        }
    }
}

/// Sortie qui cache la vraie manette tant que la virtuelle existe. Tous les arrêts passent par `disconnect`.
pub struct Masked<O: Output> {
    pub inner: O,
    pub hiding: Arc<Hiding>,
}

impl<O: Output> Output for Masked<O> {
    fn connect(&mut self) -> Result<(), OutputError> {
        // Avant la manette virtuelle : elle ne peut pas être confondue avec la vraie.
        self.hiding.hold()?;
        self.inner.connect().inspect_err(|_| self.hiding.release())
    }
    fn slot(&mut self) -> Result<u32, String> {
        self.inner.slot()
    }
    fn detail(&self) -> Option<String> {
        self.inner.detail()
    }
    fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
        self.inner.send(s)
    }
    fn disconnect(&mut self) {
        // La virtuelle part d'abord : le jeu ne voit jamais les deux.
        self.inner.disconnect();
        self.hiding.release();
    }
}

impl<O: Output> Drop for Masked<O> {
    fn drop(&mut self) {
        self.disconnect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Pc {
        absent: bool,
        busy: bool,
        inverse: bool,
        /// Le filtre accepte sans rien cacher.
        useless: bool,
        /// Refuse la n-ième écriture à venir.
        fail_at: Option<u32>,
        apps: Vec<String>,
        devices: Vec<String>,
        active: bool,
        pads: Vec<Vec<String>>,
    }
    #[derive(Clone)]
    struct Fake(Arc<Mutex<Pc>>);
    impl Fake {
        fn pc(&self) -> MutexGuard<'_, Pc> {
            self.0.lock().unwrap()
        }
        fn write(&self) -> io::Result<()> {
            let mut p = self.pc();
            match p.fail_at {
                Some(0) => {
                    p.fail_at = None;
                    return Err(io::ErrorKind::Other.into());
                }
                Some(n) => p.fail_at = Some(n - 1),
                None => {}
            }
            Ok(())
        }
    }
    impl Driver for Fake {
        fn list(&mut self, l: List) -> io::Result<Vec<String>> {
            let p = self.pc();
            Ok(if l == List::Apps { &p.apps } else { &p.devices }.clone())
        }
        fn set_list(&mut self, l: List, v: &[String]) -> io::Result<()> {
            self.write()?;
            let mut p = self.pc();
            *(if l == List::Apps {
                &mut p.apps
            } else {
                &mut p.devices
            }) = v.to_vec();
            Ok(())
        }
        fn active(&mut self) -> io::Result<bool> {
            Ok(self.pc().active)
        }
        fn set_active(&mut self, on: bool) -> io::Result<()> {
            self.write()?;
            self.pc().active = on;
            Ok(())
        }
        fn inverse(&mut self) -> io::Result<bool> {
            Ok(self.pc().inverse)
        }
    }
    impl Machine for Fake {
        fn driver(&self) -> io::Result<Box<dyn Driver>> {
            let p = self.pc();
            if p.absent {
                return Err(io::ErrorKind::NotFound.into());
            }
            if p.busy {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(Box::new(self.clone()))
        }
        fn app(&self) -> Option<String> {
            Some(r"\Device\HarddiskVolume3\VECTOR.exe".into())
        }
        fn pads(&self) -> Vec<Vec<String>> {
            self.pc().pads.clone()
        }
        fn seen(&self) -> Option<usize> {
            let p = self.pc();
            let hidden = |d: &Vec<String>| {
                p.active
                    && !p.useless
                    && d.iter()
                        .all(|d| missing(&p.devices, std::slice::from_ref(d)).is_empty())
            };
            Some(p.pads.iter().filter(|d| !hidden(d)).count())
        }
    }

    #[derive(Default)]
    struct Pad(bool);
    impl Output for Pad {
        fn connect(&mut self) -> Result<(), OutputError> {
            if self.0 {
                return Err(OutputError::DriverMissing);
            }
            Ok(())
        }
        fn slot(&mut self) -> Result<u32, String> {
            Ok(1)
        }
        fn send(&mut self, _: &PadState) -> Result<(), OutputError> {
            Ok(())
        }
        fn disconnect(&mut self) {}
    }

    fn setup(name: &str) -> (Fake, Masked<Pad>, PathBuf) {
        let f = Fake(Arc::new(Mutex::new(Pc {
            apps: vec!["autre.exe".into()],
            devices: vec!["HID\\AUTRE".into()],
            pads: vec![vec!["HID\\A&IG_00\\1".into(), "USB\\A\\2".into()]],
            ..Default::default()
        })));
        let record = std::env::temp_dir().join(format!("vector-hh-{name}-{}", std::process::id()));
        let _ = fs::remove_file(&record);
        let hiding = Arc::new(Hiding::new(record.clone(), true, Box::new(f.clone())));
        let inner = Pad::default();
        (f, Masked { inner, hiding }, record)
    }
    /// Les réglages de la personne, et rien d'autre.
    fn untouched(f: &Fake, record: &std::path::Path) {
        let p = f.pc();
        assert_eq!(p.apps, ["autre.exe"]);
        assert_eq!(p.devices, ["HID\\AUTRE"]);
        assert!(!p.active && !record.exists());
    }

    #[test]
    fn cachee_pendant_la_sortie_puis_rendue() {
        let (f, mut o, r) = setup("cycle");
        o.connect().unwrap();
        assert_eq!(o.hiding.state(), HideState::Hidden);
        assert_eq!(f.seen(), Some(0));
        assert!(f.pc().apps.contains(&f.app().unwrap()), "VECTOR la voit");
        assert!(
            o.hiding.repair() && f.seen() == Some(0),
            "réparation sans effet en sortie"
        );
        o.disconnect();
        untouched(&f, &r);
        assert_eq!(o.hiding.state(), HideState::Off);
        o.connect().unwrap();
        drop(o);
        untouched(&f, &r);
    }

    #[test]
    fn rien_ne_reste_cache_apres_un_echec() {
        for n in 0..3 {
            let (f, mut o, r) = setup("echec");
            f.pc().fail_at = Some(n);
            assert_eq!(o.connect(), Err(OutputError::HideFailed), "{n}");
            untouched(&f, &r);
        }
        let (f, mut o, r) = setup("sans-vigem");
        o.inner.0 = true;
        assert_eq!(o.connect(), Err(OutputError::DriverMissing));
        untouched(&f, &r);
        let (f, mut o, r) = setup("inutile");
        f.pc().useless = true;
        assert_eq!(o.connect(), Err(OutputError::StillVisible));
        untouched(&f, &r);
    }

    #[test]
    fn refus_expliques_et_absence_sans_effet() {
        let (f, mut o, r) = setup("refus");
        let try_it = |o: &mut Masked<Pad>, set: fn(&mut Pc), e: OutputError| {
            let pads = f.pc().pads.clone();
            set(&mut f.pc());
            assert_eq!(o.connect(), Err(e));
            let mut p = f.pc();
            (p.pads, p.busy, p.inverse) = (pads, false, false);
            drop(p);
            untouched(&f, &r);
        };
        try_it(&mut o, |p| p.pads.clear(), OutputError::HideNone);
        try_it(
            &mut o,
            |p| p.pads.push(vec!["X".into()]),
            OutputError::HideMany,
        );
        try_it(&mut o, |p| p.busy = true, OutputError::HideBusy);
        try_it(&mut o, |p| p.inverse = true, OutputError::HideInverse);
        f.pc().absent = true;
        o.connect().unwrap();
        assert_eq!(o.hiding.state(), HideState::Off);
        o.disconnect();
        f.pc().absent = false;
        o.hiding.wanted.store(false, Ordering::Relaxed);
        o.connect().unwrap();
        untouched(&f, &r);
    }

    #[test]
    fn manette_rendue_apres_un_arret_brutal() {
        let (f, mut o, r) = setup("plantage");
        o.connect().unwrap();
        std::mem::forget(o);
        let next = Hiding::new(r.clone(), true, Box::new(f.clone()));
        f.pc().busy = true;
        assert!(!next.repair() && r.exists(), "à refaire plus tard");
        f.pc().busy = false;
        assert!(next.repair());
        untouched(&f, &r);
    }

    #[test]
    fn reglages_deja_faits_a_la_main_gardes() {
        let (f, mut o, r) = setup("manuel");
        let app = f.app().unwrap().to_uppercase();
        let pad = f.pc().pads[0].clone();
        f.pc().apps.push(app.clone());
        f.pc().devices.extend(pad.clone());
        f.pc().active = true;
        o.connect().unwrap();
        o.disconnect();
        let p = f.pc();
        assert!(p.active && p.apps.contains(&app) && p.devices.ends_with(&pad));
        assert!(!r.exists());
    }
}
