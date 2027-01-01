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

test('une limite nomme sa direction, pas un stick', () => {
  const d = diff(profile({ limits: { left: 1, right: 1 } }), profile({ limits: { left: 0.9, right: 0.8 } }));
  expect(d.map((x) => x.path)).toEqual(['Stick gauche, limites, gauche', 'Stick gauche, limites, droite']);
});

test('boutons et listes : ce qui change est visible', () => {
  const a = profile({ curve: { points: [{ x: 0, y: 0 }, { x: 1, y: 1 }] }, output: { radii: Array(16).fill(1) } });
  const b = { ...profile({ curve: { points: [{ x: 0, y: 0 }, { x: 0.5, y: 0.301 }, { x: 1, y: 1 }] }, output: { radii: [0.8, ...Array(15).fill(1)] } }), buttons: [1, null] };
  // Un point ne se coupe jamais en deux lignes.
  const points = diff(a, b).map((d) => ({ ...d, a: d.a.replaceAll('\u00a0', ' '), b: d.b.replaceAll('\u00a0', ' ') }));
  expect(diff(a, b)[0]?.a).toContain('0,000\u00a0;\u00a00,000');
  expect(points).toEqual([
    { path: 'Stick gauche, courbe, points', a: '(0,000 ; 0,000) (1,000 ; 1,000)', b: '(0,000 ; 0,000) (0,500 ; 0,301) (1,000 ; 1,000)' },
    { path: 'Stick gauche, forme de sortie, rayons', a: '16 valeurs, de 1,000 à 1,000', b: '16 valeurs, de 0,800 à 1,000' },
    { path: 'Bouton B', a: 'X', b: 'désactivé' },
  ]);
  const c = profile({ output: { radii: [1, 0.8, ...Array(14).fill(1)] } });
  const d = profile({ output: { radii: [0.8, ...Array(15).fill(1)] } });
  expect(diff(c, d)[0]?.b).toContain('répartition différente');
  // Plus de huit points : x et y ne sont pas mélangés.
  const nine = (y: number) => profile({ curve: { points: Array.from({ length: 9 }, (_, i) => ({ x: i, y: i ? 0.5 : y })) } });
  expect(diff(nine(0.2), nine(0.1))[0]).toMatchObject({ a: '9 points, sortie de 0,200 à 0,500', b: '9 points, sortie de 0,100 à 0,500' });
});
