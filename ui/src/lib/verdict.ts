import { num, pct } from './format';
import type { CalibEntry, CalibReport, Measures } from './types';

const WAYS = ['la droite', 'le haut à droite', 'le haut', 'le haut à gauche', 'la gauche', 'le bas à gauche', 'le bas', 'le bas à droite'];
/** Direction d'un angle en degrés, sens trigonométrique, 0 vers la droite. */
const way = (deg: number): string => WAYS[Math.round((((deg % 360) + 360) % 360) / 45) % 8] ?? '';

/** « le haut », « le haut et le bas », « le haut, la gauche et le bas ». */
const list = (w: string[]): string => (w.length > 1 ? `${w.slice(0, -1).join(', ')} et ${w.at(-1)}` : (w[0] ?? ''));

/** Direction où le stick va le moins loin. N'a de sens qu'après un tour complet en butée. */
function shortest(sectors: number[], dips: number[], from: string): string {
  const of = (i: number): string => way(((i + 0.5) * 360) / sectors.length);
  const kept = sectors.flatMap((r, i) => (r > 0 && !dips.includes(i) ? [{ r, i }] : []));
  const min = Math.min(...kept.map((k) => k.r));
  const all = sectors.every((r) => r > 0) ? 'dans toutes les directions' : 'dans toutes les directions parcourues';
  const deep = dips.length ? Math.min(...dips.map((i) => sectors[i] ?? 0)) : 0;
  // Un creux brusque vient presque toujours d'un tour mal appuyé : il est dit, mais pas pris pour la butée.
  const but = dips.length ? `, sauf un creux vers ${of(sectors.indexOf(deep))}, à ${pct(deep, 0)} : refaites un tour bien appuyé pour le vérifier` : '';
  if (min >= 0.995) return `En butée, il atteint le maximum ${all}${but}.`;
  // Un point d'écart se confond avec la résolution des secteurs : aucune direction à désigner.
  if (Math.max(...kept.map((k) => k.r)) - min < 0.01) return `En butée, il va aussi loin ${all} : ${pct(min, 0)} du maximum${but}.`;
  const ways = [...new Set(kept.filter((k) => k.r - min < 0.01).map((k) => of(k.i)))];
  return `En butée, il va le moins loin ${ways.length > 4 ? 'dans plusieurs directions' : `vers ${list(ways)}`} : ${pct(min, 0)} du maximum${from}${but}.`;
}
function rest(x: number, y: number, p99: number): string {
  const d = Math.hypot(x, y);
  const side = d >= 0.005 ? `, vers ${way((Math.atan2(y, x) * 180) / Math.PI)}` : '';
  return `Lâché, le stick s’arrête à ${pct(d)} du centre${side}, et reste à moins de ${pct(p99)} de ce point 99 % du temps.`;
}

/** Les mesures en phrases, sans juger : aucun seuil ne dit qu'une manette est bonne ou mauvaise. */
export function calibWords(r: CalibReport): string[] {
  return [rest(r.center.x, r.center.y, r.rest.p99), `Après un aller-retour, il revient à ${pct(r.releaseError)} de ce point.`, shortest(r.sectors, r.dips, ', depuis son point d’arrêt')];
}
/** Mêmes exigences que la calibration : un tour presque complet, et en butée. */
export const fullTurn = (c: NonNullable<Measures['circularity']>): boolean => c.coverage >= 0.9 && c.radius.median >= 0.7;
export function measureWords(m: Measures): string[] {
  const out: string[] = [];
  if (m.rest) out.push(rest(m.rest.mean.x, m.rest.mean.y, m.rest.distance.p99));
  // Médiane de trois retours au moins : un seul geste volontaire passerait sinon pour un rebond.
  if (m.returns?.overshoot && m.returns.events >= 3) {
    const over = m.returns.overshoot.median;
    // Sous 1 %, un rebond ne se distingue pas du tremblement.
    out.push(`Relâché ${m.returns.events} fois, il ${over < 0.01 ? 'se pose sans rebond mesurable' : `dépasse en général son point d’arrêt de ${pct(over)} avant de se poser`}.`);
  }
  if (m.circularity && fullTurn(m.circularity)) out.push(shortest(m.circularity.sectors, m.circularity.dips, ''));
  return out.length ? out : ['Pas assez de gestes nets pour conclure. Laissez le stick immobile plus d’une seconde, faites un tour complet en butée, ou relâchez-le d’un coup au moins trois fois.'];
}

/** Au-delà, la capture est douteuse ou le stick très décalé : un chiffre tromperait. */
const TOO_MUCH = 0.3;
/**
 * Zone morte à essayer dans un jeu qui lit la manette directement, entre 0 et 1, ou `null` si la mesure n'en permet pas.
 * Le jeu ne corrige pas le centre : son écart, l'erreur de retour et le tremblement s'ajoutent. Un quart de marge,
 * arrondi au centième supérieur.
 */
export function gameDeadzone(r: CalibReport | CalibEntry): number | null {
  // Une calibration gardée porte les mêmes trois nombres que son rapport.
  const [back, noise] = 'rest' in r ? [r.releaseError, r.rest.p99] : [r.release, r.noise];
  const d = (Math.hypot(r.center.x, r.center.y) + back + noise) * 1.25;
  return d > TOO_MUCH ? null : Math.max(0, Math.ceil(d * 100 - 1e-9)) / 100;
}
export function gameWords(r: CalibReport | CalibEntry): string {
  const d = gameDeadzone(r);
  if (d === null) return 'Pas de zone morte à proposer pour le jeu : il en faudrait une trop grande pour jouer. Recommencez sans toucher le stick au repos ; si le résultat revient, le stick est trop décalé ou revient mal.';
  if (d === 0) return 'D’après cette mesure, aucune zone morte n’est nécessaire dans le jeu. Une zone morte active dans Synapse donne le même résultat.';
  return `Sans la sortie de VECTOR, zone morte à essayer dans le jeu : ${pct(d, 0)}, soit ${num(d, 2)} sur une échelle de 0 à 1. Un quart de marge est compris. Si le stick bouge encore tout seul en jeu, montez un peu.`;
}
