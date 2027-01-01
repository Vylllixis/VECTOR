import { num, pct } from './format';
import type { CalibReport, Measures } from './types';

const WAYS = ['la droite', 'le haut à droite', 'le haut', 'le haut à gauche', 'la gauche', 'le bas à gauche', 'le bas', 'le bas à droite'];
/** Direction d'un angle en degrés, sens trigonométrique, 0 vers la droite. */
const way = (deg: number): string => WAYS[Math.round((((deg % 360) + 360) % 360) / 45) % 8] ?? '';

/** Direction où le stick va le moins loin. N'a de sens qu'après un tour complet en butée. */
function shortest(sectors: number[], from: string): string {
  const seen = sectors.filter((r) => r > 0);
  const min = Math.min(...seen);
  // Un point d'écart se confond avec la résolution des secteurs : aucune direction à désigner.
  if (Math.max(...seen) - min < 0.01) return `En butée, il va aussi loin dans toutes les directions : ${pct(min, 0)} du maximum.`;
  return `En butée, il va le moins loin vers ${way(((sectors.indexOf(min) + 0.5) * 360) / sectors.length)} : ${pct(min, 0)} du maximum${from}.`;
}
function rest(x: number, y: number, p99: number): string {
  const d = Math.hypot(x, y);
  const side = d >= 0.005 ? `, vers ${way((Math.atan2(y, x) * 180) / Math.PI)}` : '';
  return `Lâché, le stick s’arrête à ${pct(d)} du centre${side}, et tremble jusqu’à ${pct(p99)} autour de ce point.`;
}

/** Les mesures en phrases, sans juger : aucun seuil ne dit qu'une manette est bonne ou mauvaise. */
export function calibWords(r: CalibReport): string[] {
  return [rest(r.center.x, r.center.y, r.rest.p99), `Après un aller-retour, il revient à ${pct(r.releaseError)} de ce point.`, shortest(r.sectors, ', depuis son point d’arrêt')];
}
export function measureWords(m: Measures): string[] {
  const out: string[] = [];
  if (m.rest) out.push(rest(m.rest.mean.x, m.rest.mean.y, m.rest.distance.p99));
  // Médiane de trois retours au moins : un seul geste volontaire passerait sinon pour un rebond.
  if (m.returns?.overshoot && m.returns.events >= 3) out.push(`Relâché ${m.returns.events} fois, il dépasse en général son point d’arrêt de ${pct(m.returns.overshoot.median)} avant de se poser.`);
  // Mêmes exigences que la calibration : un tour presque complet, et en butée.
  if (m.circularity && m.circularity.coverage >= 0.9 && m.circularity.radius.median >= 0.7) out.push(shortest(m.circularity.sectors, ''));
  return out.length ? out : ['Pas assez de gestes nets pour conclure. Laissez le stick immobile, faites un tour complet en butée, ou relâchez-le d’un coup au moins trois fois.'];
}

/** Au-delà, la capture est douteuse ou le stick très décalé : un chiffre tromperait. */
const TOO_MUCH = 0.3;
/**
 * Zone morte à essayer dans un jeu qui lit la manette directement, entre 0 et 1, ou `null` si la mesure n'en permet pas.
 * Le jeu ne corrige pas le centre : son écart, l'erreur de retour et le tremblement s'ajoutent. Un quart de marge,
 * arrondi au centième supérieur.
 */
export function gameDeadzone(r: CalibReport): number | null {
  const d = (Math.hypot(r.center.x, r.center.y) + r.releaseError + r.rest.p99) * 1.25;
  return d > TOO_MUCH ? null : Math.max(0, Math.ceil(d * 100 - 1e-9)) / 100;
}
export function gameWords(r: CalibReport): string {
  const d = gameDeadzone(r);
  if (d === null) return 'Pas de zone morte à proposer pour le jeu : le stick a trop bougé au repos. Recommencez sans le toucher pendant la première étape.';
  if (d === 0) return 'D’après cette mesure, aucune zone morte n’est nécessaire dans le jeu. Une zone morte active dans Synapse donne le même résultat.';
  return `Sans la sortie de VECTOR, zone morte à essayer dans le jeu : ${pct(d, 0)}, soit ${num(d, 2)} sur une échelle de 0 à 1. Un quart de marge est compris. Si le stick bouge encore tout seul en jeu, montez un peu.`;
}
