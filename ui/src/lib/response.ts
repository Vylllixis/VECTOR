import type { Vec2 } from './types';

/** Ce que devient une position du stick : rien, une direction calée, une valeur écrêtée, ou une réponse libre. */
export type Zone = 'dead' | 'locked' | 'saturated' | 'free';
const ZONES: Zone[] = ['free', 'dead', 'locked', 'saturated'];
type Seg = [number, number, number, number];

/**
 * Carte de réponse calculée par la chaîne Rust : la sortie réelle pour chaque position du stick.
 * Tout ce qui est dessiné ici en découle, aucune formule de réglage n'est recopiée dans l'interface.
 */
/** Déplacement de la sortie, en unités entières, en dessous duquel l'arrondi peut masquer une rotation. */
const ROUNDED = 2;

export class ResponseMap {
  readonly n: number;
  private readonly d: Int16Array;
  private readonly zones: Uint8Array;
  readonly has: Record<Zone, boolean> = { dead: false, locked: false, saturated: false, free: false };

  constructor(buf: ArrayBuffer) {
    this.d = new Int16Array(buf);
    this.n = Math.round(Math.sqrt(this.d.length / 3));
    if (this.n < 3 || this.n * this.n * 3 !== this.d.length) throw new Error('Carte de réponse invalide.');
    this.zones = this.classify();
    // Une position isolée (le centre exact) ne fait pas une zone.
    const count = [0, 0, 0, 0];
    // Seules comptent les positions que le stick peut atteindre (cercle unité).
    const h = (this.n - 1) / 2;
    this.zones.forEach((z, i) => {
      if (Math.hypot((i % this.n) - h, Math.floor(i / this.n) - h) <= h) count[z] = (count[z] ?? 0) + 1;
    });
    ZONES.forEach((z, i) => (this.has[z] = (count[i] ?? 0) > 4));
  }

  private at(x: number, y: number, c: 0 | 1 | 2): number {
    return this.d[(y * this.n + x) * 3 + c] ?? 0;
  }

  /** Direction calée : quand le stick tourne d'un pas autour du centre, la sortie ne tourne pas. */
  private classify(): Uint8Array {
    const n = this.n;
    const h = (n - 1) / 2;
    const out = new Uint8Array(n * n);
    for (let y = 0; y < n; y++) {
      for (let x = 0; x < n; x++) {
        const ox = this.at(x, y, 0);
        const oy = this.at(x, y, 1);
        const u = x - h;
        const v = y - h;
        if (ox === 0 && oy === 0) {
          out[y * n + x] = 1;
          continue;
        }
        const r2 = u * u + v * v;
        const vert = Math.abs(u) > Math.abs(v); // voisin le plus tangentiel
        let locked = false;
        for (const s of [-1, 1]) {
          const a = x + (vert ? 0 : s);
          const b = y + (vert ? s : 0);
          if (a < 0 || b < 0 || a >= n || b >= n) continue;
          const px = this.at(a, b, 0);
          const py = this.at(a, b, 1);
          const len = Math.hypot(ox, oy) * Math.hypot(px, py);
          if (len === 0) continue;
          const turnIn = Math.abs(u * (b - h) - v * (a - h)) / r2;
          // Trop petite, la sortie est arrondie au point de sembler immobile : rien à en conclure.
          if (Math.min(Math.hypot(ox, oy), Math.hypot(px, py)) * turnIn < ROUNDED) continue;
          const turnOut = Math.abs(ox * py - oy * px) / len;
          if (ox * px + oy * py > 0 && turnOut < 0.12 * turnIn) locked = true;
        }
        out[y * n + x] = locked ? 2 : this.at(x, y, 2) ? 3 : 0;
      }
    }
    return out;
  }

  private cell(v: number): number {
    return Math.min(this.n - 1, Math.max(0, ((v + 1) / 2) * (this.n - 1)));
  }
  zoneAt(p: Vec2): Zone {
    return ZONES[this.zones[Math.round(this.cell(p.y)) * this.n + Math.round(this.cell(p.x))] ?? 0] ?? 'free';
  }

  /** Sortie en un point, interpolée entre les quatre positions calculées voisines. */
  sample(p: Vec2): Vec2 {
    const x = this.cell(p.x);
    const y = this.cell(p.y);
    const i = Math.min(this.n - 2, Math.floor(x));
    const j = Math.min(this.n - 2, Math.floor(y));
    const [a, b] = [x - i, y - j];
    const f = (c: 0 | 1): number => ((this.at(i, j, c) * (1 - a) + this.at(i + 1, j, c) * a) * (1 - b) + (this.at(i, j + 1, c) * (1 - a) + this.at(i + 1, j + 1, c) * a) * b) / 32767;
    return { x: f(0), y: f(1) };
  }

  /**
   * Contours fermés d'une zone, en coordonnées normalisées ; ceux qui touchent le bord passent juste à l'extérieur.
   *
   * La carte dit de quel côté tombe chaque position calculée : la vraie limite passe quelque part entre deux
   * voisines. Le tracé est donc tendu sans jamais s'écarter de plus d'un demi-pas de grille, l'incertitude réelle.
   */
  regions(z: Zone): [number, number][][] {
    const n = this.n;
    const k = ZONES.indexOf(z);
    // Carte entourée d'une marge vide : tous les contours se ferment, sans contrôle de bord.
    const w = n + 2;
    const inside = new Uint8Array(w * w);
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) inside[(y + 1) * w + x + 1] = this.zones[y * n + x] === k ? 1 : 0;
    // Un sommet par couple de voisins séparés, repéré en demi-pas. Chaque segment garde la zone à sa gauche.
    const next = new Map<number, number[]>();
    const id = (u: number, v: number): number => (v + 2) * (4 * n) + u + 2;
    for (let y = -1; y < n; y++) {
      for (let x = -1; x < n; x++) {
        const o = (y + 1) * w + x + 1;
        const sum = (inside[o] ?? 0) + (inside[o + 1] ?? 0) + (inside[o + w + 1] ?? 0) + (inside[o + w] ?? 0);
        if (sum === 0 || sum === 4) continue;
        const c = [inside[o], inside[o + 1], inside[o + w + 1], inside[o + w]];
        const mid = [id(2 * x + 1, 2 * y), id(2 * x + 2, 2 * y + 1), id(2 * x + 1, 2 * y + 2), id(2 * x, 2 * y + 1)];
        for (let i = 0; i < 4; i++) {
          if (!c[i] || c[(i + 1) % 4]) continue; // le contour sort ici…
          let j = i;
          while (c[(j + 3) % 4]) j = (j + 3) % 4; // … et entre au premier coin extérieur avant
          const from = mid[i] ?? 0;
          const to = mid[(j + 3) % 4] ?? 0;
          const known = next.get(from);
          if (known) known.push(to);
          else next.set(from, [to]);
        }
      }
    }
    const out: [number, number][][] = [];
    for (const start of next.keys()) {
      const ring: number[] = [];
      for (let at: number | undefined = start; at !== undefined; at = next.get(at)?.pop()) ring.push(at);
      if (ring.length > 3) out.push(taut(ring.slice(0, -1).map((i) => [(i % (4 * n)) - 2, Math.floor(i / (4 * n)) - 2])).map(([u, v]) => [u / (n - 1) - 1, v / (n - 1) - 1]));
    }
    return out;
  }
  /** Ligne d'égale intensité de la sortie (norme = `level`). */
  level(level: number): Seg[] {
    return this.march((x, y) => Math.hypot(this.at(x, y, 0), this.at(x, y, 1)) / 32767, level);
  }

  private march(f: (x: number, y: number) => number, l: number): Seg[] {
    const n = this.n;
    const v = new Float32Array(n * n);
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) v[y * n + x] = f(x, y) - l;
    const out: Seg[] = [];
    const u = (a: number): number => (a / (n - 1)) * 2 - 1;
    for (let y = 0; y < n - 1; y++) {
      for (let x = 0; x < n - 1; x++) {
        const a = v[y * n + x] ?? 0;
        const b = v[y * n + x + 1] ?? 0;
        const c = v[(y + 1) * n + x + 1] ?? 0;
        const d = v[(y + 1) * n + x] ?? 0;
        const p: number[] = [];
        if (a < 0 !== b < 0) p.push(u(x + a / (a - b)), u(y));
        if (b < 0 !== c < 0) p.push(u(x + 1), u(y + b / (b - c)));
        if (c < 0 !== d < 0) p.push(u(x + 1 - c / (c - d)), u(y + 1));
        if (d < 0 !== a < 0) p.push(u(x), u(y + 1 - d / (d - a)));
        for (let i = 0; i + 3 < p.length; i += 4) out.push([p[i] ?? 0, p[i + 1] ?? 0, p[i + 2] ?? 0, p[i + 3] ?? 0]);
      }
    }
    return out;
  }

  /** Rayons et anneaux du stick, tels qu'ils arrivent en sortie : ils se resserrent là où l'aimant agit. */
  mesh(): Vec2[][] {
    const out: Vec2[][] = [];
    for (let a = 0; a < 48; a++) {
      const [s, c] = [Math.sin((a * Math.PI) / 24), Math.cos((a * Math.PI) / 24)];
      out.push(Array.from({ length: 41 }, (_, i) => this.sample({ x: (c * i) / 40, y: (s * i) / 40 })));
    }
    for (let r = 1; r <= 4; r++) out.push(Array.from({ length: 181 }, (_, i) => this.sample({ x: (r / 4) * Math.cos((i * Math.PI) / 90), y: (r / 4) * Math.sin((i * Math.PI) / 90) })));
    return out;
  }
}

/** Tend une ligne fermée, chaque sommet restant à moins de 1 (un demi-pas de grille) de sa position de départ. */
function taut(p: [number, number][]): [number, number][] {
  const n = p.length;
  const axes = ([0, 1] as const).map((k) => {
    const from = Float64Array.from(p, (q) => q[k]);
    let cur = from.slice();
    let next = new Float64Array(n);
    for (let pass = 0; pass < 200; pass++) {
      let before = cur[n - 1] ?? 0;
      let here = cur[0] ?? 0;
      for (let i = 0; i < n; i++) {
        const after = cur[i + 1 < n ? i + 1 : 0] ?? 0;
        const v = (before + 2 * here + after) / 4;
        const o = from[i] ?? 0;
        next[i] = v > o + 1 ? o + 1 : v < o - 1 ? o - 1 : v;
        before = here;
        here = after;
      }
      [cur, next] = [next, cur];
    }
    return cur;
  });
  return p.map((_, i) => [axes[0]?.[i] ?? 0, axes[1]?.[i] ?? 0]);
}

const NAMES = ['droite', 'haut-droite', 'haut', 'haut-gauche', 'gauche', 'bas-gauche', 'bas', 'bas-droite'];
/** Phrase courte décrivant ce que fait VECTOR d'une position. */
export function describe(zone: Zone, out: Vec2): string {
  if (zone === 'dead') return 'Zone morte : sortie nulle';
  if (zone === 'saturated') return 'Valeur plafonnée';
  if (zone === 'free') return 'Direction libre';
  const a = (Math.atan2(out.y, out.x) * 180) / Math.PI;
  const k = Math.round(a / 45);
  return Math.abs(a - k * 45) < 0.6 ? `Direction calée : ${NAMES[(k + 8) % 8]}` : `Direction calée à ${Math.round((a + 360) % 360)}°`;
}
