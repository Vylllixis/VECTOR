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
    prepare_error: Option<OutputError>,
    prepare_ms: u64,
    send_error: bool,
    /// Envois que le pilote ne prend pas, comme si Windows n'avait rien redemandé.
    busy: u32,
    /// Un envoi n'a pas été pris : le pilote garde cette dernière erreur.
    refused: bool,
    vibration: Vec<(u32, f64)>,
    /// Vibrations demandées par le jeu, pas encore lues.
    asked: Vec<(f64, f64)>,
    /// Windows refuse les ordres de vibration.
    deaf: bool,
    hide_slot: bool,
    late: bool,
    /// Délai avant que Windows montre la manette virtuelle.
    appear_ms: u64,
    plugged_at: Option<Instant>,
    /// Réponse erronée du pilote.
    lie: Option<u32>,
    /// La physique décroche à la création : la virtuelle prend sa place, elle revient en 2.
    steals: bool,
    /// Emplacement de la virtuelle.
    virt: usize,
    /// Autre manette branchée au même instant en 3, au stick qui tremble comme la signature.
    intruder: bool,
    noise: u32,
    infos: u32,
    battery: Option<u8>,
    connect_ms: u64,
    panic: bool,
    /// Le pilote lui-même provoque l'erreur interne, à chaque envoi.
    send_panic: bool,
    /// Prochaine lecture figée, comme pendant une veille, puis manette absente au réveil.
    sleep: bool,
}
type W = Arc<Mutex<World>>;
struct FakeIn(W);
struct FakeOut(W);

impl Input for FakeIn {
    fn read(&mut self, s: u32) -> Option<Reading> {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if std::mem::take(&mut w.sleep) {
            std::thread::sleep(Duration::from_millis(2200));
            let last = w.pads[0].take();
            return last;
        }
        assert!(!w.panic, "panique provoquée par le test");
        let ms = Duration::from_millis(w.appear_ms);
        if !w.late && w.pads[w.virt].is_none() && w.plugged_at.is_some_and(|t| t.elapsed() >= ms) {
            let v = w.virt;
            w.pads[v] = Some(Reading::default());
        }
        if w.intruder && w.plugged {
            w.noise += 1;
            let x = [0.004, 0.004, 0.008, 0.006, 0.008][w.noise as usize / 3 % 5];
            w.pads[2] = pad(x, 0.0, w.noise).map(|mut r| {
                r.state.buttons = 0;
                r
            });
        }
        w.pads[s as usize]
    }
    fn battery(&mut self, slot: u32) -> Option<u8> {
        assert_eq!(slot, 0, "seule la manette lue est interrogée");
        self.0.lock().unwrap_or_else(|e| e.into_inner()).battery
    }
    fn info(&mut self, slot: u32) -> Option<SlotInfo> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).infos += 1;
        self.read(slot).map(|_| SlotInfo {
            slot,
            wireless: false,
            vibration: true,
        })
    }
    fn vibrate(&mut self, s: u32, low: f64, _: f64) -> bool {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // Comme Windows : aucun ordre n'atteint un emplacement vide.
        let ok = w.pads[s as usize].is_some() && !w.deaf;
        if ok {
            w.vibration.push((s, low));
        }
        ok
    }
}
/// Comme ViGEmBus : la manette virtuelle occupe le premier emplacement libre et y est lisible.
impl Output for FakeOut {
    fn prepare(&mut self) -> Result<(), OutputError> {
        let (ms, e) = {
            let w = self.0.lock().unwrap_or_else(|e| e.into_inner());
            (w.prepare_ms, w.prepare_error)
        };
        std::thread::sleep(Duration::from_millis(ms));
        e.map_or(Ok(()), Err)
    }
    fn connect(&mut self) -> Result<(), OutputError> {
        let ms = self.0.lock().unwrap_or_else(|e| e.into_inner()).connect_ms;
        std::thread::sleep(Duration::from_millis(ms));
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = w.connect_error {
            return Err(e);
        }
        w.plugged = true;
        w.plugged_at = Some(Instant::now());
        w.connects += 1;
        if w.steals {
            w.pads[1] = w.pads[0].take();
            w.virt = 0;
        }
        Ok(())
    }
    fn slot(&mut self) -> Result<u32, String> {
        let w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if w.hide_slot {
            return Err("user index out of range".into());
        }
        Ok(w.lie.unwrap_or(w.virt as u32))
    }
    fn detail(&self) -> Option<String> {
        let w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        (w.send_error || w.refused).then(|| "erreur du pilote".into())
    }
    fn send(&mut self, s: &PadState) -> Result<(), OutputError> {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!w.send_panic, "panique de la sortie provoquée par le test");
        if w.send_error {
            return Err(OutputError::Failed);
        }
        if w.busy > 0 {
            w.busy -= 1;
            w.refused = true;
            return Err(OutputError::Busy);
        }
        w.sent.push(*s);
        if w.plugged {
            // La doublure range toujours la virtuelle en 1 (la physique est en 0).
            let i = w.virt;
            if let Some(r) = w.pads[i].as_mut() {
                r.state = *s;
                r.packet += 1;
            }
        }
        Ok(())
    }
    fn rumble(&mut self) -> Option<(f64, f64)> {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        (!w.asked.is_empty()).then(|| w.asked.remove(0))
    }
    fn disconnect(&mut self) {
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if w.plugged {
            w.plugged = false;
            w.plugged_at = None;
            let v = w.virt;
            w.pads[v] = None;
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
        virt: 1,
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

/// Problème signalé sur un PC : l'index du pilote et l'emplacement Windows arrivent en retard.
#[test]
fn emplacement_attribue_en_retard() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        (w.hide_slot, w.appear_ms) = (true, 3000);
    }
    e.set_mode(Mode::Output).unwrap();
    assert_eq!(frame(&e).virtual_slot, Some(1));
    // L'attente n'est pas prise pour une veille.
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(e.mode(), Mode::Output);
    let a = e.activation().unwrap();
    assert!(a.elapsed_ms >= 2900 && a.found == Some(1) && a.error.is_none());
    assert_eq!(a.driver[0].1, "user index out of range");
}

/// Après un essai manqué, l'emplacement précédent peut rester occupé : rien de « nouveau » n'apparaît.
#[test]
fn emplacement_deja_occupe_reconnu_par_signature() {
    let (w, e) = setup(
        [pad(0.1, 0.0, 1), pad(0.0, 0.0, 7), pad(0.0, 0.0, 3), None],
        "native",
    );
    w.lock().unwrap().hide_slot = true;
    e.set_mode(Mode::Output).unwrap();
    let a = e.activation().unwrap();
    assert_eq!((a.found, a.found_by), (Some(1), Some("signature")));
    let w = w.lock().unwrap();
    // Jamais plus de 1 %, aucun bouton, et retour au neutre avant le premier état réel.
    let first = w
        .sent
        .iter()
        .position(|s| s.buttons != 0)
        .unwrap_or(w.sent.len());
    assert!(first >= 3 && w.sent[..first].iter().all(|s| s.left.x < 0.01));
    assert_eq!(w.sent[first - 1], PadState::default());
}

#[test]
fn pilote_qui_designe_la_manette_lue_n_est_pas_cru() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    w.lock().unwrap().lie = Some(0);
    e.set_mode(Mode::Output).unwrap();
    let a = e.activation().unwrap();
    assert_eq!((a.found, a.found_by), (Some(1), Some("signature")));
}

/// Une manette branchée pendant l'attente occupe elle aussi un emplacement nouveau.
#[test]
fn autre_manette_branchee_pendant_l_activation() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        (w.hide_slot, w.appear_ms, w.intruder) = (true, 1500, true);
    }
    e.set_mode(Mode::Output).unwrap();
    let a = e.activation().unwrap();
    assert!(a.after[2]);
    assert_eq!((a.found, a.found_by), (Some(1), Some("signature")));
}

#[test]
fn place_de_la_manette_prise_refusee_et_expliquee() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        w.steals = true;
    }
    assert!(e
        .set_mode(Mode::Output)
        .unwrap_err()
        .contains("la place de la vôtre"));
    assert_ne!(e.mode(), Mode::Output);
    let w = w.lock().unwrap();
    assert!(!w.plugged && *w.sent.last().unwrap() == PadState::default());
}

#[test]
fn arret_d_urgence_pendant_la_recherche() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        (w.hide_slot, w.late) = (true, true);
    }
    let stop = e.emergency_handle();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(900));
        stop();
    });
    let start = Instant::now();
    assert!(e.set_mode(Mode::Output).unwrap_err().contains("urgence"));
    assert!(start.elapsed() < Duration::from_secs(2));
    t.join().unwrap();
    let w = w.lock().unwrap();
    assert!(!w.plugged && *w.sent.last().unwrap() == PadState::default());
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
        .any(|n| n.text.contains("Arrêt d’urgence") && !n.stopped)); // demandé, donc rien à expliquer
}

/// Cacher la vraie manette : un refus ne crée rien, une réponse lente ne passe pas pour une veille.
#[test]
fn preparation_refusee_ou_lente() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    let marks = Arc::new(Mutex::new(Vec::new()));
    let m = marks.clone();
    e.on_output(move |on| m.lock().unwrap().push(on)).unwrap();
    w.lock().unwrap().prepare_error = Some(OutputError::HideBusy);
    assert!(e.set_mode(Mode::Output).unwrap_err().contains("HidHide"));
    assert_eq!(e.mode(), Mode::Analysis);
    assert_eq!(w.lock().unwrap().connects, 0);
    assert_eq!(*marks.lock().unwrap(), [true, false]);
    {
        let mut w = w.lock().unwrap();
        (w.prepare_error, w.prepare_ms) = (None, 2300);
    }
    e.set_mode(Mode::Output).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(e.mode(), Mode::Output);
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
    until("raison gardée", || e.notices(0).iter().any(|n| n.stopped));
    let cut = e.last_cut().unwrap();
    assert!(cut.reason.contains("lecture seule"));
    assert_eq!(cut.detail.as_deref(), Some("erreur du pilote"));
}

#[test]
fn refus_passager_renvoye_sans_couper_la_sortie() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    let last = || w.lock().unwrap().sent.last().copied();
    {
        let mut w = w.lock().unwrap();
        (w.busy, w.pads[0]) = (30, pad(0.4, 0.0, 2));
    }
    until("état renvoyé", || {
        last().is_some_and(|s| (s.left.x - 0.4).abs() < 1e-3)
    });
    // Manette perdue au même instant : le neutre finit par passer, rien ne reste enfoncé en jeu.
    {
        let mut w = w.lock().unwrap();
        (w.busy, w.pads[0]) = (30, None);
    }
    until("neutre renvoyé", || last() == Some(PadState::default()));
    assert_eq!(e.mode(), Mode::Output);
    assert!(w.lock().unwrap().plugged);
    // Un refus qui dure est une panne.
    {
        let mut w = w.lock().unwrap();
        w.pads[0] = pad(0.1, 0.0, 3);
    }
    until("manette retrouvée", || {
        last().is_some_and(|s| s.left.x > 0.05)
    });
    {
        let mut w = w.lock().unwrap();
        (w.busy, w.pads[0]) = (u32::MAX, pad(0.7, 0.0, 4));
    }
    until("repli", || e.mode() == Mode::Analysis);
    assert!(!w.lock().unwrap().plugged);
    // Notée juste après le changement de mode.
    until("raison gardée", || e.last_cut().is_some());
}

#[test]
fn refus_passager_pendant_la_recherche_de_la_manette_virtuelle() {
    let (w, e) = setup([pad(0.1, 0.0, 1), None, None, None], "native");
    {
        let mut w = w.lock().unwrap();
        (w.hide_slot, w.appear_ms, w.busy) = (true, 1000, 10);
    }
    e.set_mode(Mode::Output).unwrap();
    let a = e.activation().unwrap();
    assert_eq!((a.found, a.found_by), (Some(1), Some("signature")));
    assert!(a.error.is_none() && w.lock().unwrap().refused);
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
    // En analyse, rien n'est transformé : aucune durée de calcul à annoncer.
    assert!(s.reads > 10 && s.compute_us.is_none() && s.send_us.is_none());
    e.set_mode(Mode::Preview).unwrap();
    until("calcul", || e.stats().compute_us.is_some());
    e.reset_stats();
    assert_eq!(e.stats().missed, 0);
}

#[test]
fn batterie_de_la_manette_lue_seulement() {
    let (w, e) = setup([None, None, None, None], "native");
    w.lock().unwrap().battery = Some(1);
    assert_eq!(e.battery().unwrap(), None, "aucune manette");
    w.lock().unwrap().pads[0] = pad(0.0, 0.0, 1);
    until("connexion", || frame(&e).connected);
    assert_eq!(e.battery().unwrap(), Some(1));
    e.set_mode(Mode::Simulation).unwrap();
    assert_eq!(e.battery().unwrap(), None, "simulation");
}

#[test]
fn appuis_comptes_sans_la_coupure() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    let set = |held: u16, n: u32| {
        let mut r = pad(0.0, 0.0, n).unwrap();
        r.state.buttons = held;
        w.lock().unwrap().pads[0] = Some(r);
        until("état lu", || frame(&e).raw.buttons == held);
    };
    until("connexion", || frame(&e).connected);
    set(0, 2);
    assert_eq!(e.presses()[0].count, 0, "déjà enfoncé au branchement");
    set(button::A, 3);
    set(0, 4);
    set(button::A, 5);
    let a = e.presses()[0];
    assert_eq!(a.count, 2);
    assert!(a.shortest_ms.is_some_and(|ms| ms > 0.0));
    // Débranchée enfoncée, revenue enfoncée : rien de nouveau n'a été appuyé.
    w.lock().unwrap().pads[0] = None;
    until("perte", || !frame(&e).connected);
    w.lock().unwrap().pads[0] = pad(0.0, 0.0, 9);
    until("retour", || frame(&e).raw.buttons == button::A);
    assert!(e.presses()[0].count <= 2);
    e.reset_presses();
    assert!(e.presses().iter().all(|k| k.count == 0));
}

#[test]
fn mesures_sans_attente_ni_geste_de_l_autre_stick() {
    let (w, e) = setup([None, None, None, None], "native");
    std::thread::sleep(Duration::from_millis(30));
    w.lock().unwrap().pads[0] = pad(1.0, 0.0, 1);
    until("connexion", || frame(&e).connected);
    until("lectures", || e.stats().reads > 20);
    // L'attente de la manette dure 50 ms par tour : elle ne compte pas comme un intervalle.
    let s = e.stats();
    assert_eq!(s.loop_us.unwrap().count as u64, s.reads - 1);
    // Seul le stick gauche bouge : la densité du droit ne compte que sa première position.
    for i in 0..10u32 {
        w.lock().unwrap().pads[0] = pad(f64::from(i) * 0.05, 0.0, i + 2);
        std::thread::sleep(Duration::from_millis(5));
    }
    let passes = |s| e.density(s).0.iter().sum::<u32>();
    assert!(passes(Side::Left) >= 5);
    assert_eq!(passes(Side::Right), 1);
    // Enregistrer un paramètre renvoie la même cadence : rien ne s'efface. Une autre cadence repart de zéro.
    let reads = e.stats().reads;
    e.set_rate(1000).unwrap();
    std::thread::sleep(Duration::from_millis(30));
    assert!(e.stats().reads > reads);
    e.set_rate(500).unwrap();
    until("statistiques reparties", || e.stats().reads < reads);
    // Débranchée : le tracé s'interrompt, la dernière valeur n'est pas prolongée.
    let since = frame(&e).seq;
    w.lock().unwrap().pads[0] = None;
    until("déconnexion", || !frame(&e).connected);
    let f = e.frame(Side::Left, since, 2000);
    assert!(f.trail.last().unwrap()[1].is_nan());
    // Revenue, puis beaucoup de points : la rupture survit à l'allègement.
    w.lock().unwrap().pads[0] = pad(0.0, 0.0, 50);
    until("reconnexion", || frame(&e).connected);
    for i in 0..60u32 {
        w.lock().unwrap().pads[0] = pad(f64::from(i) * 0.01, 0.0, i + 51);
        std::thread::sleep(Duration::from_millis(3));
    }
    let f = e.frame(Side::Left, since, 5);
    assert!(f.trail.iter().any(|p| p[1].is_nan()));
    // Simulation : aucun paquet XInput, donc aucune cadence de manette.
    e.set_mode(Mode::Simulation).unwrap();
    e.reset_stats();
    until("simulation", || e.stats().reads > 20);
    let s = e.stats();
    assert!(s.packet_us.is_none() && s.new_packets == 0);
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
    for s in [Step::Cardinals, Step::Diagonals] {
        e.calib_step(Side::Left, s);
        for i in 0..16u32 {
            let (s, c) = (f64::from(i) * std::f64::consts::FRAC_PI_4).sin_cos();
            w.lock().unwrap().pads[0] = pad(c, s, i + 100);
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    e.calib_step(Side::Left, Step::Release);
    assert!(frame(&e).recording);
    // Étape relâchement arrêtée aussitôt : refusée, pas « erreur de retour 0 % ».
    e.stop_recording();
    assert!(!frame(&e).recording);
    assert!(e
        .calib_report(&StickConfig::default())
        .unwrap_err()
        .contains("relâchement"));
    w.lock().unwrap().pads[0] = pad(0.02, 0.0, 200);
    until("retour au centre", || frame(&e).raw.left.x == 0.02);
    w.lock().unwrap().pads[0] = pad(1.0, 0.0, 201);
    until("poussée", || frame(&e).raw.left.x == 1.0);
    e.calib_step(Side::Left, Step::Release);
    until("poussée lue", || frame(&e).recorded > 20);
    w.lock().unwrap().pads[0] = pad(0.02, 0.0, 202);
    until("relâchement", || frame(&e).recorded > 300);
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

fn rumble(w: &W, low: f64) {
    w.lock().unwrap().asked.push((low, 0.0));
}
fn last_rumble(w: &W) -> Option<(u32, f64)> {
    w.lock().unwrap().vibration.last().copied()
}

#[test]
fn vibrations_du_jeu_renvoyees_puis_arretees_avec_la_sortie() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    for stop in [0, 1, 2] {
        e.set_mode(Mode::Output).unwrap();
        // Rapprochées : la dernière demande l'emporte toujours.
        rumble(&w, 0.3);
        rumble(&w, 0.8);
        until("vibration", || last_rumble(&w) == Some((0, 0.8)));
        rumble(&w, 0.2);
        until("changement", || last_rumble(&w) == Some((0, 0.2)));
        match stop {
            0 => e.set_mode(Mode::Analysis).unwrap(),
            1 => e.emergency_stop(),
            _ => w.lock().unwrap().send_error = true,
        }
        if stop == 2 {
            w.lock().unwrap().pads[0] = pad(0.5, 0.0, 2);
        }
        until("arrêt", || last_rumble(&w) == Some((0, 0.0)));
        until("sortie coupée", || frame(&e).mode == Mode::Analysis);
    }
    let w = w.lock().unwrap();
    assert!(
        w.vibration.iter().all(|v| v.0 == 0),
        "jamais vers la virtuelle"
    );
}

#[test]
fn vibrations_du_jeu_coupees_par_le_reglage() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    rumble(&w, 0.6);
    until("vibration", || last_rumble(&w) == Some((0, 0.6)));
    e.set_rumble(false).unwrap();
    until("coupure", || last_rumble(&w) == Some((0, 0.0)));
    let n = w.lock().unwrap().vibration.len();
    rumble(&w, 0.9);
    until("demande lue", || w.lock().unwrap().asked.is_empty());
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(w.lock().unwrap().vibration.len(), n);
    e.set_rumble(true).unwrap();
    until("retour", || last_rumble(&w) == Some((0, 0.9)));
}

#[test]
fn vibration_de_vector_puis_celle_du_jeu_reprend() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    rumble(&w, 0.6);
    until("vibration", || last_rumble(&w) == Some((0, 0.6)));
    assert!(e.vibrate(0.5, 0.5, 60).unwrap());
    until("reprise", || {
        w.lock()
            .unwrap()
            .vibration
            .ends_with(&[(0, 0.5), (0, 0.0), (0, 0.6)])
    });
}

#[test]
fn manette_perdue_la_derniere_demande_est_renvoyee_au_retour() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    rumble(&w, 0.6);
    until("vibration", || last_rumble(&w) == Some((0, 0.6)));
    let gone = |now: f64| {
        w.lock().unwrap().pads[0] = None;
        until("perte", || !frame(&e).connected);
        rumble(&w, now);
        until("demande lue", || w.lock().unwrap().asked.is_empty());
        w.lock().unwrap().vibration.clear();
        w.lock().unwrap().pads[0] = pad(0.0, 0.0, 5);
        until("retour", || last_rumble(&w) == Some((0, now)));
    };
    gone(0.6);
    // Le jeu s'est tu pendant la coupure : la manette, elle, vibre peut-être encore.
    gone(0.0);
}

#[test]
fn vibration_refusee_par_windows_reessayee() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    rumble(&w, 0.6);
    until("vibration", || last_rumble(&w) == Some((0, 0.6)));
    w.lock().unwrap().deaf = true;
    rumble(&w, 0.0);
    std::thread::sleep(Duration::from_millis(60));
    w.lock().unwrap().deaf = false;
    until("arrêt", || last_rumble(&w) == Some((0, 0.0)));
}

#[test]
fn erreur_interne_la_vibration_cesse() {
    let (w, e) = setup([pad(0.0, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    rumble(&w, 0.6);
    until("vibration", || last_rumble(&w) == Some((0, 0.6)));
    w.lock().unwrap().panic = true;
    until("arrêt", || {
        w.lock().unwrap_or_else(|e| e.into_inner()).vibration.last() == Some(&(0, 0.0))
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
    let a = e.activation().unwrap();
    assert!(a.found.is_none() && a.error.unwrap().contains("introuvable"));
    assert_eq!(a.after, [true, false, false, false]);
    // Un échec lent n'est pas une veille : la manette reste lue.
    std::thread::sleep(Duration::from_millis(50));
    assert!(!e.notices(0).iter().any(|n| n.text.contains("interruption")));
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
    let t = std::time::Instant::now();
    until("reprise", || frame(&e).slot == Some(0));
    // Bien avant la recherche complète, qui n'a lieu qu'une fois par seconde.
    assert!(t.elapsed() < Duration::from_millis(800));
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
    assert!(!frame(&e).connected && frame(&e).halted);
    // Le diagnostic doit rester possible : sans attente, et avec la raison.
    assert!(e.slots().is_err());
    assert!(e.last_cut().unwrap().reason.contains("erreur interne"));
}

/// La mise au neutre échoue elle aussi : la manette virtuelle est retirée quand même, et l'arrêt se voit.
#[test]
fn panique_de_la_sortie_elle_meme() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    {
        let mut w = w.lock().unwrap();
        w.send_panic = true;
        w.pads[0] = pad(0.4, 0.0, 2);
    }
    until("arrêt visible", || frame(&e).halted);
    assert_eq!(e.mode(), Mode::Analysis);
    assert!(frame(&e).virtual_slot.is_none());
    assert!(!w.lock().unwrap_or_else(|e| e.into_inner()).plugged);
    until("raison", || e.last_cut().is_some());
}

/// Sans sortie active, aucune coupure de la sortie n'est inventée.
#[test]
fn panique_en_lecture_seule() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    until("lecture", || frame(&e).connected);
    w.lock().unwrap().panic = true;
    until("message", || {
        e.notices(0)
            .iter()
            .any(|n| n.text.contains("erreur interne") && !n.stopped)
    });
    assert!(frame(&e).halted && e.last_cut().is_none());
}

#[test]
fn manette_eteinte_pendant_une_veille_n_est_plus_affichee() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    until("connexion", || frame(&e).connected);
    w.lock().unwrap().sleep = true;
    until("reprise", || {
        e.notices(0).iter().any(|n| n.text.contains("interruption"))
    });
    std::thread::sleep(Duration::from_millis(100));
    let f = frame(&e);
    assert!(!f.connected && f.slot.is_none() && f.raw == PadState::default());
}

/// Sortie neutralisée, manette virtuelle retirée, raison gardée, et rien ne repart tout seul.
fn cut(w: &W, e: &Engine, why: &str) {
    until("coupure", || e.mode() == Mode::Analysis);
    until("raison", || {
        e.notices(0)
            .iter()
            .any(|n| n.stopped && n.text.contains(why))
    });
    w.lock().unwrap().pads[0] = pad(0.9, 0.0, 99);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(e.mode(), Mode::Analysis);
    let w = w.lock().unwrap();
    assert!(!w.plugged && w.connects == 1);
    assert_eq!(*w.sent.last().unwrap(), PadState::default());
}

#[test]
fn veille_avec_la_sortie_active() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.left.x > 0.5)
    });
    w.lock().unwrap().sleep = true;
    cut(&w, &e, "après une veille");
}

/// La boucle ne tournait pas pendant la veille : sa durée n'est pas un intervalle entre deux lectures.
#[test]
fn duree_d_une_veille_absente_des_mesures() {
    let (w, e) = setup([None; 4], "native");
    e.set_mode(Mode::Simulation).unwrap();
    w.lock().unwrap().sleep = true;
    let _ = e.slots();
    until("reprise", || {
        e.notices(0).iter().any(|n| n.text.contains("interruption"))
    });
    std::thread::sleep(Duration::from_millis(50));
    let s = e.stats();
    assert!(s.elapsed_s < 2.0, "{}", s.elapsed_s);
    let loops = s.loop_us.unwrap();
    assert!(loops.count > 10 && loops.max < 2e6, "{}", loops.max);
}

#[test]
fn session_quittee_la_sortie_s_arrete() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    // Sans sortie active, rien à couper ni à dire.
    e.session_away();
    std::thread::sleep(Duration::from_millis(50));
    assert!(e.notices(0).iter().all(|n| !n.stopped));
    e.set_mode(Mode::Output).unwrap();
    until("envoi", || {
        w.lock()
            .unwrap()
            .sent
            .last()
            .is_some_and(|s| s.left.x > 0.5)
    });
    e.session_away();
    cut(&w, &e, "session Windows");
    // La raison survit à des heures de manette qui s'éteint et se rallume.
    for i in 0..12 {
        w.lock().unwrap().pads[0] = None;
        std::thread::sleep(Duration::from_millis(260));
        w.lock().unwrap().pads[0] = pad(0.9, 0.0, 100 + i);
        until("retour", || frame(&e).connected);
    }
    assert!(e.notices(0).iter().any(|n| n.stopped));
}

#[test]
fn activation_trop_longue_refusee_avec_la_vraie_raison() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    w.lock().unwrap().connect_ms = 2300;
    let why = e.set_mode(Mode::Output).unwrap_err();
    assert!(why.contains("trop longue"), "{why}");
    std::thread::sleep(Duration::from_millis(100));
    assert!(!w.lock().unwrap().plugged && e.mode() == Mode::Analysis);
    assert!(e.notices(0).iter().all(|n| !n.stopped));
}

#[test]
fn manette_qui_clignote_ne_noie_pas_les_messages() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    until("connexion", || frame(&e).connected);
    let mut slow = 0;
    for i in 0..15 {
        let t = std::time::Instant::now();
        w.lock().unwrap().pads[0] = None;
        until("coupure", || !frame(&e).connected);
        w.lock().unwrap().pads[0] = pad(0.9, 0.0, 2 + i);
        until("reprise", || frame(&e).connected);
        // Machine chargée : cette coupure a pu durer assez pour être annoncée comme une vraie perte.
        slow += usize::from(t.elapsed() > Duration::from_millis(150));
    }
    let n = e.notices(0);
    let brief = n
        .iter()
        .filter(|n| n.text.contains("Coupure brève"))
        .count();
    let lost = n.iter().filter(|n| n.text.contains("déconnectée")).count();
    assert!(brief <= 1 && lost <= slow, "{n:?}");
    // Une vraie perte reste annoncée.
    w.lock().unwrap().pads[0] = None;
    until("annonce", || {
        e.notices(0).last().unwrap().text.contains("déconnectée")
    });
}

#[test]
fn inventaire_garde_un_moment_sortie_active() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, None], "native");
    let count = || w.lock().unwrap().infos;
    e.slots().unwrap();
    e.slots().unwrap();
    assert_eq!(count(), 8);
    e.set_mode(Mode::Output).unwrap();
    let first = e.slots().unwrap().len();
    assert_eq!(e.slots().unwrap().len(), first);
    assert_eq!(count(), 12);
    // Manette perdue : l'inventaire est refait, même sortie active.
    w.lock().unwrap().pads[0] = None;
    until("perte", || !frame(&e).connected);
    assert_eq!(e.slots().unwrap().len(), first - 1);
    assert_eq!(count(), 16);
    e.set_mode(Mode::Analysis).unwrap();
    e.slots().unwrap();
    assert_eq!(count(), 20);
}

#[test]
fn autre_manette_ecartee_est_signalee_puis_reprise_si_rebranchee() {
    let (w, e) = setup([pad(0.9, 0.0, 1), None, None, pad(0.2, 0.0, 1)], "native");
    e.set_mode(Mode::Output).unwrap();
    until("lecture", || frame(&e).slot == Some(0));
    assert_eq!(frame(&e).aside, None);
    w.lock().unwrap().pads[0] = None;
    until("manette écartée", || frame(&e).aside == Some(3));
    assert!(!frame(&e).connected);
    // Débranchée : plus rien à proposer. Rebranchée : c'est un choix, elle est reprise.
    w.lock().unwrap().pads[3] = None;
    until("plus rien", || frame(&e).aside.is_none());
    w.lock().unwrap().pads[3] = pad(0.2, 0.0, 2);
    until("reprise", || frame(&e).slot == Some(3));
    assert_eq!(frame(&e).aside, None);
}
