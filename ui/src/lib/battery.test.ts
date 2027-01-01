import { expect, it } from 'vitest';
import { batteryAlert, batteryWords } from './battery';

it('nomme les quatre paliers, et se tait sans information', () => {
  expect([0, 1, 2, 3].map(batteryWords)).toEqual(['batterie presque vide', 'batterie faible', 'batterie moyenne', 'batterie pleine']);
  expect([batteryWords(null), batteryWords(255)]).toEqual(['', '']);
});
it('n’alerte qu’une fois par descente', () => {
  const seen = [3, 2, 1, 1, 0, 1, 3, 1];
  const alerts = seen.map((l, i) => batteryAlert(seen[i - 1] ?? null, l));
  expect(alerts).toEqual([false, false, true, false, false, false, false, true]);
  expect(batteryAlert(null, 1)).toBe(true);
  expect(batteryAlert(1, null)).toBe(false);
});
