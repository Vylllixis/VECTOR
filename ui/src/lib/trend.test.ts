import { expect, it } from 'vitest';
import { same, trendWords } from './trend';
import type { CalibEntry } from './types';

const e = (at: number, x: number, over: Partial<CalibEntry> = {}): CalibEntry => ({ at, side: 'left', pad: 'A', center: { x, y: 0 }, noise: 0, release: 0, ...over });
const words = (l: CalibEntry[]): string => trendWords(l).replaceAll('\u00a0', ' ');

it('ne mélange ni les sticks ni les manettes, la plus récente en tête', () => {
  const all = [e(1, 0.01), e(2, 0.5, { side: 'right' }), e(3, 0.5, { pad: 'B' }), e(4, 0.02)];
  expect(same(all, 'left', 'A').map((x) => x.at)).toEqual([4, 1]);
});
it('dit le sens de l’écart, sans conclure sur une seule mesure', () => {
  expect(words([e(1, 0.01)])).toContain('Une seule mesure');
  expect(words([])).toContain('Une seule mesure');
  expect(words([e(9, 0.04), e(1, 0.01)])).toContain('3,0 points plus loin du centre');
  expect(words([e(9, 0.01), e(1, 0.02)])).toContain('1,0 point plus près du centre');
  expect(words([e(9, 0.012), e(1, 0.01)])).toContain('presque pas bougé');
  // Passé de l'autre côté : même écart, mais il a bougé.
  expect(words([e(9, -0.03), e(1, 0.03)])).toContain('déplacé de 6,0 points');
});
