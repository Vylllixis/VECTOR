import { expect, test } from 'vitest';
import type { CalibReport, Measures } from './types';
import { calibWords, gameDeadzone, gameWords, measureWords } from './verdict';

const sectors = (weak: number, r: number): number[] => Array.from({ length: 36 }, (_, i) => (i === weak ? r : 1));
const report = (x: number, y: number, p99: number, releaseError: number, s = sectors(22, 0.91)): CalibReport => ({ center: { x, y }, rest: { p99 }, releaseError, sectors: s }) as unknown as CalibReport;

test('calibration : ce que fait le stick, et dans quelle direction', () => {
  expect(calibWords(report(-0.03, 0.04, 0.004, 0.012)).map((s) => s.replaceAll('\u00a0', ' '))).toEqual([
    'Lâché, le stick s’arrête à 5,0 % du centre, vers le haut à gauche, et bouge encore de 0,4 %.',
    'Après un aller-retour, il revient à 1,2 % de ce point.',
    'Direction la plus courte : 91 % de la course, vers le bas à gauche.',
  ]);
  // Un écart infime n'a pas de direction, un secteur non parcouru n'est pas le plus court.
  const s = sectors(0, 0);
  expect(calibWords(report(0.001, 0, 0, 0, s))[0]).not.toContain('vers');
  expect(calibWords(report(0, 0, 0, 0, s))[2]).toContain('100');
  expect(calibWords(report(0, 0, 0, 0, []))).toHaveLength(2);
});

test('zone morte du jeu : elle couvre le centre décalé, que le jeu ne corrige pas', () => {
  const r = report(0.03, 0.04, 0.004, 0.012);
  expect(gameDeadzone(r)).toBe(0.08);
  expect(gameDeadzone(r)).toBeGreaterThan(0.05 + 0.012);
  expect(gameDeadzone(report(0, 0, 0, 0))).toBe(0);
  expect(gameWords(r).replaceAll('\u00a0', ' ')).toContain('8 %, soit 0,08');
});

test('mesure : seules les parties mesurées donnent une phrase', () => {
  expect(measureWords({ rest: null, returns: null, circularity: null } as unknown as Measures)).toEqual([]);
  expect(measureWords({ rest: null, circularity: null, returns: { events: 0, overshoot: null } } as unknown as Measures)).toEqual([]);
  const m = { rest: null, circularity: null, returns: { overshoot: { max: 0.062 } } } as unknown as Measures;
  expect(measureWords(m)[0]?.replaceAll('\u00a0', ' ')).toContain('6,2 % au plus');
});
