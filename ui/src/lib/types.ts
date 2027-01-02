// Miroir des structures sérialisées par Rust (vector-core et vector-engine).
export type Side = 'left' | 'right';
export type Mode = 'analysis' | 'preview' | 'output' | 'simulation';
export interface Vec2 { x: number; y: number }
export type ShapeKind = 'native' | 'circle' | 'square' | 'roundedSquare' | 'octagon' | 'diamond' | 'ellipse' | 'superellipse' | 'hybrid' | 'free';
export interface Shape { kind: ShapeKind; hybrid: number; corner: number; a: number; b: number; n: number; radii: number[] }
export type CurveKind = 'linear' | 'exponential' | 'logarithmic' | 'quadratic' | 'cubic' | 's' | 'progressive' | 'aggressive' | 'points' | 'bezier';
export interface Curve { kind: CurveKind; strength: number; points: Vec2[]; bezier: [number, number, number, number] }
export type DeadzoneMode = 'none' | 'radial' | 'axial' | 'square' | 'custom';
export interface StickConfig {
  center: Vec2;
  drift: { enabled: boolean; window: number };
  noise: number;
  smoothingMs: number;
  rotationDeg: number;
  magnet: { enabled: boolean; directions: 4 | 8; angleDeg: number; blendDeg: number };
  deadzone: { mode: DeadzoneMode; innerX: number; innerY: number; outerX: number; outerY: number; custom: Shape };
  limit: Shape;
  curve: Curve;
  output: Shape;
  antiDeadzone: { axial: boolean; x: number; y: number; ramp: number };
  sensitivity: { x: number; y: number; global: number };
  limits: { right: number; up: number; left: number; down: number };
  saturation: number;
  clamp: 'axis' | 'preserveAngle';
  invertX: boolean;
  invertY: boolean;
}
export interface TriggerConfig { inner: number; outer: number; min: number; max: number; curve: Curve; digital: boolean; threshold: number }
export interface Profile {
  schema: number; id: string; name: string; description: string; builtin: boolean; updatedAt: number;
  left: StickConfig; right: StickConfig; lt: TriggerConfig; rt: TriggerConfig; buttons: (number | null)[];
}
/** Profil supprimé, encore dans l'historique. */
export interface Deleted { id: string; name: string; savedAt: number }
export interface Rule { exe: string; profile: string }
export interface Settings {
  version: number; activeProfile: string; compareProfile: string | null; rateHz: number; theme: string; accent: string;
  motion: 'system' | 'full' | 'reduced'; sidebarCollapsed: boolean; logging: boolean; autoProfiles: boolean; rules: Rule[]; pad3d: boolean; updates: boolean; hidePad: boolean; rumble: boolean;
  /** Dernière version dont les nouveautés ont été vues. */
  seenVersion: string;
}
/** Version plus récente, taille en octets. */
export interface Release { version: string; size: number; notes: string }
export interface Boot { version: string; settings: Settings; profiles: Profile[]; hotkey: boolean; defaultStick: StickConfig; defaultTrigger: TriggerConfig; draft: Profile | null }
export interface Pad { left: Vec2; right: Vec2; lt: number; rt: number; buttons: number }
export interface StickTrace { raw: Vec2; centered: Vec2; filtered: Vec2; rotated: Vec2; snapped: Vec2; magnitude: number; curved: number; shaped: Vec2; scaled: Vec2; output: Vec2; saturated: boolean }
export interface PadTrace { left: StickTrace; right: StickTrace; output: Pad }
/** Instant, entrée X et Y, sortie X et Y. `null` : manette perdue, le tracé s'interrompt. */
export type TrailPoint = [number, ...([number, number, number, number] | [null, null, null, null])];
export interface Frame {
  seq: number; t: number; mode: Mode; connected: boolean; slot: number | null; virtualSlot: number | null; aside: number | null; halted: boolean;
  raw: Pad; trace: PadTrace; observed: Pad | null; trail: TrailPoint[]; skipped: number; recorded: number; recording: boolean; noticeId: number;
}
export interface Notice { id: number; level: 'info' | 'ok' | 'warn' | 'error'; text: string; stopped: boolean }
export interface Summary { count: number; mean: number; min: number; max: number; median: number; stdDev: number; p95: number; p99: number }
export interface EngineStats { elapsedS: number; reads: number; newPackets: number; missed: number; overruns: number; loopUs: Summary | null; packetUs: Summary | null; computeUs: Summary | null; sendUs: Summary | null }
/** Appuis d'un bouton. `quick` : revenus moins de 30 ms après un relâchement. */
export interface Press { count: number; quick: number; shortestMs: number | null }
export interface ReportStats { active: boolean; messages: number; reports: number; elapsedS: number; intervalUs: Summary | null }
export type Pt = [number, number];
export interface StickPreview { contours: { inner: Pt[]; limit: Pt[]; target: Pt[] }; curve: Pt[]; corner: Vec2; errors: string[]; warnings: string[] }
/** Message bref au-dessus de la page. */
export interface Toast { id: number; level: Notice['level']; text: string }
export type ServiceState = 'absent' | 'stopped' | 'running' | 'unknown';
export interface SystemInfo { slots: { slot: number; wireless: boolean; vibration: boolean }[]; devices: { vid: number; pid: number; name: string; xinput: boolean }[]; vigem: ServiceState; hidhide: ServiceState; hiding: 'off' | 'hidden' | 'unverified' | 'stuck'; hotkey: boolean; swap: boolean }
export type Signal = 'rotation' | 'diagonals' | 'ramp' | 'release' | 'noise' | 'drift' | 'extremes' | 'tour';
export type CalibStep = 'rest' | 'rotation' | 'cardinals' | 'diagonals' | 'release';
export interface CalibReport { center: Vec2; rest: Summary; sectors: number[]; dips: number[]; coverage: number; circularityError: number; cardinals: number[]; diagonals: number[]; releaseError: number; proposal: StickConfig; notes: string[] }
/** Calibration gardée pour le suivi. */
export interface CalibEntry { at: number; side: Side; pad: string; center: Vec2; noise: number; release: number }
export interface Measures {
  samples: number; durationS: number;
  rest: { mean: Vec2; noise: Vec2; distance: Summary; wander: number } | null;
  circularity: { sectors: number[]; dips: number[]; coverage: number; radius: Summary; unitError: number; axisMax: number[] } | null;
  returns: { events: number; settleMs: Summary | null; overshoot: Summary | null; residual: Summary | null } | null;
}
/** Cibles que Windows peut ouvrir, même liste que `Target` côté Rust. */
export type Target = 'help' | 'outputGuide' | 'troubleshooting' | 'report' | 'releases' | 'vigem' | 'hidhide' | 'data' | 'exports';
