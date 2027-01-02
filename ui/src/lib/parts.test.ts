import { expect, it } from 'vitest';
import { centered, differing, take, uncentered } from './parts';
import type { Profile } from './types';

const p = (n: number): Profile => ({ id: `p${n}`, name: `P${n}`, left: { center: { x: n / 100, y: 0 }, noise: n }, right: { center: { x: 0, y: n / 100 }, noise: n }, lt: { inner: n / 10 }, rt: { inner: n / 10 }, buttons: [n, 1] }) as unknown as Profile;

it('reprend une seule partie, sans le centre ni le nom', () => {
  const to = p(1);
  take(to, p(2), 'left');
  expect(to).toEqual({ ...p(1), left: { center: { x: 0.01, y: 0 }, noise: 2 } });
  take(to, p(2), 'triggers');
  take(to, p(2), 'buttons');
  expect(to).toEqual({ ...p(2), id: 'p1', name: 'P1', left: { ...p(2).left, center: p(1).left.center }, right: p(1).right });
});
it('ne partage aucun objet avec le profil d’origine', () => {
  const [to, from] = [p(1), p(2)];
  take(to, from, 'buttons');
  to.buttons[0] = 9;
  expect(from.buttons[0]).toBe(2);
});
it('reporte le centre d’un seul stick, et rien d’autre', () => {
  const from = p(1);
  expect(centered(from, 'right', { x: 0.030049, y: -0.02 })).toEqual({ ...p(1), right: { ...p(1).right, center: { x: 0.03, y: -0.02 } } });
  expect(from).toEqual(p(1));
});
it('ne propose le centre qu’aux profils à qui il manque', () => {
  const all = [{ ...p(3), id: 'native' }, p(1), p(2), p(4)];
  expect(uncentered(all, 'p1', 'left', { x: 0.02, y: 0 }).map((q) => q.id)).toEqual(['p4']);
  expect(uncentered(all, 'p4', 'right', { x: 0.02, y: 0 }).map((q) => q.id)).toEqual(['p1', 'p2']);
});
it('ne propose que ce qui change vraiment', () => {
  expect(differing(p(1), p(1))).toEqual([]);
  expect(differing(p(1), p(2))).toEqual(['left', 'right', 'triggers', 'buttons']);
  // Seul le centre diffère : rien à reprendre.
  expect(differing(p(1), { ...p(1), left: { ...p(1).left, center: { x: 0.5, y: 0 } } })).toEqual([]);
});
