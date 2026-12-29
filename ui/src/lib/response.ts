import type { Vec2 } from './types';

/** Ce que devient une position du stick : rien, une direction calée, une valeur écrêtée, ou une réponse libre. */
export type Zone = 'dead' | 'locked' | 'saturated' | 'free';
const ZONES: Zone[] = ['free', 'dead', 'locked', 'saturated'];
type Seg = [number, number, number, number];

/**
 * Carte de réponse calculée par la chaîne Rust : la sortie réelle pour chaque position du stick.
 * Tout ce qui est dessiné ici en découle, aucune formule de réglage n'est recopiée dans l'interface.
 */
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

  /** Image des zones, une position par pixel, ligne du haut en premier. */
  image(colors: Record<Zone, [number, number, number, number]>): ImageData {
    const n = this.n;
    const img = new ImageData(n, n);
    for (let y = 0; y < n; y++) {
      for (let x = 0; x < n; x++) {
        const c = colors[ZONES[this.zones[y * n + x] ?? 0] ?? 'free'];
        img.data.set(c, ((n - 1 - y) * n + x) * 4);
      }
    }
    return img;
  }

  /** Contour d'une zone, en segments de coordonnées normalisées. */
  outline(z: Zone): Seg[] {
    const k = ZONES.indexOf(z);
    return this.march((x, y) => (this.zones[y * this.n + x] === k ? 1 : 0), 0.5);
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
