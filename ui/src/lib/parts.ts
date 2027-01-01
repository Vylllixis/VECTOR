import type { Profile } from './types';

export type Part = 'left' | 'right' | 'triggers' | 'buttons';
export const PARTS: { id: Part; label: string }[] = [
  { id: 'left', label: 'Stick gauche' }, { id: 'right', label: 'Stick droit' }, { id: 'triggers', label: 'Gâchettes' }, { id: 'buttons', label: 'Boutons' },
];

/** Recopie une partie de `from` dans `to`. Le centre des sticks reste celui de `to` : il ne vaut que pour la manette qui l'a mesuré. */
export function take(to: Profile, from: Profile, part: Part): void {
  const c = JSON.parse(JSON.stringify(from)) as Profile;
  if (part === 'buttons') to.buttons = c.buttons;
  else if (part === 'triggers') [to.lt, to.rt] = [c.lt, c.rt];
  else to[part] = { ...c[part], center: to[part].center };
}

/** Parties dont la reprise changerait quelque chose. */
export const differing = (to: Profile, from: Profile): Part[] =>
  PARTS.map((p) => p.id).filter((id) => {
    const next = { ...to };
    take(next, from, id);
    return JSON.stringify(next) !== JSON.stringify(to);
  });
