import { expect, test } from 'vitest';
import { describe as phrase, ResponseMap } from './response';
import type { Vec2 } from './types';

function map(f: (x: number, y: number) => [number, number], n = 101): ResponseMap {
  const d = new Int16Array(n * n * 3);
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      const [a, b] = f((x / (n - 1)) * 2 - 1, (y / (n - 1)) * 2 - 1);
      d[(y * n + x) * 3] = Math.round(a * 32767);
      d[(y * n + x) * 3 + 1] = Math.round(b * 32767);
    }
  return new ResponseMap(d.buffer);
}
const ax = (v: number, z = 0.1): number => (Math.abs(v) <= z ? 0 : (Math.sign(v) * (Math.abs(v) - z)) / (1 - z));
const p = (x: number, y: number): Vec2 => ({ x, y });

test('sortie identique : aucune zone particulière, axes compris', () => {
  const m = map((x, y) => [x, y]);
  expect(m.has).toEqual({ dead: false, locked: false, saturated: false, free: true });
  expect(m.zoneAt(p(0.8, 0))).toBe('free');
  expect(m.sample(p(0.333, -0.777)).x).toBeCloseTo(0.333, 3);
});
test('zone morte axiale : la croix touche les quatre bords', () => {
  const m = map((x, y) => [ax(x), ax(y)]);
  for (const v of [-1, -0.7, 0.4, 1]) {
    expect(m.zoneAt(p(v, 0.05))).toBe('locked');
    expect(m.zoneAt(p(-0.05, v))).toBe('locked');
  }
  expect(m.zoneAt(p(0.05, 0.05))).toBe('dead');
  expect(m.zoneAt(p(0.6, 0.5))).toBe('free');
  expect(phrase('locked', m.sample(p(-0.9, 0.05)))).toBe('Direction calée : gauche');
});
test('zone morte radiale : jamais de direction calée, quelle que soit sa taille', () => {
  for (let k = 1; k <= 40; k++) {
    const z = k / 200;
    const m = map((x, y) => {
      const r = Math.hypot(x, y);
      const g = r <= z ? 0 : Math.min(1, (r - z) / (1 - z)) / r;
      return [x * g, y * g];
    }, 321);
    expect(m.has.locked, `zone morte de ${z}`).toBe(false);
  }
});
test('lignes de niveau au bon rayon', () => {
  const s = map((x, y) => [x, y]).level(0.5);
  expect(s.length).toBeGreaterThan(50);
  for (const [x, y] of s) expect(Math.hypot(x, y)).toBeCloseTo(0.5, 2);
});
test('tampon incohérent refusé', () => {
  expect(() => new ResponseMap(new ArrayBuffer(10))).toThrow();
});
test('contours : droits, fermés, à moins d’un demi-pas de la vraie limite', () => {
  // Secteurs de 8° autour des axes, comme l'aimant d'angle.
  const lock = (x: number, y: number): [number, number] => {
    const [r, a] = [Math.hypot(x, y), Math.atan2(y, x)];
    const k = Math.round(a / (Math.PI / 2)) * (Math.PI / 2);
    const b = Math.abs(a - k) <= (8 * Math.PI) / 180 ? k : a;
    return [(r * Math.cos(b)) / 1.5, (r * Math.sin(b)) / 1.5];
  };
  const n = 321;
  const rings = map(lock, n).regions('locked');
  expect(rings.length).toBe(4);
  // Bord haut du secteur de droite : chaque point reste sur la droite à 8°.
  const edge = rings.flat().filter(([x, y]) => x > 0.15 && x < 0.95 && y > 0 && y < 0.3);
  expect(edge.length).toBeGreaterThan(100);
  const off = edge.map(([x, y]) => Math.abs(y - x * Math.tan((8 * Math.PI) / 180)) * ((n - 1) / 2));
  expect(Math.max(...off)).toBeLessThan(1);
  // Et sans marche d'escalier : la pente varie peu d'un point à l'autre.
  const turns = edge.slice(2).map(([x, y], i) => Math.abs((y - (edge[i + 1]?.[1] ?? 0)) / (x - (edge[i + 1]?.[0] ?? 1))));
  expect(turns.filter((s) => s > 0.3).length).toBeLessThan(edge.length * 0.05);
});
test('contours : une croix touche les quatre bords, un disque reste rond', () => {
  const cross = map((x, y) => [ax(x), ax(y)]).regions('locked').flat();
  for (const s of [-1, 1]) for (const i of [0, 1]) expect(cross.some((q) => (q[i] ?? 0) * s >= 1)).toBe(true);
  const disc = map((x, y) => (Math.hypot(x, y) < 0.2 ? [0, 0] : [x, y])).regions('dead');
  expect(disc.length).toBe(1);
  for (const [x, y] of disc[0] ?? []) expect(Math.abs(Math.hypot(x, y) - 0.2)).toBeLessThan(0.02);
});
