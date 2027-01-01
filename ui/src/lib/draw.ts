import type { ResponseMap } from './response';
import type { Pt, TrailPoint, Vec2 } from './types';

export interface Plot { ctx: CanvasRenderingContext2D; w: number; h: number; cx: number; cy: number; r: number }

/** Ajuste la résolution réelle du canevas à l'écran courant (changement de moniteur compris). */
export function fit(c: HTMLCanvasElement): { ctx: CanvasRenderingContext2D; w: number; h: number } | null {
  const ctx = c.getContext('2d');
  const w = c.clientWidth;
  const h = c.clientHeight;
  if (!ctx || w < 2 || h < 2) return null;
  const k = devicePixelRatio || 1;
  if (c.width !== Math.round(w * k) || c.height !== Math.round(h * k)) {
    c.width = Math.round(w * k);
    c.height = Math.round(h * k);
  }
  ctx.setTransform(k, 0, 0, k, 0, 0);
  ctx.clearRect(0, 0, w, h);
  return { ctx, w, h };
}
export const color = (name: string): string => getComputedStyle(document.documentElement).getPropertyValue(name).trim();

export function grid(p: Plot, polar: boolean): void {
  const { ctx, cx, cy, r } = p;
  ctx.lineWidth = 1;
  ctx.strokeStyle = '#1b2430';
  ctx.beginPath();
  if (polar) {
    for (let i = 1; i <= 4; i++) {
      ctx.moveTo(cx + (r * i) / 4, cy);
      ctx.arc(cx, cy, (r * i) / 4, 0, Math.PI * 2);
    }
    for (let a = 0; a < 12; a++) {
      const t = (a * Math.PI) / 6;
      ctx.moveTo(cx, cy);
      ctx.lineTo(cx + r * Math.cos(t), cy - r * Math.sin(t));
    }
  } else {
    for (let i = -4; i <= 4; i++) {
      const d = Math.round((r * i) / 4) + 0.5;
      ctx.moveTo(cx + d, cy - r);
      ctx.lineTo(cx + d, cy + r);
      ctx.moveTo(cx - r, cy + d);
      ctx.lineTo(cx + r, cy + d);
    }
  }
  ctx.stroke();
  ctx.strokeStyle = '#3a485b';
  ctx.beginPath();
  ctx.moveTo(cx - r, cy + 0.5);
  ctx.lineTo(cx + r, cy + 0.5);
  ctx.moveTo(cx + 0.5, cy - r);
  ctx.lineTo(cx + 0.5, cy + r);
  // Graduations tous les 0,05 : lecture directe, comme sur un réticule.
  for (let i = -20; i <= 20; i++) {
    const d = (r * i) / 20;
    const l = i % 10 === 0 ? 6 : i % 5 === 0 ? 4 : 2;
    ctx.moveTo(cx + d, cy - l);
    ctx.lineTo(cx + d, cy + l);
    ctx.moveTo(cx - l, cy + d);
    ctx.lineTo(cx + l, cy + d);
  }
  ctx.stroke();
  ctx.fillStyle = '#a0aec0';
  ctx.font = '11px "Cascadia Mono", Consolas, monospace';
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  ctx.fillText('+1', cx + r + 6, cy);
  ctx.textAlign = 'right';
  ctx.fillText('−1', cx - r - 6, cy);
  ctx.textAlign = 'center';
  ctx.fillText('+1', cx, cy - r - 11);
  ctx.fillText('−1', cx, cy + r + 12);
}

export function contour(p: Plot, pts: Pt[], stroke: string, opt: { dash?: number[]; fill?: string; width?: number } = {}): void {
  if (!pts.length) return;
  const { ctx, cx, cy, r } = p;
  ctx.beginPath();
  for (const [x, y] of pts) ctx.lineTo(cx + x * r, cy - y * r);
  ctx.closePath();
  if (opt.fill) {
    ctx.fillStyle = opt.fill;
    ctx.fill();
  }
  ctx.setLineDash(opt.dash ?? []);
  ctx.lineWidth = opt.width ?? 1.5;
  ctx.strokeStyle = stroke;
  ctx.stroke();
  ctx.setLineDash([]);
}

/** Trajectoire brute : segments entre échantillons réels, par paliers d'opacité. `at` = 1 (entrée) ou 3 (sortie). */
export function trail(p: Plot, t: TrailPoint[], at: 1 | 3, stroke: string, now: number, seconds: number, width = 1.25): void {
  const { ctx, cx, cy, r } = p;
  let i = t.length - 1;
  while (i > 0 && (t[i]?.[0] ?? 0) > now - seconds) i--;
  const n = t.length - i;
  if (n < 2) return;
  ctx.strokeStyle = stroke;
  ctx.lineWidth = width; // la sortie est plus épaisse : la couleur n'est pas le seul repère
  ctx.lineJoin = 'round';
  const bands = 6;
  for (let b = 0; b < bands; b++) {
    ctx.globalAlpha = 0.1 + (0.65 * (b + 1)) / bands;
    ctx.beginPath();
    let cut = true;
    const end = i + Math.floor((n * (b + 1)) / bands);
    for (let k = i + Math.floor((n * b) / bands); k <= end && k < t.length; k++) {
      const q = t[k];
      const [vx, vy] = [q?.[at] ?? null, q?.[(at + 1) as 2 | 4] ?? null];
      if (vx === null || vy === null) cut = true;
      else {
        if (cut) ctx.moveTo(cx + vx * r, cy - vy * r);
        else ctx.lineTo(cx + vx * r, cy - vy * r);
        cut = false;
      }
    }
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
}

export type Mark = 'ring' | 'diamond' | 'cross';
export function marker(p: Plot, v: Vec2, kind: Mark, c: string): void {
  const { ctx, cx, cy, r } = p;
  const x = cx + v.x * r;
  const y = cy - v.y * r;
  ctx.beginPath();
  if (kind === 'ring') ctx.arc(x, y, 7, 0, Math.PI * 2);
  else if (kind === 'diamond') {
    ctx.moveTo(x, y - 7);
    ctx.lineTo(x + 7, y);
    ctx.lineTo(x, y + 7);
    ctx.lineTo(x - 7, y);
    ctx.closePath();
  } else {
    ctx.moveTo(x - 11, y);
    ctx.lineTo(x + 11, y);
    ctx.moveTo(x, y - 11);
    ctx.lineTo(x, y + 11);
  }
  ctx.lineWidth = kind === 'diamond' ? 1.5 : 2;
  if (kind === 'diamond') {
    ctx.fillStyle = c;
    ctx.fill();
    ctx.strokeStyle = '#090c11';
  } else ctx.strokeStyle = c;
  ctx.stroke();
}

export function heat(p: Plot, g: number[], rgb: string): void {
  const n = 64;
  const max = Math.log1p(Math.max(...g));
  if (max <= 0) return;
  const s = (2 * p.r) / n;
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const v = g[y * n + x] ?? 0;
      if (!v) continue;
      p.ctx.globalAlpha = 0.12 + 0.88 * (Math.log1p(v) / max);
      p.ctx.fillStyle = rgb;
      p.ctx.fillRect(p.cx - p.r + x * s, p.cy + p.r - (y + 1) * s, s - 0.5, s - 0.5);
    }
  }
  p.ctx.globalAlpha = 1;
}

/**
 * Indices à tracer : par tranche de `step` secondes, le premier, le minimum, le maximum et le dernier.
 * Une tranche fait moins d'un pixel : le tracé est le même et aucun pic ne disparaît.
 */
export function thin(t: TrailPoint[], from: number, at: 1 | 2 | 3 | 4, step: number): number[] {
  const out: number[] = [];
  for (let i = from; i < t.length; ) {
    const slice = Math.floor((t[i]?.[0] ?? 0) / step);
    const first = i;
    // Une rupture se garde telle quelle, entre deux tranches.
    if (t[i]?.[at] === null) {
      out.push(i++);
      continue;
    }
    let lo = i;
    let hi = i;
    for (; i < t.length && t[i]?.[at] !== null && Math.floor((t[i]?.[0] ?? 0) / step) === slice; i++) {
      const v = t[i]?.[at] ?? 0;
      if (v < (t[lo]?.[at] ?? 0)) lo = i;
      if (v > (t[hi]?.[at] ?? 0)) hi = i;
    }
    for (const k of [first, Math.min(lo, hi), Math.max(lo, hi), i - 1]) if (k !== out.at(-1)) out.push(k);
  }
  return out;
}

/** Deux bandes (X, Y) sur `seconds` secondes. Entre deux échantillons, la valeur est maintenue. */
export function history(ctx: CanvasRenderingContext2D, w: number, h: number, t: TrailPoint[], now: number, seconds: number, c: { input: string; output: string }, show: { input: boolean; output: boolean }): void {
  const left = 34;
  const bandH = (h - 58) / 2;
  const x = (s: number): number => left + (w - left - 10) * (1 - (now - s) / seconds);
  ctx.font = '11px "Cascadia Mono", Consolas, monospace';
  for (const axis of [0, 1] as const) {
    const top = 30 + axis * (bandH + 8);
    const y = (v: number): number => top + (bandH * (1 - v)) / 2;
    ctx.strokeStyle = '#1b2430';
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (const v of [-1, -0.5, 0, 0.5, 1]) {
      ctx.moveTo(left, y(v));
      ctx.lineTo(w - 10, y(v));
    }
    for (let s = 0; s <= seconds; s++) {
      ctx.moveTo(x(now - s), top);
      ctx.lineTo(x(now - s), top + bandH);
    }
    ctx.stroke();
    ctx.fillStyle = '#a0aec0';
    ctx.textAlign = 'right';
    ctx.textBaseline = 'middle';
    ctx.fillText('+1', left - 7, y(1) + 5);
    ctx.fillText(axis ? 'Y' : 'X', left - 7, y(0));
    ctx.fillText('−1', left - 7, y(-1) - 5);
    ctx.save();
    ctx.beginPath();
    ctx.rect(left, top, w - left - 10, bandH);
    ctx.clip();
    for (const [on, at, stroke] of [[show.input, 1, c.input], [show.output, 3, c.output]] as const /* tirets fins, puis trait épais : la couleur n'est pas le seul repère */) {
      if (!on || !t.length) continue;
      let i = t.length - 1;
      while (i > 0 && (t[i]?.[0] ?? 0) > now - seconds) i--;
      ctx.beginPath();
      let last: number | null = null;
      const col = (at + axis) as 1 | 2 | 3 | 4;
      for (const k of thin(t, i, col, seconds / Math.max(1, w * devicePixelRatio))) {
        const q = t[k];
        if (!q) continue;
        const at = q[col];
        if (at === null) {
          if (last !== null) ctx.lineTo(x(q[0]), last);
          last = null;
          continue;
        }
        const v = y(at);
        if (last !== null) ctx.lineTo(x(q[0]), last);
        else ctx.moveTo(x(q[0]), v);
        ctx.lineTo(x(q[0]), v);
        last = v;
      }
      if (last !== null) ctx.lineTo(x(now), last);
      ctx.strokeStyle = stroke;
      ctx.lineWidth = at === 1 ? 1.5 : 2.5;
      ctx.setLineDash(at === 1 ? [5, 3] : []);
      ctx.stroke();
    }
    ctx.restore();
  }
  ctx.fillStyle = '#a0aec0';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'bottom';
  for (let s = 0; s <= seconds; s++) ctx.fillText(s ? `−${s} s` : '0', Math.min(x(now - s), w - 14), h - 2);
}

/** Tracés d'une carte de réponse, préparés une fois par réglage puis réutilisés à chaque image. */
export interface MapArt { areas: { path: Path2D; fill: string; edge: string | null }[]; levels: Path2D; mesh: Path2D }
export function mapArt(m: ResponseMap): MapArt {
  const path = (s: [number, number, number, number][]): Path2D => {
    const p = new Path2D();
    for (const [a, b, c, d] of s) {
      p.moveTo(a, b);
      p.lineTo(c, d);
    }
    return p;
  };
  const levels = new Path2D();
  for (const l of [0.25, 0.5, 0.75]) levels.addPath(path(m.level(l)));
  const mesh = new Path2D();
  for (const line of m.mesh()) line.forEach((q, i) => (i ? mesh.lineTo(q.x, q.y) : mesh.moveTo(q.x, q.y)));
  const areas = ([['saturated', '#fb718522', '#fb7185'], ['locked', '#36d39934', '#36d399'], ['dead', '#fbbf243e', '#fbbf24']] as const)
    .filter(([z]) => m.has[z])
    .map(([z, fill, edge]) => {
      const p = new Path2D();
      for (const ring of m.regions(z)) {
        for (const [i, [x, y]] of ring.entries()) i ? p.lineTo(x, y) : p.moveTo(x, y);
        p.closePath();
      }
      return { path: p, fill, edge };
    });
  return { areas, levels, mesh };
}

/** Trace dans le repère du stick (−1 à 1, Y vers le haut) avec une épaisseur en pixels. */
function inPlane(p: Plot, f: (px: number) => void): void {
  p.ctx.save();
  p.ctx.translate(p.cx, p.cy);
  p.ctx.scale(p.r, -p.r);
  f(1 / p.r);
  p.ctx.restore();
}

/** Zones de l'entrée. Hors de la course physique du stick, elles restent visibles mais atténuées. */
export function zones(p: Plot, a: MapArt, limit: Pt[], levels: boolean): void {
  const { ctx } = p;
  const reach = new Path2D();
  for (const [x, y] of limit) reach.lineTo(x, y);
  reach.closePath();
  const grid = new Path2D();
  grid.rect(-1, -1, 2, 2);
  for (const inside of [false, true]) {
    inPlane(p, (px) => {
      ctx.clip(inside ? reach : grid);
      ctx.globalAlpha = inside ? 1 : 0.3;
      ctx.lineWidth = 1.25 * px;
      for (const { path, fill, edge } of a.areas) {
        ctx.fillStyle = fill;
        ctx.fill(path, 'evenodd');
        if (!edge) continue;
        ctx.strokeStyle = edge;
        ctx.stroke(path);
      }
      if (levels) {
        ctx.globalAlpha *= 0.55;
        ctx.lineWidth = px;
        ctx.strokeStyle = '#f1f5f9';
        ctx.stroke(a.levels);
      }
    });
  }
}
/** Trame de la sortie : où arrivent les rayons et anneaux réguliers du stick. */
export function mesh(p: Plot, a: MapArt, c: string): void {
  inPlane(p, (px) => {
    p.ctx.globalAlpha = 0.42;
    p.ctx.lineWidth = px;
    p.ctx.strokeStyle = c;
    p.ctx.stroke(a.mesh);
  });
}

/** Position sondée à la souris ou au clavier, avec son résultat. */
export function probe(p: Plot, at: Vec2, out: Vec2, lines: string[], c: { input: string; output: string }): void {
  const { ctx, cx, cy, r } = p;
  const [x, y] = [cx + at.x * r, cy - at.y * r];
  const [u, v] = [cx + out.x * r, cy - out.y * r];
  ctx.setLineDash([3, 3]);
  ctx.lineWidth = 1;
  ctx.strokeStyle = '#a0aec0';
  ctx.beginPath();
  ctx.moveTo(x, y);
  ctx.lineTo(u, v);
  ctx.stroke();
  ctx.setLineDash([]);
  for (const [a, b, k] of [[x, y, c.input], [u, v, c.output]] as const) {
    ctx.fillStyle = k;
    ctx.beginPath();
    ctx.arc(a, b, 3.5, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.font = '12px "Cascadia Mono", Consolas, monospace';
  const w = Math.max(...lines.map((l) => ctx.measureText(l).width)) + 20;
  const h = lines.length * 17 + 12;
  const bx = Math.min(Math.max(6, x + 16), p.cx + p.w / 2 - w - 6);
  const by = y + 16 + h > p.cy + p.h / 2 ? y - h - 16 : y + 16;
  ctx.fillStyle = '#1c2531f2';
  ctx.strokeStyle = '#3a485b';
  ctx.beginPath();
  ctx.roundRect(bx, by, w, h, 6);
  ctx.fill();
  ctx.stroke();
  ctx.textAlign = 'left';
  ctx.textBaseline = 'top';
  lines.forEach((l, i) => {
    ctx.fillStyle = [c.input, c.output][i] ?? '#f1f5f9';
    ctx.fillText(l, bx + 10, by + 8 + i * 17);
  });
}
