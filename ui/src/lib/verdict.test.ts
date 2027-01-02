import { expect, test } from 'vitest';
import type { CalibReport, Measures, StickConfig, Summary } from './types';
import { calibWords, gameDeadzone, gameWords, measureWords } from './verdict';

/** Mêmes formats que Rust : 36 secteurs, et `null` pour une partie non mesurée. */
const summary = (v: number, over: Partial<Summary> = {}): Summary => ({ count: 100, mean: v, min: v, max: v, median: v, stdDev: 0, p95: v, p99: v, ...over });
const sectors = (weak: number, r: number, others = 1): number[] => Array.from({ length: 36 }, (_, i) => (i === weak ? r : others));
const report = (x: number, y: number, p99: number, releaseError: number, s = sectors(22, 0.91)): CalibReport => ({
  center: { x, y }, rest: summary(0, { p99 }), sectors: s, dips: [], coverage: 1, circularityError: 0, cardinals: [1, 1, 1, 1], diagonals: [1, 1, 1, 1], releaseError, proposal: {} as StickConfig, notes: [],
});
const turn = (s: number[], coverage: number, median: number): Measures['circularity'] => ({ sectors: s, dips: [], coverage, radius: summary(median), unitError: 0, axisMax: [1, 1, 1, 1] });
const returns = (events: number, median: number, max: number): Measures['returns'] => ({ events, settleMs: null, overshoot: summary(median, { max }), residual: summary(0) });
const words = (m: Partial<Measures>): string => measureWords({ samples: 2000, durationS: 4, rest: null, circularity: null, returns: null, ...m }).join(' ').replaceAll('\u00a0', ' ');

test('calibration : ce que fait le stick, et dans quelle direction', () => {
  expect(calibWords(report(-0.03, 0.04, 0.004, 0.012)).map((s) => s.replaceAll('\u00a0', ' '))).toEqual([
    'Lâché, le stick s’arrête à 5,0 % du centre, vers le haut à gauche, et reste à moins de 0,4 % de ce point 99 % du temps.',
    'Après un aller-retour, il revient à 1,2 % de ce point.',
    'En butée, il va le moins loin vers le bas à gauche : 91 % du maximum, depuis son point d’arrêt.',
  ]);
  // Un écart infime n'a pas de direction, un secteur non parcouru n'est pas le plus court.
  const flat = calibWords(report(0.001, 0, 0, 0, sectors(0, 0)));
  expect(flat[0]).not.toContain('vers');
  expect(flat[2]).toContain('le maximum dans toutes les directions parcourues');
  expect(calibWords(report(0, 0, 0, 0, sectors(0, 0.9, 0.9)))[2]).toContain('aussi loin dans toutes les directions : 90');
  // Butée carrée : jamais « 102 % du maximum ». Deux creux égaux sont nommés tous les deux.
  expect(calibWords(report(0, 0, 0, 0, sectors(4, 1.41, 1.02)))[2]).not.toContain('102');
  const two = sectors(9, 0.9);
  two[27] = 0.905;
  expect(calibWords(report(0, 0, 0, 0, two))[2]).toContain('vers le haut et le bas : 90');
  // Un creux signalé par l'analyse n'est pas présenté comme la butée.
  const hole = calibWords({ ...report(0, 0, 0, 0, sectors(4, 0.6)), dips: [4] })[2];
  expect(hole).toContain('le maximum dans toutes les directions, sauf un creux vers le haut à droite, à 60');
});

test('zone morte du jeu : elle couvre le centre décalé, le retour et le tremblement', () => {
  const r = report(0.03, 0.04, 0.004, 0.012);
  expect(gameDeadzone(r)).toBe(0.09);
  expect(gameDeadzone(r)).toBeGreaterThan(0.05 + 0.012 + 0.004);
  expect(gameWords(r).replaceAll('\u00a0', ' ')).toContain('9 %, soit 0,09');
  expect(gameDeadzone(report(0, 0, 0, 0))).toBe(0);
  expect(gameWords(report(0, 0, 0, 0))).toContain('aucune zone morte');
});

test('zone morte du jeu : retrouvée depuis une calibration gardée', () => {
  const kept = (x: number, noise: number, release: number) => ({ at: 1, side: 'left' as const, pad: 'x', center: { x, y: 0 }, noise, release });
  expect(gameDeadzone(kept(0.04, 0.004, 0.006))).toBe(0.07);
  for (const [x, p, r] of [[0.04, 0.004, 0.006], [0, 0, 0], [0.2, 0.05, 0.05]] as const) expect(gameWords(kept(x, p, r))).toBe(gameWords(report(x, 0, p, r)));
});

test('zone morte du jeu : stick effleuré au repos, aucun chiffre', () => {
  expect(gameDeadzone(report(0.01, 0, 0.8, 0.01))).toBeNull();
  expect(gameWords(report(0.01, 0, 0.8, 0.01))).not.toMatch(/\d/);
});

test('mesure : chaque geste donne sa phrase, et seulement la sienne', () => {
  const rest = { mean: { x: 0.02, y: 0 }, noise: { x: 0, y: 0 }, distance: summary(0.003), wander: 0 };
  expect(words({ rest })).toBe('Lâché, le stick s’arrête à 2,0 % du centre, vers la droite, et reste à moins de 0,3 % de ce point 99 % du temps.');
  expect(words({ circularity: turn(sectors(9, 0.95), 1, 1) })).toBe('En butée, il va le moins loin vers le haut : 95 % du maximum.');
  // Relâchements vers la droite : les secteurs à peine traversés ne disent rien de la butée.
  const partial = turn(sectors(0, 1, 0).map((v, i) => (i === 1 ? 0.35 : v)), 2 / 36, 0.35);
  expect(words({ circularity: partial, returns: returns(4, 0.062, 0.6) })).toBe('Relâché 4 fois, il dépasse en général son point d’arrêt de 6,2 % avant de se poser.');
  expect(words({ returns: returns(3, 0.004, 0.01) })).toBe('Relâché 3 fois, il se pose sans rebond mesurable.');
  expect(words({ circularity: turn(sectors(0, 0.4, 0.5), 1, 0.5) })).toContain('Pas assez de gestes');
  expect(words({ circularity: partial, returns: returns(1, 0.6, 0.6) })).toContain('Pas assez de gestes');
  expect(words({})).toContain('Pas assez de gestes');
});
