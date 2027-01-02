//! Boucle de traitement, indépendante de l'affichage.
//!
//! Un fil dédié lit, transforme et transmet. L'interface consulte le dernier état publié :
//! le verrou partagé est court, et pris après l'envoi.
use crate::io::{Input, Output, OutputError, Reading, SlotInfo, SLOTS};
use crate::win::{raise_thread_priority, Ticker};
use serde::{Deserialize, Serialize};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use vector_core::calib::{self, Recorder, Step};
use vector_core::measure::{self, Timed, MAX_CAPTURE};
use vector_core::pipeline::{PadPipeline, PadTrace};
use vector_core::presses::{Press, Presses};
use vector_core::sim::{self, Signal};
use vector_core::stats::{Ring, Summary};
use vector_core::{PadState, Profile, StickConfig, Vec2};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Analysis,
    Preview,
    Output,
    Simulation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Left,
    Right,
}
impl Side {
    fn of(self, s: &PadState) -> Vec2 {
        match self {
            Side::Left => s.left,
            Side::Right => s.right,
        }
    }
}

pub const RATES: [u32; 4] = [250, 500, 1000, 2000];
/// Environ 8 s à 1 000 Hz.
const TRAIL: usize = 8192;
const TIMINGS: usize = 8192;
/// Côté de la grille de densité.
pub const GRID: usize = 64;
const SCAN_EVERY: Duration = Duration::from_millis(1000);
/// Un état refusé est renvoyé à chaque tour. Au-delà de cette durée, c'est une panne.
const BUSY_FOR: Duration = Duration::from_millis(500);
/// Après une lecture manquée, la même manette est réessayée à ce rythme, pendant ce temps.
const RETRY_EVERY: Duration = Duration::from_millis(4);
const RETRY_FOR: Duration = Duration::from_secs(2);
/// En deçà, la coupure est brève : un seul message par période, pour ne pas chasser les autres.
const BRIEF: Duration = Duration::from_millis(200);
const BRIEF_EVERY: Duration = Duration::from_secs(10);
/// Durée de l'inventaire des emplacements, sortie active et manette toujours là.
const SLOTS_FOR: Duration = Duration::from_secs(5);
const OBSERVE_EVERY: Duration = Duration::from_millis(8);
/// Au-delà, on considère que le système sort de veille ou a été suspendu.
const RESUME_GAP: Duration = Duration::from_secs(2);
/// Temps laissé à Windows pour attribuer un emplacement à la manette virtuelle, sous le délai de `ask`.
const FIND_FOR: Duration = Duration::from_secs(5);
/// Au-delà, la manette virtuelle est cherchée par sa signature : moins de 1 % de course, sous la zone
/// morte habituelle des jeux.
const SIGN_AFTER: Duration = Duration::from_millis(400);
const SIGNATURE: [f64; 2] = [0.004, 0.008];
const SIGN_EVERY: Duration = Duration::from_millis(60);
/// Alternances consécutives exigées : un stick qui tremble ne peut pas les imiter.
const SIGN_TIMES: u32 = 4;

#[derive(Clone, Copy, Debug)]
struct TrailPoint {
    t: f64,
    left: [f32; 4],
    right: [f32; 4],
}

#[derive(Clone, Debug, Serialize)]
pub struct Notice {
    pub id: u64,
    pub level: &'static str,
    pub text: String,
    /// La sortie vient d'être coupée pour cette raison, sans que la personne l'ait demandé.
    pub stopped: bool,
}

/// Déroulé de la dernière activation de la sortie, pour comprendre un échec à distance.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Activation {
    /// Emplacement de la manette lue, puis emplacements occupés avant et après la création.
    pub input: Option<u32>,
    pub before: [bool; SLOTS as usize],
    pub after: [bool; SLOTS as usize],
    /// Réponses successives du pilote, notées à chaque changement, en millisecondes.
    pub driver: Vec<(u64, String)>,
    pub found: Option<u32>,
    pub found_by: Option<&'static str>,
    /// Durée de la création par le pilote, puis de la recherche de l'emplacement.
    pub connect_ms: u64,
    pub elapsed_ms: u64,
    pub error: Option<String>,
}

/// Dernière coupure de la sortie que la personne n'a pas demandée.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cut {
    pub reason: String,
    /// Erreur d'origine du pilote ou de Windows, quand il y en a une.
    pub detail: Option<String>,
    pub seconds_ago: u64,
}

struct Live {
    mode: Mode,
    slot: Option<u32>,
    virtual_slot: Option<u32>,
    aside: Option<u32>,
    connected: bool,
    raw: PadState,
    trace: PadTrace,
    observed: Option<PadState>,
    trail: Ring<TrailPoint>,
    density: Box<[[u32; GRID * GRID]; 4]>,
    presses: Presses,
    loops: Ring<f64>,
    packets: Ring<f64>,
    compute: Ring<f64>,
    send: Ring<f64>,
    reads: u64,
    missed: u64,
    overruns: u64,
    since: Instant,
    /// Horloge du moteur au dernier tour, même origine que la trajectoire.
    t: f64,
    notices: Vec<Notice>,
    notice_id: u64,
    recorder: Recorder,
    capture: Vec<Timed>,
    recording: Option<Recording>,
    activation: Option<Activation>,
    cut: Option<(Instant, Cut)>,
    /// Le fil du moteur s'est terminé sur une erreur interne : rien ne sera plus lu.
    halted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Recording {
    Calib(Side, Step),
    Measure(Side),
}

impl Live {
    fn notice(&mut self, level: &'static str, text: impl Into<String>) {
        self.push_notice(level, text, false);
    }
    fn push_notice(&mut self, level: &'static str, text: impl Into<String>, stopped: bool) {
        self.notice_id += 1;
        if self.notices.len() >= 20 {
            // La raison d'une coupure de la sortie part en dernier : elle doit encore se lire au retour.
            let old = self.notices.iter().position(|n| !n.stopped).unwrap_or(0);
            self.notices.remove(old);
        }
        self.notices.push(Notice {
            id: self.notice_id,
            level,
            text: text.into(),
            stopped,
        });
    }
    fn clear_stats(&mut self) {
        self.trail.clear();
        for d in self.density.iter_mut() {
            d.fill(0);
        }
        self.presses.clear();
        self.clear_timing();
    }
    /// Nouvelle manette ou nouvelle cadence : mélangées aux anciennes, les durées ne décriraient ni l'une ni l'autre.
    fn clear_timing(&mut self) {
        self.loops.clear();
        self.packets.clear();
        self.compute.clear();
        self.send.clear();
        (self.reads, self.missed, self.overruns) = (0, 0, 0);
        self.since = Instant::now();
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub seq: u64,
    pub t: f64,
    pub mode: Mode,
    pub connected: bool,
    pub slot: Option<u32>,
    pub virtual_slot: Option<u32>,
    /// Autre manette déjà là quand la lue a disparu, sortie active : elle n'est pas reprise d'office.
    pub aside: Option<u32>,
    pub raw: PadState,
    pub trace: PadTrace,
    pub observed: Option<PadState>,
    /// [t, entrée x, entrée y, sortie x, sortie y], du plus ancien au plus récent.
    pub trail: Vec<[f64; 5]>,
    /// Points omis par décimation d'affichage (les statistiques les conservent tous).
    pub skipped: usize,
    pub recorded: usize,
    /// Faux dès que le moteur a coupé l'enregistrement, quelle qu'en soit la cause.
    pub recording: bool,
    pub notice_id: u64,
    pub halted: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStats {
    pub elapsed_s: f64,
    pub reads: u64,
    pub new_packets: u64,
    pub missed: u64,
    pub overruns: u64,
    pub loop_us: Option<Summary>,
    pub packet_us: Option<Summary>,
    pub compute_us: Option<Summary>,
    pub send_us: Option<Summary>,
}

const STILL: (f64, f64) = (0.0, 0.0);
/// Écart minimal entre deux ordres de vibration : chacun passe par le fil qui lit la manette.
const RUMBLE_EVERY: Duration = Duration::from_millis(20);
/// Après un refus de Windows.
const RUMBLE_RETRY: Duration = Duration::from_millis(500);

enum Cmd {
    Mode(Mode, Sender<Result<(), String>>),
    Profile(Box<Profile>),
    Slot(Option<u32>),
    Signal(Signal, u64),
    Rate(u32),
    Vibrate(f64, f64, Duration, Sender<bool>),
    Rumble(bool),
    Slots(Sender<Vec<SlotInfo>>),
    Battery(Sender<Option<u8>>),
    OnOutput(OutputHook),
}

/// Appelé avec `true` avant la création de la manette virtuelle, `false` après son retrait.
pub type OutputHook = Box<dyn Fn(bool) + Send>;

pub struct Engine {
    live: Arc<Mutex<Live>>,
    cmd: Mutex<Sender<Cmd>>,
    stop: Arc<AtomicBool>,
    emergency: Arc<AtomicBool>,
    /// Session Windows quittée des yeux : changement d'utilisateur ou bureau à distance fermé.
    away: Arc<AtomicBool>,
    join: Mutex<Option<std::thread::JoinHandle<()>>>,
}

fn lock(m: &Mutex<Live>) -> MutexGuard<'_, Live> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

const GONE: &str = "Le moteur ne répond pas. Exportez un diagnostic, puis redémarrez VECTOR.";

impl Engine {
    pub fn start(
        input: Box<dyn Input>,
        output: Box<dyn Output>,
        profile: &Profile,
        rate: u32,
    ) -> Self {
        let live = Arc::new(Mutex::new(Live {
            mode: Mode::Analysis,
            slot: None,
            virtual_slot: None,
            aside: None,
            connected: false,
            raw: PadState::default(),
            trace: PadTrace::default(),
            observed: None,
            trail: Ring::new(TRAIL),
            density: Box::new([[0; GRID * GRID]; 4]),
            presses: Presses::default(),
            loops: Ring::new(TIMINGS),
            packets: Ring::new(TIMINGS),
            compute: Ring::new(TIMINGS),
            send: Ring::new(TIMINGS),
            reads: 0,
            missed: 0,
            overruns: 0,
            since: Instant::now(),
            t: 0.0,
            notices: Vec::new(),
            notice_id: 0,
            recorder: Recorder::default(),
            capture: Vec::new(),
            recording: None,
            activation: None,
            cut: None,
            halted: false,
        }));
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let emergency = Arc::new(AtomicBool::new(false));
        let away = Arc::new(AtomicBool::new(false));
        let now = Instant::now();
        let mut w = Worker {
            live: live.clone(),
            rx,
            stop: stop.clone(),
            emergency: emergency.clone(),
            away: away.clone(),
            input,
            output,
            pipe: PadPipeline::new(profile),
            applied: profile.clone(),
            mode: Mode::Analysis,
            preferred: None,
            current: None,
            virtual_slot: None,
            avoid: [false; SLOTS as usize],
            next_scan: now,
            retry: None,
            announce: None,
            slots: None,
            brief_after: now,
            next_observe: now,
            last_packet: None,
            last_packet_at: now,
            last_sent: None,
            busy_since: None,
            last_seen: None,
            fresh: true,
            signal: Signal::Rotation,
            seed: 1,
            sim_start: now,
            sim_index: 0,
            period: period(rate),
            started: now,
            vibrate_until: None,
            rumble: true,
            wanted: STILL,
            applied_rumble: None,
            next_rumble: now,
            slept: false,
            hook: None,
        };
        let join = std::thread::Builder::new()
            .name(crate::arret::ENGINE_THREAD.into())
            .spawn(move || {
                // Une panique ne doit laisser ni manette virtuelle, ni interface croyant la sortie active.
                if catch_unwind(AssertUnwindSafe(|| w.run())).is_err() {
                    let _ = catch_unwind(AssertUnwindSafe(|| w.crashed()));
                }
            })
            .expect("création du fil moteur");
        Self {
            live,
            cmd: Mutex::new(tx),
            stop,
            emergency,
            away,
            join: Mutex::new(Some(join)),
        }
    }

    fn send(&self, c: Cmd) -> Result<(), String> {
        self.cmd
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .send(c)
            .map_err(|_| GONE.into())
    }
    fn ask<T>(&self, f: impl FnOnce(Sender<T>) -> Cmd) -> Result<T, String> {
        let (tx, rx) = channel();
        self.send(f(tx))?;
        rx.recv_timeout(Duration::from_secs(10))
            .map_err(|_| GONE.into())
    }

    pub fn set_mode(&self, m: Mode) -> Result<(), String> {
        let r = self.ask(|tx| Cmd::Mode(m, tx));
        if r.is_err() && m == Mode::Output {
            // Un échec annoncé ne doit jamais être suivi d'une activation tardive.
            self.emergency_stop();
        }
        r?
    }
    pub fn on_output(&self, f: impl Fn(bool) + Send + 'static) -> Result<(), String> {
        self.send(Cmd::OnOutput(Box::new(f)))
    }
    pub fn set_profile(&self, p: &Profile) -> Result<(), String> {
        self.send(Cmd::Profile(Box::new(p.clone())))
    }
    pub fn select_slot(&self, s: Option<u32>) -> Result<(), String> {
        self.send(Cmd::Slot(s.filter(|s| *s < SLOTS)))
    }
    pub fn set_signal(&self, s: Signal, seed: u64) -> Result<(), String> {
        self.send(Cmd::Signal(s, seed))
    }
    pub fn set_rate(&self, hz: u32) -> Result<(), String> {
        self.send(Cmd::Rate(hz))
    }
    pub fn slots(&self) -> Result<Vec<SlotInfo>, String> {
        self.ask(Cmd::Slots)
    }
    /// Charge de la manette lue. N'interroge qu'elle : un emplacement vide peut répondre lentement.
    pub fn battery(&self) -> Result<Option<u8>, String> {
        self.ask(Cmd::Battery)
    }
    pub fn vibrate(&self, low: f64, high: f64, ms: u64) -> Result<bool, String> {
        self.ask(|tx| Cmd::Vibrate(low, high, Duration::from_millis(ms.min(1000)), tx))
    }
    /// Renvoyer ou non à la vraie manette les vibrations demandées par le jeu.
    pub fn set_rumble(&self, on: bool) -> Result<(), String> {
        self.send(Cmd::Rumble(on))
    }
    /// Prend effet au tour de boucle suivant, avant toute autre commande.
    pub fn emergency_stop(&self) {
        self.emergency.store(true, Ordering::Release);
    }
    /// La session n'est plus à l'écran : la sortie s'arrête, car personne ne peut plus la couper.
    pub fn session_away(&self) {
        self.away.store(true, Ordering::Release);
    }
    pub fn emergency_handle(&self) -> impl Fn() + Send + 'static {
        let e = self.emergency.clone();
        move || e.store(true, Ordering::Release)
    }
    pub fn mode(&self) -> Mode {
        lock(&self.live).mode
    }

    pub fn frame(&self, side: Side, since: u64, max: usize) -> Frame {
        let mut trail = Vec::with_capacity(max.min(256)); // avant le verrou, que le fil de lecture attend
        let l = lock(&self.live);
        let total = l.trail.total();
        let since = if since > total { 0 } else { since }; // statistiques remises à zéro
        let n = (total - since).min(l.trail.len() as u64) as usize;
        let step = n.div_ceil(max.clamp(1, 2000)).max(1);
        let points = l
            .trail
            .since(since)
            .enumerate()
            .filter(|(i, p)| (n - 1 - i).is_multiple_of(step) || p.left[0].is_nan())
            .map(|(_, p)| {
                let v = if side == Side::Left { p.left } else { p.right };
                [
                    p.t,
                    f64::from(v[0]),
                    f64::from(v[1]),
                    f64::from(v[2]),
                    f64::from(v[3]),
                ]
            });
        trail.extend(points);
        let recorded = match l.recording {
            Some(Recording::Calib(_, s)) => l.recorder.count(s),
            _ => l.capture.len(),
        };
        Frame {
            seq: total,
            t: l.t,
            mode: l.mode,
            connected: l.connected,
            slot: l.slot,
            virtual_slot: l.virtual_slot,
            aside: l.aside,
            raw: l.raw,
            trace: l.trace,
            observed: l.observed,
            skipped: n - trail.len(),
            trail,
            recorded,
            recording: l.recording.is_some(),
            notice_id: l.notice_id,
            halted: l.halted,
        }
    }

    pub fn notices(&self, after: u64) -> Vec<Notice> {
        lock(&self.live)
            .notices
            .iter()
            .filter(|n| n.id > after)
            .cloned()
            .collect()
    }
    pub fn notify(&self, level: &'static str, text: impl Into<String>) {
        lock(&self.live).notice(level, text);
    }

    /// Grille GRID × GRID, ligne 0 en bas ; entrée puis sortie du stick demandé.
    pub fn density(&self, side: Side) -> (Vec<u32>, Vec<u32>) {
        let l = lock(&self.live);
        let i = if side == Side::Left { 0 } else { 2 };
        (l.density[i].to_vec(), l.density[i + 1].to_vec())
    }

    pub fn stats(&self) -> EngineStats {
        // Copie sous verrou, tri hors verrou : le moteur n'attend pas les statistiques.
        let (mut s, rings) = {
            let l = lock(&self.live);
            (
                EngineStats {
                    elapsed_s: l.since.elapsed().as_secs_f64(),
                    reads: l.reads,
                    new_packets: l.packets.total(),
                    missed: l.missed,
                    overruns: l.overruns,
                    loop_us: None,
                    packet_us: None,
                    compute_us: None,
                    send_us: None,
                },
                [
                    l.loops.clone(),
                    l.packets.clone(),
                    l.compute.clone(),
                    l.send.clone(),
                ],
            )
        };
        [s.loop_us, s.packet_us, s.compute_us, s.send_us] = rings.map(|r| Summary::of(r.iter()));
        s
    }
    /// Dernière tentative d'activation de la sortie, réussie ou non.
    pub fn activation(&self) -> Option<Activation> {
        lock(&self.live).activation.clone()
    }
    pub fn last_cut(&self) -> Option<Cut> {
        lock(&self.live).cut.as_ref().map(|(at, c)| Cut {
            seconds_ago: at.elapsed().as_secs(),
            ..c.clone()
        })
    }
    /// Appuis des boutons physiques, dans l'ordre de `button::ALL`.
    pub fn presses(&self) -> [Press; 14] {
        lock(&self.live).presses.keys()
    }
    pub fn reset_presses(&self) {
        lock(&self.live).presses.clear();
    }
    pub fn reset_stats(&self) {
        lock(&self.live).clear_stats();
    }

    pub fn calib_begin(&self) {
        let mut l = lock(&self.live);
        l.recorder = Recorder::default();
        l.recording = None;
    }
    pub fn calib_step(&self, side: Side, step: Step) {
        let mut l = lock(&self.live);
        l.recorder.restart(step);
        l.recording = Some(Recording::Calib(side, step));
    }
    pub fn stop_recording(&self) {
        lock(&self.live).recording = None;
    }
    pub fn calib_report(&self, base: &StickConfig) -> Result<calib::Report, String> {
        let rec = {
            let mut l = lock(&self.live);
            l.recording = None;
            l.recorder.clone() // partage les captures, sans les copier
        };
        calib::analyze(&rec, base)
    }
    pub fn measure_begin(&self, side: Side) {
        let room = Vec::with_capacity(MAX_CAPTURE); // d'avance : aucune allocation pendant la mesure
        let mut l = lock(&self.live);
        l.capture = room;
        l.recording = Some(Recording::Measure(side));
    }
    pub fn measure_end(&self) -> measure::Measures {
        let c = {
            let mut l = lock(&self.live);
            l.recording = None;
            std::mem::take(&mut l.capture)
        };
        measure::analyze(&c)
    }

    /// Arrête proprement : neutre, retrait de la manette virtuelle, fin du fil.
    pub fn shutdown(&self) {
        self.stop.store(true, Ordering::Release);
        if let Some(j) = self.join.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = j.join();
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn period(hz: u32) -> Duration {
    Duration::from_secs_f64(1.0 / f64::from(if RATES.contains(&hz) { hz } else { 1000 }))
}

struct Worker {
    live: Arc<Mutex<Live>>,
    rx: Receiver<Cmd>,
    stop: Arc<AtomicBool>,
    emergency: Arc<AtomicBool>,
    /// Session Windows quittée des yeux : changement d'utilisateur ou bureau à distance fermé.
    away: Arc<AtomicBool>,
    input: Box<dyn Input>,
    output: Box<dyn Output>,
    pipe: PadPipeline,
    /// Profil appliqué : le renvoyer à l'identique ne doit pas remettre les filtres à zéro.
    applied: Profile,
    mode: Mode,
    preferred: Option<u32>,
    current: Option<u32>,
    virtual_slot: Option<u32>,
    /// Emplacements déjà occupés au moment d'une perte en sortie active : jamais repris d'office.
    avoid: [bool; SLOTS as usize],
    next_scan: Instant,
    /// Emplacement perdu à l'instant, et fin des réessais rapides.
    retry: Option<(u32, Instant)>,
    /// Perte pas encore annoncée, et moment de le faire.
    announce: Option<Instant>,
    /// Dernier inventaire, réutilisé quelques secondes quand la sortie est active.
    slots: Option<(Instant, Vec<SlotInfo>)>,
    /// Prochaine coupure brève annoncée.
    brief_after: Instant,
    next_observe: Instant,
    last_packet: Option<u32>,
    last_packet_at: Instant,
    /// Dernier état pris par la manette virtuelle, donc celui qu'elle garde.
    last_sent: Option<PadState>,
    /// Premier refus, tant que l'état voulu n'est pas pris.
    busy_since: Option<Instant>,
    last_seen: Option<(PadState, PadState)>,
    /// Prochaine lecture précédée d'une attente, pas d'un tour de boucle.
    fresh: bool,
    signal: Signal,
    seed: u64,
    sim_start: Instant,
    sim_index: u64,
    period: Duration,
    started: Instant,
    vibrate_until: Option<(u32, Instant)>,
    rumble: bool,
    /// Dernière vibration demandée par le jeu, et celle que la manette lue exécute. None : inconnue, à renvoyer.
    wanted: (f64, f64),
    applied_rumble: Option<(f64, f64)>,
    next_rumble: Instant,
    /// Une veille a pu avoir lieu pendant l'activation en cours.
    slept: bool,
    hook: Option<OutputHook>,
}

impl Worker {
    fn run(&mut self) {
        raise_thread_priority();
        let ticker = Ticker::default();
        let mut previous = Instant::now();
        let mut deadline = previous;
        let mut late = 0u32;
        while !self.stop.load(Ordering::Acquire) {
            if self.emergency.swap(false, Ordering::AcqRel) {
                self.emergency();
            }
            if self.away.swap(false, Ordering::AcqRel) && self.mode == Mode::Output {
                self.release_output();
                self.enter(Mode::Analysis);
                self.say_stopped("warn", "Sortie arrêtée : cette session Windows n’était plus à l’écran. Réactivez-la si besoin.");
            }
            while let Ok(c) = self.rx.try_recv() {
                let activation = matches!(c, Cmd::Mode(Mode::Output, _));
                self.slept = false;
                self.command(c);
                if activation && !self.slept {
                    // Réussie ou non, l'activation a pris du temps : ce n'est pas une veille.
                    previous = Instant::now();
                    self.fresh = true;
                }
            }
            let now = Instant::now();
            let gap = now - previous;
            previous = now;
            if gap > RESUME_GAP {
                if self.mode == Mode::Output {
                    // Windows peut réattribuer les emplacements : ne pas risquer de relire la sortie.
                    self.release_output();
                    self.enter(Mode::Analysis);
                    self.say_stopped(
                        "warn",
                        "Sortie arrêtée après une veille ou une suspension. Réactivez-la si besoin.",
                    );
                }
                self.forget();
                self.next_scan = now;
                {
                    // Les mesures portent sur le temps de marche, pas sur la veille.
                    let mut l = lock(&self.live);
                    l.since = (l.since + gap).min(now);
                }
                self.say(
                    "info",
                    "Reprise après une interruption : filtres réinitialisés.",
                );
            }
            self.tick(now, gap);
            if let Some((slot, t)) = self.vibrate_until {
                if now >= t {
                    self.input.vibrate(slot, 0.0, 0.0);
                    self.vibrate_until = None;
                    self.applied_rumble = None;
                }
            }
            self.follow_rumble(now);
            // Sans manette, 20 réveils par seconde suffisent.
            let period = if self.mode != Mode::Simulation && self.current.is_none() {
                if self.retry.is_some() {
                    RETRY_EVERY
                } else {
                    Duration::from_millis(50)
                }
            } else {
                self.period
            };
            deadline += period;
            let after = Instant::now();
            if deadline <= after {
                deadline = after;
                lock(&self.live).overruns += 1;
                // Trop lent pour la cadence demandée : céder la place, sans tourner à vide.
                late += 1;
                if late.is_multiple_of(20) {
                    ticker.wait(Duration::from_micros(500));
                } else {
                    std::thread::yield_now();
                }
            } else {
                late = 0;
                ticker.wait((deadline - after).min(period));
            }
        }
        if let Some((slot, _)) = self.vibrate_until {
            self.input.vibrate(slot, 0.0, 0.0);
        }
        self.release_output();
    }

    /// Fait suivre les vibrations du jeu. Une vibration de VECTOR en cours passe d'abord.
    fn follow_rumble(&mut self, now: Instant) {
        if self.mode != Mode::Output {
            return;
        }
        self.hear_rumble();
        let v = if self.rumble { self.wanted } else { STILL };
        if self.applied_rumble == Some(v) || self.vibrate_until.is_some() || now < self.next_rumble
        {
            return;
        }
        if let Some(s) = self.current {
            let ok = self.input.vibrate(s, v.0, v.1);
            self.applied_rumble = ok.then_some(v);
            self.next_rumble = now + if ok { RUMBLE_EVERY } else { RUMBLE_RETRY };
        }
    }

    fn hear_rumble(&mut self) {
        // Borné : un jeu bavard ne doit pas retenir la boucle.
        for _ in 0..8 {
            let Some(v) = self.output.rumble() else { break };
            self.wanted = v;
        }
    }

    /// La manette ne doit pas continuer à vibrer une fois abandonnée.
    fn still(&mut self, slot: Option<u32>) {
        let was = self.applied_rumble.take();
        if self.mode == Mode::Output && was != Some(STILL) {
            if let Some(s) = slot {
                self.input.vibrate(s, 0.0, 0.0);
            }
        }
    }

    fn say(&self, level: &'static str, text: impl Into<String>) {
        lock(&self.live).notice(level, text);
    }

    /// Message d'une sortie coupée : l'interface le garde affiché jusqu'à la prochaine activation.
    fn say_stopped(&self, level: &'static str, text: impl Into<String>) {
        self.say_cut(level, text, None);
    }
    fn say_cut(&self, level: &'static str, text: impl Into<String>, detail: Option<String>) {
        let reason = text.into();
        let mut l = lock(&self.live);
        l.push_notice(level, reason.clone(), true);
        let seconds_ago = 0;
        l.cut = Some((
            Instant::now(),
            Cut {
                reason,
                detail,
                seconds_ago,
            },
        ));
    }

    fn crashed(&mut self) {
        let was = self.mode == Mode::Output;
        // L'erreur vient peut-être du pilote : un second échec ne doit ni cacher l'arrêt, ni empêcher le
        // retrait de la manette. Le second passage n'envoie plus rien et la retire seulement.
        for _ in 0..2 {
            if catch_unwind(AssertUnwindSafe(|| self.release_output())).is_ok() {
                break;
            }
        }
        self.current = None;
        self.enter(Mode::Analysis);
        lock(&self.live).halted = true;
        if was {
            self.say_stopped("error", "Le moteur s’est arrêté sur une erreur interne. La sortie est coupée : exportez un diagnostic, puis redémarrez VECTOR.");
        } else {
            self.say("error", "Le moteur s’est arrêté sur une erreur interne. Exportez un diagnostic, puis redémarrez VECTOR.");
        }
    }

    fn emergency(&mut self) {
        let was = self.mode == Mode::Output;
        self.release_output();
        self.enter(Mode::Analysis);
        self.say(
            "warn",
            if was {
                "Arrêt d’urgence : sortie neutralisée et manette virtuelle retirée."
            } else {
                "Arrêt d’urgence : aucune sortie n’était active."
            },
        );
    }

    fn enter(&mut self, m: Mode) {
        self.mode = m;
        (self.retry, self.announce, self.slots) = (None, None, None);
        self.next_observe = Instant::now();
        self.pipe.reset();
        self.last_seen = None;
        self.last_packet = None;
        self.avoid = [false; SLOTS as usize];
        self.sim_start = Instant::now();
        self.sim_index = 0;
        let mut l = lock(&self.live);
        l.mode = m;
        l.slot = self.current;
        l.connected = m == Mode::Simulation || self.current.is_some();
        l.raw = PadState::default();
        l.trace = PadTrace::default();
        l.recording = None;
        l.clear_stats();
    }

    fn release_output(&mut self) {
        self.busy_since = None;
        if self.last_sent.take().is_some() {
            let _ = self.output.send(&PadState::default());
        }
        // Avant le retrait, que le pilote peut faire attendre.
        self.still(self.current);
        self.wanted = STILL;
        self.output.disconnect();
        self.signal_output(false);
        self.virtual_slot = None;
        let mut l = lock(&self.live);
        l.virtual_slot = None;
        l.observed = None;
    }

    fn signal_output(&self, on: bool) {
        if let Some(f) = &self.hook {
            f(on);
        }
    }

    /// Cherche l'emplacement de la manette virtuelle, que Windows peut mettre un instant à attribuer.
    ///
    /// Cas courant : le pilote désigne un emplacement, et Windows vient justement de l'occuper. Au moindre
    /// désaccord, seule une signature fait foi : deux positions minuscules du stick, envoyées en alternance
    /// et relues. Elle démasque une manette physique déplacée, une autre manette branchée au même moment
    /// et un emplacement resté occupé par une manette virtuelle précédente.
    fn find_virtual(&mut self, a: &mut Activation) -> Result<u32, String> {
        let start = Instant::now();
        let mut last = start;
        // Alternances relues sans faute, par emplacement.
        let mut streak = [0u32; SLOTS as usize];
        let mut signed: Option<(usize, Instant)> = None;
        // Position à envoyer, tant que le pilote ne l'a pas prise.
        let mut pending: Option<usize> = None;
        let mut named_input = false;
        let result = loop {
            let now = Instant::now();
            a.elapsed_ms = (now - start).as_millis() as u64;
            if self.emergency.load(Ordering::Acquire) {
                break Err("Arrêt d’urgence pendant l’activation : la sortie reste inactive.");
            }
            if self.stop.load(Ordering::Acquire) {
                break Err("VECTOR se ferme : la sortie reste inactive.");
            }
            if now - last > RESUME_GAP {
                self.slept = true;
                break Err("Activation interrompue par une veille. Réessayez.");
            }
            last = now;
            // Le pilote n'en garde qu'un nombre limité : non lue, la dernière demande se perdrait.
            self.hear_rumble();
            a.after = self.occupied();
            let driver = self.output.slot();
            let said = match &driver {
                Ok(s) => format!("emplacement {}", s + 1),
                Err(e) => e.clone(),
            };
            if a.driver.last().is_none_or(|(_, d)| *d != said) && a.driver.len() < 20 {
                a.driver.push((a.elapsed_ms, said));
            }
            let driver = driver.ok().filter(|s| *s < SLOTS);
            named_input |= driver.is_some() && driver == a.input;
            let driver = driver.filter(|_| !named_input);
            if let Some(s) = driver {
                if a.after[s as usize] && !a.before[s as usize] {
                    a.found_by = Some("pilote et apparition");
                    break Ok(s);
                }
            }
            // Chaque position reste assez longtemps pour être relue, puis est vérifiée juste avant la suivante.
            let due = signed.map_or(now - start >= SIGN_AFTER, |(_, t)| now - t >= SIGN_EVERY);
            if due && pending.is_none() {
                if let Some((k, _)) = signed {
                    for (s, n) in streak.iter_mut().enumerate() {
                        let same = self
                            .input
                            .read(s as u32)
                            .is_some_and(|r| is_signature(r.state, k));
                        *n = if same { *n + 1 } else { 0 };
                    }
                    let mut sure = (0..SLOTS).filter(|&s| streak[s as usize] >= SIGN_TIMES);
                    if let (Some(s), None) = (sure.next(), sure.next()) {
                        if Some(s) != a.input {
                            a.found_by = Some("signature");
                            break Ok(s);
                        }
                        break Err("Windows a donné à la manette virtuelle la place de la vôtre. La sortie reste inactive pour éviter une boucle. Réessayez.");
                    }
                }
                pending = Some(signed.map_or(0, |(k, _)| 1 - k));
            }
            if let Some(k) = pending {
                match self.output.send(&signature(k)) {
                    Ok(()) => (signed, pending) = (Some((k, now)), None),
                    Err(OutputError::Busy) => {}
                    Err(_) => break Err(OutputError::Failed.message()),
                }
            }
            if now - start >= FIND_FOR {
                // Le pilote n'a jamais désigné la manette lue, et Windows ne montre rien à cet emplacement.
                if let Some(s) = driver.filter(|&s| !a.after[s as usize]) {
                    a.found_by = Some("pilote, non visible");
                    break Ok(s);
                }
                break Err("Emplacement de la manette virtuelle introuvable. La sortie reste inactive pour éviter une boucle. Exportez un diagnostic pour le signaler.");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        if let Some((k, _)) = signed {
            match self.output.send(&PadState::default()) {
                Ok(()) => {}
                // Elle garde la signature : le premier état réel la remplacera.
                Err(OutputError::Busy) => self.last_sent = Some(signature(k)),
                Err(_) => return Err(OutputError::Failed.message().into()),
            }
        }
        result.map_err(Into::into)
    }

    fn occupied(&mut self) -> [bool; SLOTS as usize] {
        let mut o = [false; SLOTS as usize];
        for (s, v) in o.iter_mut().enumerate() {
            *v = self.input.read(s as u32).is_some();
        }
        o
    }

    fn set_mode(&mut self, m: Mode) -> Result<(), String> {
        if m == self.mode {
            return Ok(());
        }
        if self.mode == Mode::Output {
            self.release_output();
        }
        if m != Mode::Output {
            self.enter(m);
            return Ok(());
        }
        // Repasser par une détection réelle : la simulation n'est jamais transmise à un jeu.
        if self.current.is_none_or(|s| self.input.read(s).is_none()) {
            self.current = self.scan();
        }
        if self.current.is_none() {
            return Err("Branchez une manette avant d’activer la sortie.".into());
        }
        self.signal_output(true);
        if let Err(e) = self.output.prepare() {
            self.release_output();
            lock(&self.live).activation = Some(Activation {
                input: self.current,
                error: Some(e.message().into()),
                ..Default::default()
            });
            return Err(e.message().into());
        }
        let mut a = Activation {
            input: self.current,
            before: self.occupied(),
            ..Default::default()
        };
        // En cas d'échec, le mode en cours reste inchangé. Sans emplacement sûr, la sortie ne démarre
        // pas : VECTOR pourrait relire sa propre manette.
        let start = Instant::now();
        let connected = self.output.connect();
        a.connect_ms = start.elapsed().as_millis() as u64;
        self.slept = start.elapsed() > RESUME_GAP;
        let found = match connected {
            // La boucle prendrait cette durée pour une veille et couperait une sortie annoncée active.
            Ok(()) if self.slept => {
                Err("Activation trop longue, ou interrompue par une veille. Réessayez.".into())
            }
            Ok(()) => self.find_virtual(&mut a),
            Err(e) => Err(e.message().into()),
        };
        a.found = found.as_ref().ok().copied();
        // Un refus passager ne fait pas d'une activation réussie un échec.
        a.error = found
            .as_ref()
            .err()
            .map(|e| self.output.detail().unwrap_or_else(|| e.clone()));
        lock(&self.live).activation = Some(a);
        let slot = match found {
            Ok(s) => s,
            Err(e) => {
                self.release_output();
                return Err(e);
            }
        };
        self.virtual_slot = Some(slot);
        self.last_sent.get_or_insert_default();
        self.enter(Mode::Output);
        lock(&self.live).virtual_slot = Some(slot);
        Ok(())
    }

    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Mode(m, tx) => {
                let r = self.set_mode(m);
                // Demandeur parti (délai dépassé) : l'échec lui a été annoncé, la sortie ne démarre pas.
                if tx.send(r).is_err() && self.mode == Mode::Output {
                    self.release_output();
                    self.enter(Mode::Analysis);
                }
            }
            Cmd::Profile(p) if *p == self.applied => {}
            Cmd::Profile(p) => {
                self.pipe = PadPipeline::new(&p);
                self.applied = *p;
                self.last_seen = None;
            }
            Cmd::Slot(s) => {
                if s.is_some() && s == self.virtual_slot {
                    self.say(
                        "warn",
                        "Cet emplacement est la sortie de VECTOR : il ne peut pas servir d’entrée.",
                    );
                    return;
                }
                self.preferred = s;
                self.avoid = [false; SLOTS as usize];
                self.next_scan = Instant::now();
                self.forget();
            }
            Cmd::OnOutput(f) => self.hook = Some(f),
            Cmd::Signal(s, seed) => {
                (self.signal, self.seed) = (s, seed);
                self.sim_start = Instant::now();
                self.sim_index = 0;
                self.pipe.reset();
            }
            // Renvoyée à chaque enregistrement des paramètres : inchangée, elle n'efface rien.
            Cmd::Rate(hz) if period(hz) == self.period => {}
            Cmd::Rate(hz) => {
                self.period = period(hz);
                self.fresh = true;
                lock(&self.live).clear_timing();
            }
            Cmd::Vibrate(a, b, d, tx) => {
                let ok = self.current.is_some_and(|s| self.input.vibrate(s, a, b));
                if let (true, Some(s)) = (ok, self.current) {
                    self.vibrate_until = Some((s, Instant::now() + d));
                }
                let _ = tx.send(ok);
            }
            Cmd::Rumble(on) => self.rumble = on,
            Cmd::Battery(tx) => {
                let slot = self.current.filter(|_| self.mode != Mode::Simulation);
                let _ = tx.send(slot.and_then(|s| self.input.battery(s)));
            }
            Cmd::Slots(tx) => {
                // Sortie active : pas d'interrogations rapprochées. Un emplacement vide peut répondre lentement,
                // sur le fil même qui lit la manette.
                let now = Instant::now();
                let known = self
                    .slots
                    .take()
                    .filter(|(t, _)| self.mode == Mode::Output && now - *t < SLOTS_FOR);
                let (t, v) = known.unwrap_or_else(|| {
                    let v = (0..SLOTS).filter_map(|s| self.input.info(s)).collect();
                    (now, v)
                });
                self.slots = Some((t, v.clone()));
                let _ = tx.send(v);
            }
        }
    }

    /// Première manette disponible, jamais la sortie virtuelle de VECTOR.
    fn scan(&mut self) -> Option<u32> {
        let mut found = None;
        for s in 0..SLOTS {
            if Some(s) == self.virtual_slot || self.preferred.is_some_and(|p| p != s) {
                continue;
            }
            if self.input.read(s).is_none() {
                self.avoid[s as usize] = false;
            } else if found.is_none() && !self.avoid[s as usize] {
                found = Some(s);
            }
        }
        let aside = (0..SLOTS).find(|&s| self.avoid[s as usize] && Some(s) != self.virtual_slot);
        lock(&self.live).aside = aside.filter(|_| found.is_none());
        found
    }

    /// Abandonne la manette lue : rien ne reste enfoncé, ni en sortie ni à l'écran.
    fn forget(&mut self) {
        let slot = self.current.take();
        self.retry = None;
        self.announce = None;
        self.slots = None;
        self.last_packet = None;
        self.last_seen = None;
        self.fresh = true;
        self.pipe.reset();
        if self.mode == Mode::Output {
            self.transmit(PadState::default());
        }
        self.still(slot);
        let t = (Instant::now() - self.started).as_secs_f64();
        let mut l = lock(&self.live);
        if l.connected {
            // Rupture du tracé : rien n'a été lu ensuite, la dernière valeur ne doit pas se prolonger.
            l.trail.push(TrailPoint {
                t,
                left: [f32::NAN; 4],
                right: [f32::NAN; 4],
            });
        }
        l.presses.pause();
        l.connected = self.mode == Mode::Simulation;
        l.slot = None;
        l.aside = None;
        l.raw = PadState::default();
        l.trace = PadTrace::default();
        l.recording = None;
    }

    fn lost(&mut self, now: Instant) {
        let slot = self.current;
        self.next_scan = now + SCAN_EVERY;
        self.forget(); // d'abord le neutre : la suite interroge Windows
        self.retry = slot.map(|s| (s, now + RETRY_FOR));
        self.announce = Some(now + BRIEF);
        if self.mode == Mode::Output {
            self.avoid = self.occupied();
            if let Some(s) = slot {
                self.avoid[s as usize] = false; // simple lecture manquée : la même manette revient
            }
        }
    }

    fn acquire(&mut self, now: Instant) -> Option<Reading> {
        if self.mode == Mode::Simulation {
            let i = self.sim_index;
            self.sim_index += 1;
            // Temps discret : la séquence dépend du nombre d'échantillons, pas de l'horloge.
            let t = i as f64 * self.period.as_secs_f64();
            return Some(Reading {
                state: sim::sample(self.signal, self.seed, i, t),
                packet: i as u32,
            });
        }
        if self.current.is_none() {
            self.retry = self.retry.filter(|(_, end)| now < *end);
            let back = self.retry.map(|(s, _)| s);
            self.current = back.filter(|s| self.input.read(*s).is_some());
            if self.current.is_none() {
                if self.announce.is_some_and(|t| now >= t) {
                    self.announce = None;
                    self.say(
                        "warn",
                        "Manette déconnectée : sortie au neutre, recherche en cours.",
                    );
                }
                if now < self.next_scan {
                    return None;
                }
                self.next_scan = now + SCAN_EVERY;
                self.current = self.scan();
            }
            if let Some(s) = self.current {
                self.retry = None;
                self.slots = None;
                self.last_packet_at = now;
                let brief = self.announce.take().is_some();
                let quiet = brief && now < self.brief_after;
                if brief && !quiet {
                    self.brief_after = now + BRIEF_EVERY;
                }
                let mut l = lock(&self.live);
                l.slot = Some(s);
                l.aside = None;
                if !brief {
                    l.presses.clear();
                    l.clear_timing();
                    l.notice(
                        "ok",
                        format!("Manette connectée sur l’emplacement {}.", s + 1),
                    );
                } else if !quiet {
                    l.notice(
                        "warn",
                        "Coupure brève de la manette : entrée mise au neutre, puis reprise.",
                    );
                }
            }
        }
        let r = self.input.read(self.current?);
        if r.is_none() {
            self.lost(now);
        }
        r
    }

    fn transmit(&mut self, s: PadState) -> Option<f64> {
        if self.last_sent == Some(s) {
            self.busy_since = None;
            return None;
        }
        let t = Instant::now();
        match self.output.send(&s) {
            Ok(()) => {
                self.last_sent = Some(s);
                self.busy_since = None;
                Some(t.elapsed().as_secs_f64() * 1e6)
            }
            // Renvoyé au tour suivant, avec la position du moment.
            Err(OutputError::Busy) if t - *self.busy_since.get_or_insert(t) < BUSY_FOR => None,
            Err(e) => {
                let detail = self.output.detail();
                self.release_output();
                self.enter(Mode::Analysis);
                self.say_cut(
                    "error",
                    format!("{} Retour en lecture seule.", e.message()),
                    detail,
                );
                None
            }
        }
    }

    fn tick(&mut self, now: Instant, gap: Duration) {
        let Some(r) = self.acquire(now) else {
            if self.mode == Mode::Output {
                self.transmit(PadState::default()); // sans effet, sauf si le neutre a été refusé
            }
            return;
        };
        let new = self.last_packet != Some(r.packet);
        // En simulation, aucun paquet XInput n'est lu : aucune cadence de manette à afficher.
        let packet_gap = if new && self.mode != Mode::Simulation {
            self.last_packet.map(|p| {
                (
                    r.packet.wrapping_sub(p),
                    (now - self.last_packet_at).as_secs_f64() * 1e6,
                )
            })
        } else {
            None
        };
        if new {
            self.last_packet = Some(r.packet);
            self.last_packet_at = now;
        }

        let c0 = Instant::now();
        let trace = if self.mode == Mode::Analysis {
            PadTrace {
                left: raw_trace(r.state.left),
                right: raw_trace(r.state.right),
                output: r.state,
            }
        } else {
            self.pipe.process(&r.state, gap.as_secs_f64())
        };
        let compute = c0.elapsed().as_secs_f64() * 1e6;
        let sent = if self.mode == Mode::Output {
            self.transmit(trace.output)
        } else {
            None
        };

        let mut observed = None;
        if let (Mode::Output, Some(v), true) =
            (self.mode, self.virtual_slot, now >= self.next_observe)
        {
            let state = self.input.read(v).map(|r| r.state);
            // Emplacement vu vide : l'interroger souvent coûterait des lectures de la vraie manette.
            self.next_observe = now
                + if state.is_some() {
                    OBSERVE_EVERY
                } else {
                    SCAN_EVERY
                };
            observed = Some(state);
        }

        let key = (r.state, trace.output);
        let before = self.last_seen.replace(key);
        let changed = before != Some(key);
        // L'attente d'une manette n'est pas un intervalle entre deux lectures.
        let fresh = std::mem::take(&mut self.fresh);

        let t = (now - self.started).as_secs_f64();
        let mut l = lock(&self.live);
        l.connected = true;
        l.t = t;
        l.raw = r.state;
        l.trace = trace;
        l.presses.push(t, r.state.buttons);
        l.reads += 1;
        // Pendant une veille, la boucle ne tournait pas : ce n'est pas un intervalle entre deux lectures.
        if gap <= RESUME_GAP && !fresh {
            l.loops.push(gap.as_secs_f64() * 1e6);
        }
        // En analyse, rien n'est transformé : il n'y a pas de calcul à chronométrer.
        if self.mode != Mode::Analysis {
            l.compute.push(compute);
        }
        if let Some(s) = sent {
            l.send.push(s);
        }
        if let Some((delta, us)) = packet_gap {
            l.packets.push(us);
            // Un saut du compteur signale des états remplacés entre deux lectures.
            if (2..10_000).contains(&delta) {
                l.missed += u64::from(delta - 1);
            }
        }
        if let Some(o) = observed {
            l.observed = o;
        }
        if changed || new {
            let (a, b, o) = (r.state.left, r.state.right, trace.output);
            let q = |i: Vec2, o: Vec2| [i.x as f32, i.y as f32, o.x as f32, o.y as f32];
            l.trail.push(TrailPoint {
                t,
                left: q(a, o.left),
                right: q(b, o.right),
            });
            // Chaque grille suit son stick : un stick immobile n'est pas « passé » à chaque geste de l'autre.
            let old = before.map(|(r, o)| [r.left, o.left, r.right, o.right]);
            for (g, v) in [a, o.left, b, o.right].into_iter().enumerate() {
                if old.is_some_and(|old| old[g] == v) {
                    continue;
                }
                let i = cell(v);
                l.density[g][i] = l.density[g][i].saturating_add(1);
            }
        }
        match l.recording {
            Some(Recording::Calib(side, step)) => l.recorder.push(step, side.of(&r.state)),
            Some(Recording::Measure(side)) if l.capture.len() < MAX_CAPTURE => {
                l.capture.push(Timed {
                    t,
                    v: side.of(&r.state),
                })
            }
            _ => {}
        }
    }
}

fn signature(k: usize) -> PadState {
    let mut s = PadState::default();
    s.left.x = SIGNATURE[k];
    s
}

/// État complet égal à la position `k` de la signature, à la précision d'un axe XInput.
fn is_signature(mut s: PadState, k: usize) -> bool {
    let x = std::mem::take(&mut s.left.x);
    (x - SIGNATURE[k]).abs() < 2.0 / 32767.0 && s == PadState::default()
}

fn cell(v: Vec2) -> usize {
    let k = |a: f64| (((a + 1.0) / 2.0 * GRID as f64) as usize).min(GRID - 1);
    k(v.y) * GRID + k(v.x)
}

fn raw_trace(v: Vec2) -> vector_core::StickTrace {
    let m = v.norm();
    vector_core::StickTrace {
        raw: v,
        centered: v,
        filtered: v,
        rotated: v,
        snapped: v,
        magnitude: m,
        curved: m,
        shaped: v,
        scaled: v,
        output: v,
        saturated: false,
    }
}
