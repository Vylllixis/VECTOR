import { describe, expect, it } from 'vitest';
import { Travel } from './travel';

/** Joue une suite [valeur, durée en ms] à 60 images par seconde. */
const play = (...parts: [number | ((k: number) => number), number][]): Travel => {
  const m = new Travel();
  let t = 1000;
  for (const [v, ms] of parts) for (const end = t + ms; t < end; t += 16) m.push(typeof v === 'number' ? v : v(1 - (end - t) / ms), t);
  return m;
};

describe('course d’une gâchette', () => {
  it('ne change rien à une gâchette complète', () => {
    const m = play([0, 1300], [(k) => k, 300], [1, 1200]);
    expect([m.step, m.zones]).toEqual(['done', { inner: 0, outer: 0 }]);
  });
  it('rend toute la plage à une gâchette raccourcie par sa butée', () => {
    const m = play([0, 1300], [(k) => k * 0.45, 400], [(k) => 0.45 - 0.01 * k, 1200]);
    expect(m.step).toBe('done');
    const { inner, outer } = m.zones;
    expect(inner).toBe(0);
    // À fond, même doigt un peu relâché, la sortie atteint 100 %.
    expect(1 - outer).toBeLessThan(0.44);
    expect(1 - outer).toBeGreaterThan(0.42);
  });
  it('ignore une gâchette qui ne revient pas à zéro', () => {
    const { inner, outer } = play([0.04, 1300], [(k) => 0.04 + 0.96 * k, 300], [1, 1200]).zones;
    expect(inner).toBeGreaterThan(0.04);
    expect(inner).toBeLessThan(0.06);
    expect(outer).toBe(0);
  });
  it('reste dans les limites acceptées par un profil', () => {
    const { inner, outer } = play([0.4, 1300], [0.52, 1200]).zones;
    expect(inner + outer).toBeLessThanOrEqual(0.95);
    expect(outer).toBeGreaterThan(0);
  });
  it('refuse une gâchette tenue, en mouvement ou jamais enfoncée', () => {
    expect(play([0.8, 100]).step).toBe('held');
    expect(play([(k) => k * 0.3, 1000]).step).toBe('moving');
    expect(play([0, 1300], [0.05, 16000]).step).toBe('none');
  });
  it('attend la tenue : une pression relâchée ne suffit pas', () => {
    const m = play([0, 1300], [1, 500], [0, 800]);
    expect(m.step).toBe('press');
  });
});
