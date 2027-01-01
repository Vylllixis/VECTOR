import { expect, it } from 'vitest';
import { batteryStep, batteryWords } from './battery';

it('nomme les quatre paliers, et se tait sans information', () => {
  expect([0, 1, 2, 3].map(batteryWords)).toEqual(['batterie presque vide', 'batterie faible', 'batterie moyenne', 'batterie pleine']);
  expect([batteryWords(null), batteryWords(255)]).toEqual(['', '']);
});
it('n’alerte qu’une fois par descente, même après une coupure', () => {
  let said = false;
  const alerts = [3, 2, 1, null, 1, 0, 1, 3, null, 1].map((l) => {
    const s = batteryStep(said, l);
    said = s.said;
    return s.alert;
  });
  expect(alerts).toEqual([false, false, true, false, false, false, false, false, false, true]);
});
