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
