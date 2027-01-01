/** Niveaux de Windows, de 0 à 3 : quatre paliers, pas un pourcentage. */
const WORDS = ['batterie presque vide', 'batterie faible', 'batterie moyenne', 'batterie pleine'];
export const batteryWords = (level: number | null): string => (level === null ? '' : (WORDS[level] ?? ''));
/** `said` : alerte déjà donnée. Elle ne se redit qu'après une recharge : ni une coupure, ni un niveau inconnu ne la réarment. */
export const batteryStep = (said: boolean, now: number | null): { said: boolean; alert: boolean } =>
  now === null ? { said, alert: false } : { said: now <= 1, alert: now <= 1 && !said };
