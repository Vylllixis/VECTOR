import { expect, test } from 'vitest';
import { diff } from './diff';
import type { Profile } from './types';

const profile = (left: object): Profile => ({ left, right: {}, lt: {}, rt: {}, buttons: [1, 2] }) as unknown as Profile;

test('les différences se lisent en français, sans identifiant interne', () => {
  const a = profile({ deadzone: { mode: 'none', innerX: 0 }, curve: { kind: 'points' }, clamp: 'axis', invertX: false });
  const b = profile({ deadzone: { mode: 'radial', innerX: 0.03 }, curve: { kind: 'progressive' }, clamp: 'preserveAngle', invertX: true });
  expect(diff(a, b)).toEqual([
    { path: 'Stick gauche, zone morte, mode', a: 'Aucune', b: 'Radiale' },
    { path: 'Stick gauche, zone morte, intérieure X', a: '0', b: '0,03' },
    { path: 'Stick gauche, courbe, type', a: 'Points libres', b: 'Progressive' },
    { path: 'Stick gauche, saturation', a: 'par axe', b: 'angle conservé' },
    { path: 'Stick gauche, inverser X', a: 'non', b: 'oui' },
  ]);
  expect(diff(a, a)).toEqual([]);
});

test('boutons et listes : ce qui change est visible', () => {
  const a = profile({ curve: { points: [[0, 0], [1, 1]] }, custom: Array(16).fill(1) });
  const b = { ...profile({ curve: { points: [[0, 0], [0.5, 0.3], [1, 1]] }, custom: [0.8, ...Array(15).fill(1)] }), buttons: [1, null] };
  expect(diff(a, b)).toEqual([
    { path: 'Stick gauche, courbe, points', a: '(0,00 ; 0,00) (1,00 ; 1,00)', b: '(0,00 ; 0,00) (0,50 ; 0,30) (1,00 ; 1,00)' },
    { path: 'Stick gauche, forme', a: '16 valeurs, de 1,00 à 1,00', b: '16 valeurs, de 0,80 à 1,00' },
    { path: 'Bouton B', a: 'X', b: 'désactivé' },
  ]);
  const c = profile({ custom: [1, 0.8, ...Array(14).fill(1)] });
  const d = profile({ custom: [0.8, ...Array(15).fill(1)] });
  expect(diff(c, d)[0]?.b).toContain('autrement réparties');
});
