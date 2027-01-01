import { expect, it } from 'vitest';
import { differing, take } from './parts';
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
it('ne propose que ce qui change vraiment', () => {
  expect(differing(p(1), p(1))).toEqual([]);
  expect(differing(p(1), p(2))).toEqual(['left', 'right', 'triggers', 'buttons']);
  // Seul le centre diffère : rien à reprendre.
  expect(differing(p(1), { ...p(1), left: { ...p(1).left, center: { x: 0.5, y: 0 } } })).toEqual([]);
});
