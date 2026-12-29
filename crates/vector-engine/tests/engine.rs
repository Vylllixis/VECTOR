//! Moteur complet avec doublures d'entrée et de sortie : aucun matériel ni pilote requis.
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vector_core::calib::Step;
use vector_core::profile::builtin_profiles;
use vector_core::sim::Signal;
use vector_core::state::button;
use vector_core::{PadState, Profile, StickConfig, Vec2};
use vector_engine::engine::{Engine, Mode, Side};
use vector_engine::io::*;

#[derive(Default)]
struct World {
    pads: [Option<Reading>; 4],
    sent: Vec<PadState>,
    plugged: bool,
    connects: u32,
    connect_error: Option<OutputError>,
    send_error: bool,
    vibration: Vec<(u32, f64)>,
    hide_slot: bool,
    late: bool,
    connect_ms: u64,
    panic: bool,
}
type W = Arc<Mutex<World>>;
struct FakeIn(W);
struct FakeOut(W);

impl Input for FakeIn {
    fn read(&mut self, s: u32) -> Option<Reading> {
        let w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!w.panic, "panique provoquée par le test");
        w.pads[s as usize]
    }
    fn info(&mut self, slot: u32) -> Option<SlotInfo> {
        self.read(slot).map(|_| SlotInfo {
            slot,
            wireless: false,
            vibration: true,
        })
    }
    fn vibrate(&mut self, s: u32, low: f64, _: f64) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .vibration
            .push((s, low));
        true
    }
}
/// Comme ViGEmBus : la manette virtuelle occupe le premier emplacement libre et y est lisible.
impl Output for FakeOut {
    fn connect(&mut self) -> Result<Option<u32>, OutputError> {
        let ms = self.0.lock().unwrap_or_else(|e| e.into_inner()).connect_ms;
        std::thread::sleep(Duration::from_millis(ms));
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = w.connect_error {
            return Err(e);
        }
        let s = w.pads.iter().position(Option::is_none).unwrap();
        if !w.late {
            w.pads[s] = Some(Reading::default());
        }
        w.plugged = true;
        w.connects += 1;
        Ok((!w.hide_slot).then_some(s as u32))
    }
    fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if w.send_error {
            return Err(OutputError::Failed);
        }
        w.sent.push(*s);
        if w.plugged {
            // La doublure range toujours la virtuelle en 1 (la physique est en 0).
            if let Some(r) = w.pads[1].as_mut() {
                r.state = *s;
                r.packet += 1;
            }
        }
        Ok(())
    }
    fn disconnect(&mut self) {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if w.plugged {
            w.plugged = false;
            w.pads[1] = None;
        }
    }
}

fn pad(x: f64, y: f64, packet: u32) -> Option<Reading> {
    Some(Reading {
        state: PadState {
            left: Vec2::new(x, y),
            buttons: button::A,
            ..Default::default()
        },
        packet,
    })
}
fn setup(pads: [Option<Reading>; 4], id: &str) -> (W, Engine) {
    let w: W = Arc::new(Mutex::new(World {
        pads,
        ..Default::default()
    }));
    let p = builtin_profiles().into_iter().find(|p| p.id == id).unwrap();
    let e = Engine::start(
        Box::new(FakeIn(w.clone())),
        Box::new(FakeOut(w.clone())),
        &p,
        1000,
    );
    (w, e)
}
fn until(what: &str, f: impl Fn() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(
            t.elapsed() < Duration::from_secs(5),
            "délai dépassé : {what}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn frame(e: &Engine) -> vector_engine::engine::Frame {
    e.frame(Side::Left, 0, 500)
}

#[test]
fn demarre_en_lecture_seule_sans_transformer() {
    let (w, e) = setup([pad(0.7, 0.7, 1), None, None, None], "rl-square");
    until("connexion", || frame(&e).connected);
    let f = frame(&e);
    assert_eq!((f.mode, f.slot), (Mode::Analysis, Some(0)));
    assert_eq!(f.trace.output, f.raw);
    e.set_mode(Mode::Preview).unwrap();
    until("transformation", || frame(&e).trace.output.left.x > 0.98);
    assert!(
        w.lock().unwrap().sent.is_empty(),
        "la prévisualisation ne doit rien transmettre"
    );
}

#[test]
fn sortie_transmise_observee_et_jamais_relue() {
    let (w, e) = setup([pad(0.6, 0.6, 1), None, None, None], "rl-square");
    e.set_mode(Mode::Output).unwrap();
    until("transmission", || {
        frame(&e)
            .observed
            .is_some_and(|o| (o.left.x - 0.848_528).abs() < 1e-5)
    });
    let f = frame(&e);
    assert_eq!((f.slot, f.virtual_slot), (Some(0), Some(1)));
    e.select_slot(Some(1)).unwrap();
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(
        frame(&e).slot,
        Some(0),
        "la sortie ne doit pas devenir l’entrée"
    );
    let before = w.lock().unwrap().sent.len();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(
        w.lock().unwrap().sent.len(),
        before,
        "état inchangé : aucun renvoi"
    );
    e.set_mode(Mode::Analysis).unwrap();
    let w = w.lock().unwrap();
    assert_eq!(*w.sent.last().unwrap(), PadState::default());
    assert!(!w.plugged);
}

#[test]
fn emplacement_virtuel_deduit_si_inconnu() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    w.lock().unwrap().hide_slot = true;
    e.set_mode(Mode::Output).unwrap();
    assert_eq!(frame(&e).virtual_slot, Some(1));
}

#[test]
fn deconnexion_neutralise_puis_reconnexion_ailleurs() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, pad(0.3, 0.3, 1), None], "native");
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.left.x == 0.9)
    });
    w.lock().unwrap().pads[0] = None;
    until("neutre", || {
        *w.lock().unwrap().sent.last().unwrap() == PadState::default()
    });
    std::thread::sleep(Duration::from_millis(1300));
    assert_eq!(
        frame(&e).slot,
        None,
        "une autre manette ne prend pas la main d’office"
    );
    w.lock().unwrap().pads[3] = pad(0.5, 0.0, 9);
    until("reconnexion", || frame(&e).slot == Some(3));
    until("reprise", || {
        w.lock().unwrap().sent.last().unwrap().left.x == 0.5
    });
}

#[test]
fn arret_urgence() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.buttons != 0)
    });
    e.emergency_stop();
    until("arrêt", || e.mode() == Mode::Analysis);
    let w = w.lock().unwrap();
    assert_eq!(*w.sent.last().unwrap(), PadState::default());
    assert!(!w.plugged);
    assert!(e
        .notices(0)
        .iter()
        .any(|n| n.text.contains("Arrêt d’urgence")));
}

#[test]
fn erreurs_de_sortie_explicites() {
    let (w, e) = setup([None; 4], "native");
    assert!(e.set_mode(Mode::Output).unwrap_err().contains("Branchez"));
    w.lock().unwrap().pads[0] = pad(0.0, 0.0, 1);
    w.lock().unwrap().connect_error = Some(OutputError::DriverMissing);
    assert!(e.set_mode(Mode::Output).unwrap_err().contains("ViGEmBus"));
    assert_eq!(e.mode(), Mode::Analysis);
    w.lock().unwrap().connect_error = None;
    e.set_mode(Mode::Output).unwrap();
    w.lock().unwrap().send_error = true;
    w.lock().unwrap().pads[0] = pad(0.4, 0.0, 2);
    until("repli", || e.mode() == Mode::Analysis);
    assert!(!w.lock().unwrap().plugged);
}

#[test]
fn fermeture_retire_la_manette_virtuelle() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.buttons != 0)
    });
    drop(e);
    let w = w.lock().unwrap();
    assert!(!w.plugged && *w.sent.last().unwrap() == PadState::default());
}

#[test]
fn simulation_jamais_transmise_et_profil_change_a_chaud() {
    let (w, e) = setup([None; 4], "native");
    e.set_signal(Signal::Rotation, 1).unwrap();
    e.set_mode(Mode::Simulation).unwrap();
    until("trajectoire", || frame(&e).seq > 100);
    let f = frame(&e);
    assert!(
        f.trail.len() <= 500
            && f.trail
                .iter()
                .all(|p| (p[1].hypot(p[2]) - 1.0).abs() < 1e-3)
    );
    let sq = builtin_profiles()
        .into_iter()
        .find(|p| p.id == "rl-square")
        .unwrap();
    e.set_profile(&sq).unwrap();
    until("nouvelle forme", || {
        frame(&e).trail.iter().any(|p| p[3].hypot(p[4]) > 1.35)
    });
    assert!(w.lock().unwrap().sent.is_empty());
    e.set_mode(Mode::Analysis).unwrap();
    assert!(!frame(&e).connected);
}

#[test]
fn paquets_manques_et_statistiques() {
    let (w, e) = setup([pad(0.0, 0.0, 10), None, None, None], "native");
    until("connexion", || frame(&e).connected);
    std::thread::sleep(Duration::from_millis(20));
    w.lock().unwrap().pads[0] = pad(0.1, 0.0, 15);
    until("saut", || e.stats().missed == 4);
    let s = e.stats();
    assert!(s.reads > 10 && s.compute_us.is_some() && s.send_us.is_none());
    e.reset_stats();
    assert_eq!(e.stats().missed, 0);
}

#[test]
fn calibration_par_le_moteur() {
    let (w, e) = setup([pad(0.02, 0.0, 1), None, None, None], "native");
    until("connexion", || frame(&e).connected);
    e.calib_begin();
    e.calib_step(Side::Left, Step::Rest);
    until("repos", || frame(&e).recorded > 150);
    e.calib_step(Side::Left, Step::Rotation);
    for i in 0..80u32 {
        let (s, c) = (f64::from(i) * 0.1).sin_cos();
        w.lock().unwrap().pads[0] = pad(c, s, i + 2);
        std::thread::sleep(Duration::from_millis(4));
    }
    for s in [Step::Cardinals, Step::Diagonals, Step::Release] {
        e.calib_step(Side::Left, s);
    }
    let r = e.calib_report(&StickConfig::default()).unwrap();
    assert!((r.center.x - 0.02).abs() < 1e-9);
}

#[test]
fn vibration_toujours_arretee() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    until("connexion", || frame(&e).connected);
    assert!(e.vibrate(0.5, 0.5, 30).unwrap());
    until("arrêt", || {
        w.lock().unwrap().vibration.last() == Some(&(0, 0.0))
    });
}

/// Charge : profils, modes et lectures concurrents, puis arrêt propre.
#[test]
fn charge_concurrente() {
    let (_w, e) = setup([pad(0.5, 0.5, 1), None, None, None], "native");
    let e = Arc::new(e);
    let profiles: Vec<Profile> = builtin_profiles();
    std::thread::scope(|s| {
        for k in 0..4usize {
            let (e, profiles) = (e.clone(), &profiles);
            s.spawn(move || {
                let t = Instant::now();
                let mut i = k;
                while t.elapsed() < Duration::from_secs(2) {
                    i += 1;
                    match k {
                        0 => e.set_profile(&profiles[i % profiles.len()]).unwrap(),
                        1 => e
                            .set_mode(
                                [
                                    Mode::Preview,
                                    Mode::Output,
                                    Mode::Simulation,
                                    Mode::Analysis,
                                ][i % 4],
                            )
                            .unwrap(),
                        2 => {
                            e.frame(Side::Right, 0, 300);
                        }
                        _ => {
                            e.stats();
                        }
                    }
                    std::thread::sleep(Duration::from_micros(300));
                }
            });
        }
    });
    e.set_mode(Mode::Analysis).unwrap();
}

#[test]
fn changer_d_emplacement_relache_tout() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.buttons != 0)
    });
    e.select_slot(Some(3)).unwrap(); // emplacement vide
    until("neutre", || {
        *w.lock().unwrap().sent.last().unwrap() == PadState::default()
    });
    let f = frame(&e);
    assert!(!f.connected && f.raw == PadState::default());
}

#[test]
fn sortie_refusee_si_son_emplacement_reste_inconnu() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        (w.hide_slot, w.late) = (true, true);
    }
    assert!(e
        .set_mode(Mode::Output)
        .unwrap_err()
        .contains("introuvable"));
    assert!(!w.lock().unwrap().plugged);
    assert_ne!(e.mode(), Mode::Output);
}

#[test]
fn lecture_manquee_une_fois_reprend_la_meme_manette() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    w.lock().unwrap().pads[0] = None;
    until("perte", || !frame(&e).connected);
    w.lock().unwrap().pads[0] = pad(0.5, 0.0, 9);
    until("reprise", || frame(&e).slot == Some(0));
}

#[test]
fn arret_d_urgence_pendant_la_connexion() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    w.lock().unwrap().connect_ms = 300;
    let stop = e.emergency_handle();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        stop();
    });
    assert!(e.set_mode(Mode::Output).unwrap_err().contains("urgence"));
    t.join().unwrap();
    let w = w.lock().unwrap();
    assert!(!w.plugged && w.sent.iter().all(|s| *s == PadState::default()));
}

#[test]
fn activation_trop_lente_jamais_tardive() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    w.lock().unwrap().connect_ms = 10_500;
    assert!(e.set_mode(Mode::Output).is_err());
    std::thread::sleep(Duration::from_millis(900));
    assert_ne!(e.mode(), Mode::Output);
    let w = w.lock().unwrap();
    assert!(!w.plugged && w.sent.iter().all(|s| *s == PadState::default()));
}

#[test]
fn panique_du_moteur_coupe_la_sortie_et_se_voit() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    let marks = Arc::new(Mutex::new(Vec::new()));
    let m = marks.clone();
    e.on_output(move |on| m.lock().unwrap().push(on)).unwrap();
    e.set_mode(Mode::Output).unwrap();
    assert_eq!(*marks.lock().unwrap(), [true]);
    w.lock().unwrap().panic = true;
    until("arrêt visible", || e.mode() == Mode::Analysis);
    until("avertissement", || {
        e.notices(0)
            .iter()
            .any(|n| n.text.contains("erreur interne"))
    });
    assert!(!w.lock().unwrap_or_else(|e| e.into_inner()).plugged);
    assert_eq!(*marks.lock().unwrap(), [true, false]);
    assert!(!frame(&e).connected);
}
