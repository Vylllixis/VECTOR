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
test('lignes de niveau au bon rayon', () => {
  const s = map((x, y) => [x, y]).level(0.5);
  expect(s.length).toBeGreaterThan(50);
  for (const [x, y] of s) expect(Math.hypot(x, y)).toBeCloseTo(0.5, 2);
});
test('tampon incohérent refusé', () => {
  expect(() => new ResponseMap(new ArrayBuffer(10))).toThrow();
});
