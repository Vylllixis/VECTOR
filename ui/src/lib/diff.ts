import { num } from './format';
import { BUTTONS, CURVES, DEADZONES, SHAPES } from './labels';
import type { Profile, Vec2 } from './types';

const NAMES: Record<string, string> = {
  left: 'Stick gauche', right: 'Stick droit', lt: 'LT', rt: 'RT', center: 'centre', drift: 'drift', enabled: 'actif', window: 'fenêtre', noise: 'bruit', smoothingMs: 'lissage (ms)',
  rotationDeg: 'rotation (°)', magnet: 'aimant', directions: 'directions', angleDeg: 'angle (°)', blendDeg: 'transition (°)', deadzone: 'zone morte', mode: 'mode', innerX: 'intérieure X', innerY: 'intérieure Y', outerX: 'extérieure X', outerY: 'extérieure Y', custom: 'forme', limit: 'limite d’entrée',
  curve: 'courbe', kind: 'type', strength: 'intensité', points: 'points', bezier: 'Bézier', output: 'forme de sortie', hybrid: 'part de carré', corner: 'coins', radii: 'rayons', n: 'exposant',
  antiDeadzone: 'anti-zone morte', axial: 'par axe', ramp: 'rampe', sensitivity: 'sensibilité', global: 'globale', limits: 'limites', up: 'haut', down: 'bas', saturation: 'plafond', clamp: 'saturation',
  invertX: 'inverser X', invertY: 'inverser Y', inner: 'zone basse', outer: 'zone haute', min: 'sortie min', max: 'sortie max', digital: 'numérique', threshold: 'seuil', x: 'X', y: 'Y', a: 'demi-axe X', b: 'demi-axe Y',
};
/** Sous « limites », `left` et `right` sont des directions, pas des sticks. */
const SIDES: Record<string, string> = { left: 'gauche', right: 'droite' };
export interface Difference { path: string; a: string; b: string }

const WORDS = new Map<string, string>([...[...SHAPES, ...CURVES, ...DEADZONES].map((o) => [o.id, o.label] as const), ['axis', 'par axe'], ['preserveAngle', 'angle conservé']]);

/** Une courte liste en entier, une longue résumée par son étendue. Les points d'une courbe sont des `{x, y}`. */
const list = (v: (number | Vec2)[]): string => {
  const points = typeof v[0] === 'object';
  if (v.length <= 8) return v.map((p) => (typeof p === 'object' ? `(${num(p.x)}\u00a0;\u00a0${num(p.y)})` : num(p))).join(' ');
  const r = v.map((p) => (typeof p === 'object' ? p.y : p));
  return `${v.length} ${points ? 'points, sortie' : 'valeurs,'} de ${num(Math.min(...r))} à ${num(Math.max(...r))}`;
};
const show = (v: unknown): string => {
  if (typeof v === 'number') return String(v).replace('.', ',');
  if (typeof v === 'boolean') return v ? 'oui' : 'non';
  if (Array.isArray(v)) return list(v as (number | Vec2)[]);
  return WORDS.get(String(v)) ?? String(v);
};

/** Liste les réglages différents. Nom, description et dates sont ignorés. */
export function diff(p: Profile, q: Profile): Difference[] {
  const out: Difference[] = [];
  const walk = (a: unknown, b: unknown, path: string[]): void => {
    if (JSON.stringify(a) === JSON.stringify(b)) return;
    if (a && b && typeof a === 'object' && typeof b === 'object' && !Array.isArray(a)) {
      for (const k of Object.keys(a)) walk((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k], [...path, (path.at(-1) === NAMES.limits && SIDES[k]) || (NAMES[k] ?? k)]);
    } else {
      const [x, y] = [show(a), show(b)];
      // Deux résumés identiques laisseraient croire à une erreur : la nuance est dite.
      out.push({ path: path.join(', '), a: x, b: x === y ? `${y} (répartition différente)` : y });
    }
  };
  for (const k of ['left', 'right', 'lt', 'rt'] as const) walk(p[k], q[k], [NAMES[k] ?? k]);
  const target = (t: number | null | undefined): string => (t == null ? 'désactivé' : (BUTTONS[t]?.name ?? String(t)));
  p.buttons.forEach((t, i) => {
    const u = q.buttons[i];
    if (t !== u) out.push({ path: `Bouton ${BUTTONS[i]?.name ?? i}`, a: target(t), b: target(u) });
  });
  return out;
}
