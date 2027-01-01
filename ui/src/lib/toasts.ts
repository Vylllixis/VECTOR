import type { Toast } from './types';

/** Au-delà, la pile cacherait la page. */
export const TOASTS_MAX = 4;
const WEIGHT: Record<Toast['level'], number> = { ok: 0, info: 0, warn: 1, error: 2 };

/**
 * Messages à afficher après l'arrivée de `next`. Un message répété remplace le précédent, et une
 * confirmation remplace la précédente : seule la dernière action compte. S'il y en a trop, le plus
 * ancien des moins graves s'en va : une erreur n'est jamais chassée par une confirmation.
 */
export function stack(shown: Toast[], next: Toast): Toast[] {
  const kept = shown.filter((t) => t.text !== next.text && !(t.level === 'ok' && next.level === 'ok'));
  while (kept.length >= TOASTS_MAX) {
    const least = Math.min(...kept.map((t) => WEIGHT[t.level]));
    kept.splice(kept.findIndex((t) => WEIGHT[t.level] === least), 1);
  }
  return [...kept, next];
}
