import list from './themes.json';

/** Un thème : toutes les couleurs de l'interface et des graphiques, sauf l'accent, choisi à part. */
export type Theme = (typeof list)[number];
export const THEMES: readonly Theme[] = list;
/** Selon Windows : le thème sombre ou le thème clair de VECTOR. */
export const SYSTEM = 'system';

const INKS = ['bg', 'bg2', 'surface', 'raised', 'hover', 'line', 'line2', 'ctl', 'grid', 'text', 'text2', 'out', 'ok', 'warn', 'err'] as const;
type Ink = (typeof INKS)[number] | 'accent' | 'onAccent' | 'onOut' | 'onOk' | 'onErr';
export type Look = Record<Ink, string> & { id: string; light: boolean };

const channels = (hex: string): number[] => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
function luminance(hex: string): number {
  const [r = 0, g = 0, b = 0] = channels(hex).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
/** Rapport de contraste WCAG, de 1 à 21. */
export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
/** Seuil WCAG AA pour un texte courant. */
export const AA = 4.5;

/** Même teinte et même vivacité, autre luminosité (0 : noir, 1 : blanc). */
function relit(hex: string, light: number): string {
  const c = channels(hex).map((v) => v / 255);
  const [max, min] = [Math.max(...c), Math.min(...c)];
  const l = (max + min) / 2;
  const sat = max === min ? 0 : (max - min) / (1 - Math.abs(2 * l - 1));
  const span = sat * (1 - Math.abs(2 * light - 1));
  return `#${c.map((v) => Math.round(255 * (light + (max === min ? 0 : ((v - min) / (max - min) - 0.5) * span))).toString(16).padStart(2, '0')).join('')}`;
}
/** La couleur choisie, éclaircie ou assombrie juste assez pour se lire sur `on`. Inchangée si elle se lit déjà. */
export function readable(pick: string, on: string): string {
  if (contrast(pick, on) >= AA) return pick;
  const c = channels(pick);
  const from = (Math.max(...c) + Math.min(...c)) / 510;
  const to = luminance(on) > 0.18 ? 0 : 1;
  for (let k = 1; k < 100; k++) {
    const next = relit(pick, from + (to - from) * (k / 100));
    if (contrast(next, on) >= AA) return next;
  }
  return to ? '#ffffff' : '#000000';
}
const over = (c: string): string => (contrast(c, '#061018') >= contrast(c, '#ffffff') ? '#061018' : '#ffffff');

export function look(theme: string, accent: string, systemLight: boolean): Look {
  const id = theme === SYSTEM ? (systemLight ? 'light' : 'vector') : theme;
  const t = (THEMES.find((x) => x.id === id) ?? THEMES[0]) as Theme;
  // `raised` est le fond le plus proche du texte : lisible là, lisible partout.
  const a = readable(accent, t.raised);
  return { ...t, accent: a, onAccent: over(a), onOut: over(t.out), onOk: over(t.ok), onErr: over(t.err) };
}

/** Couleurs du moment pour les graphiques, qui ne lisent pas les variables CSS. Un objet neuf à chaque changement. */
export let ink: Look = look('vector', '#54D6FF', false);

export function wear(next: Look): void {
  ink = next;
  const root = document.documentElement;
  root.dataset.theme = next.id;
  root.style.colorScheme = next.light ? 'light' : 'dark';
  for (const k of INKS) root.style.setProperty(`--${k}`, next[k]);
  root.style.setProperty('--accent', next.accent);
  root.style.setProperty('--on-accent', next.onAccent);
  root.style.setProperty('--on-out', next.onOut);
  root.style.setProperty('--on-ok', next.onOk);
  root.style.setProperty('--on-err', next.onErr);
  root.style.setProperty('--shade', next.light ? '#0000002e' : '#00000088');
}
