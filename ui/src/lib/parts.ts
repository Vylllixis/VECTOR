import type { Profile, Side, Vec2 } from './types';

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

/** Même précision que la correction proposée par la calibration. */
const fine = (c: Vec2): Vec2 => ({ x: Math.round(c.x * 1e4) / 1e4, y: Math.round(c.y * 1e4) / 1e4 });
/** Copie de `p` où seul le centre de ce stick change. */
export const centered = (p: Profile, side: Side, center: Vec2): Profile => ({ ...p, [side]: { ...p[side], center: fine(center) } });
/** Profils à qui ce centre manque. Native reste une référence ; le profil actif a sa propre correction, annulable. */
export const uncentered = (all: Profile[], active: string, side: Side, center: Vec2): Profile[] => {
  const c = fine(center);
  return all.filter((p) => p.id !== 'native' && p.id !== active && (p[side].center.x !== c.x || p[side].center.y !== c.y));
};

/** Parties dont la reprise changerait quelque chose. */
export const differing = (to: Profile, from: Profile): Part[] =>
  PARTS.map((p) => p.id).filter((id) => {
    const next = { ...to };
    take(next, from, id);
    return JSON.stringify(next) !== JSON.stringify(to);
  });
