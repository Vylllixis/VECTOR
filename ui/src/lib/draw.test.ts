import { expect, test, vi } from 'vitest';
import type { TrailPoint } from './types';
import { history, thin } from './draw';

test('historique allégé : aucun pic perdu, ordre et extrémités conservés', () => {
  const t = Array.from({ length: 5000 }, (_, i): TrailPoint => [i / 1000, i === 1234 ? 1 : i === 4001 ? -1 : 0, 0, 0, 0]);
  const k = thin(t, 0, 1, 5 / 900);
  expect(k).toContain(1234);
  expect(k).toContain(4001);
  expect(k[0]).toBe(0);
  expect(k.at(-1)).toBe(4999);
  expect(k.length).toBeLessThan(900 * 4 + 4);
  expect(k.every((v, i) => !i || v > (k[i - 1] ?? 0))).toBe(true);
});

test('débranchement : la rupture est gardée, et coupe le tracé', () => {
  const gone = (s: number): TrailPoint => [s, null, null, null, null];
  const t: TrailPoint[] = [[0, 1, 0, 0, 0], [0.0001, 1, 0, 0, 0], gone(0.0002), [2, 0.5, 0, 0, 0]];
  expect(thin(t, 0, 1, 0.01)).toContain(2);
  const seen: string[] = [];
  const ctx = new Proxy({}, { get: (_, k) => (...a: number[]) => void seen.push(`${String(k)} ${a.map((v) => Math.round(v)).join(' ')}`), set: () => true }) as unknown as CanvasRenderingContext2D;
  vi.stubGlobal('devicePixelRatio', 1);
  history(ctx, 544, 258, t, 3, 5, { input: '', output: '' }, { input: true, output: false });
  // Après la rupture, le tracé reprend par un déplacement, à la position de la reconnexion (x = 434).
  const back = seen.findIndex((s) => s.startsWith('moveTo 434 '));
  expect(back).toBeGreaterThan(0);
  expect(seen.slice(0, back).some((s) => s.startsWith('lineTo 434 '))).toBe(false);
});

test('historique peu dense : tout est gardé', () => {
  const t = Array.from({ length: 20 }, (_, i): TrailPoint => [i / 10, i % 3, 0, 0, 0]);
  expect(thin(t, 5, 1, 5 / 900)).toEqual(Array.from({ length: 15 }, (_, i) => i + 5));
});
