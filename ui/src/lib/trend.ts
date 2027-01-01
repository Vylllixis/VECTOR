import { num, pct } from './format';
import type { CalibEntry, Side } from './types';

/** Écart du centre au repos, entre 0 et 1. */
export const drift = (e: CalibEntry): number => Math.hypot(e.center.x, e.center.y);

/** Mesures du même stick et du même modèle, de la plus récente à la plus ancienne. */
export const same = (all: CalibEntry[], side: Side, pad: string): CalibEntry[] => all.filter((e) => e.side === side && e.pad === pad).reverse();

const day = (ms: number): string => new Date(ms).toLocaleDateString('fr-FR');

/** Compare la dernière mesure à la plus ancienne, sans juger : deux calibrations de suite diffèrent déjà un peu. */
export function trendWords(list: CalibEntry[]): string {
  const [last, first] = [list[0], list.at(-1)];
  if (!last || !first || last === first) return 'Une seule mesure pour l’instant : refaites une calibration dans quelques semaines pour comparer.';
  const moved = Math.hypot(last.center.x - first.center.x, last.center.y - first.center.y);
  const d = (drift(last) - drift(first)) * 100;
  const since = `depuis le ${day(first.at)}`;
  // Un demi-point se confond avec l'écart entre deux mesures de suite.
  if (Math.abs(d) < 0.5 && moved >= 0.005) return `Le stick s’arrête toujours à ${pct(drift(last))} du centre environ, mais dans une autre direction : son point d’arrêt s’est déplacé de ${num(moved * 100, 1)} point${moved >= 0.02 ? 's' : ''} ${since}.`;
  if (Math.abs(d) < 0.5) return `Le centre n’a presque pas bougé ${since} : ${pct(drift(first))}, puis ${pct(drift(last))}.`;
  return `Le stick s’arrête ${num(Math.abs(d), 1)} point${Math.abs(d) >= 2 ? 's' : ''} plus ${d > 0 ? 'loin' : 'près'} du centre ${since} : ${pct(drift(first))}, puis ${pct(drift(last))}.`;
}
