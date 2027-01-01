import { num, pct } from './format';
import type { CalibReport, Measures } from './types';

const WAYS = ['la droite', 'le haut à droite', 'le haut', 'le haut à gauche', 'la gauche', 'le bas à gauche', 'le bas', 'le bas à droite'];
/** Direction d'un angle en degrés, sens trigonométrique, 0 vers la droite. */
const way = (deg: number): string => WAYS[Math.round((((deg % 360) + 360) % 360) / 45) % 8] ?? '';

/** Direction où le stick va le moins loin, parmi celles qui ont été parcourues. */
function shortest(sectors: number[]): string {
  let at = -1;
  sectors.forEach((r, i) => {
    if (r > 0 && (at < 0 || r < (sectors[at] ?? 0))) at = i;
  });
  const r = sectors[at];
  if (!r) return '';
  return `Direction la plus courte : ${pct(r, 0)} de la course, vers ${way(((at + 0.5) * 360) / sectors.length)}.`;
}
function rest(x: number, y: number, p99: number): string {
  const d = Math.hypot(x, y);
  const side = d >= 0.005 ? `, vers ${way((Math.atan2(y, x) * 180) / Math.PI)}` : '';
  return `Lâché, le stick s’arrête à ${pct(d)} du centre${side}, et bouge encore de ${pct(p99)}.`;
}

/** Les mesures en phrases, sans juger : aucun seuil ne dit qu'une manette est bonne ou mauvaise. */
export function calibWords(r: CalibReport): string[] {
  return [rest(r.center.x, r.center.y, r.rest.p99), `Après un aller-retour, il revient à ${pct(r.releaseError)} de ce point.`, shortest(r.sectors)].filter(Boolean);
}
export function measureWords(m: Measures): string[] {
  const out: string[] = [];
  if (m.rest) out.push(rest(m.rest.mean.x, m.rest.mean.y, m.rest.distance.p99));
  if (m.returns?.overshoot) out.push(`Relâché, il dépasse le centre de ${pct(m.returns.overshoot.max)} au plus. Une zone morte plus petite peut laisser passer ce rebond.`);
  if (m.circularity) out.push(shortest(m.circularity.sectors));
  return out.filter(Boolean);
}

/**
 * Zone morte à essayer dans un jeu qui lit la manette directement, entre 0 et 1. Le jeu ne corrige pas le centre :
 * son écart s'ajoute donc au bruit ou à l'erreur de retour. Un quart de marge, arrondi au centième supérieur.
 */
export function gameDeadzone(r: CalibReport): number {
  const d = (Math.hypot(r.center.x, r.center.y) + Math.max(r.rest.p99, r.releaseError)) * 1.25;
  return Math.max(0, Math.ceil(d * 100 - 1e-9)) / 100;
}
export const gameWords = (r: CalibReport): string => {
  const d = gameDeadzone(r);
  return `Sans la sortie de VECTOR, zone morte à essayer dans le jeu : ${pct(d, 0)}, soit ${num(d, 2)} sur une échelle de 0 à 1.`;
};
