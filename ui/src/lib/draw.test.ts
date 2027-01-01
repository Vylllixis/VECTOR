import { expect, test } from 'vitest';
import type { TrailPoint } from './types';
import { thin } from './draw';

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

test('historique peu dense : tout est gardé', () => {
  const t = Array.from({ length: 20 }, (_, i): TrailPoint => [i / 10, i % 3, 0, 0, 0]);
  expect(thin(t, 5, 1, 5 / 900)).toEqual(Array.from({ length: 15 }, (_, i) => i + 5));
});
