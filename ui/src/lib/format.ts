/** Formats français à largeur stable, pour des chiffres qui ne sautent pas. */
export const num = (v: number, d = 3): string => (Number.isFinite(v) ? v : 0).toFixed(d).replace('.', ',');
export const signed = (v: number, d = 3): string => {
  const s = num(Math.abs(v), d);
  // « −0,000 » n'apporte rien : le signe suit la valeur affichée.
  const zero = /^[0,]+$/.test(s);
  return (zero ? '\u2007' : v < 0 ? '\u2212' : '+') + s;
};
export const pct = (v: number, d = 1): string => `${num(v * 100, d)}\u00a0%`;
/** Zone morte intérieure en un mot : les deux axes dès qu'ils diffèrent, sinon le plus petit cacherait l'autre. */
export const inner = (d: { innerX: number; innerY: number }): string => (d.innerX === d.innerY ? pct(d.innerX) : `${pct(d.innerX)} / ${pct(d.innerY)}`);
export const angle = (x: number, y: number): number => (Math.hypot(x, y) < 1e-6 ? 0 : ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360);
export const parse = (s: string): number | null => {
  const t = s.replace(',', '.').replace(/[^0-9.+-]/g, '');
  const v = Number(t);
  return t !== '' && Number.isFinite(v) ? v : null;
};
/** Lissage du moteur entre deux points d'une forme libre. */
export const smooth = (t: number): number => t * t * (3 - 2 * t);
export const clamp = (v: number, a: number, b: number): number => Math.min(b, Math.max(a, v));
export const roundTo = (v: number, step: number): number => Number((Math.round(v / step) * step).toFixed(6));
export const date = (ms: number): string => (ms ? new Date(ms).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'medium' }) : 'jamais modifié');
