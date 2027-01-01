/** Niveaux de Windows, de 0 à 3 : quatre paliers, pas un pourcentage. */
const WORDS = ['batterie presque vide', 'batterie faible', 'batterie moyenne', 'batterie pleine'];
export const batteryWords = (level: number | null): string => (level === null ? '' : (WORDS[level] ?? ''));
/** Vrai une seule fois par descente : un niveau qui reste bas, ou qui remonte d'un cran, ne se redit pas. */
export const batteryAlert = (before: number | null, now: number | null): boolean => now !== null && now <= 1 && (before === null || before > 1);
