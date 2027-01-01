import { describe, expect, it } from 'vitest';
import css from '../app.css?raw';
import { AA, contrast, look, readable, THEMES } from './theme';

const ACCENTS = ['#54D6FF', '#7AA2FF', '#4FE3C1', '#B8E986', '#FFA86B', '#F1F5F9', '#000000', '#FFFFFF', '#FF0000', '#0000FF', '#FFFF00', '#808080'];

describe('contraste', () => {
  it('suit la formule WCAG', () => {
    expect(contrast('#000000', '#ffffff')).toBeCloseTo(21, 5);
    expect(contrast('#777777', '#ffffff')).toBeCloseTo(4.48, 2);
    expect(contrast('#123456', '#123456')).toBe(1);
  });
  it('ne touche pas une couleur déjà lisible', () => {
    expect(readable('#FFA86B', '#1c2531')).toBe('#FFA86B');
  });
  it('garde la teinte et la vivacité en changeant la luminosité', () => {
    const [r = 0, g = 0, b = 0] = [1, 3, 5].map((i) => parseInt(readable('#FFA86B', '#e1e7ee').slice(i, i + 2), 16));
    expect(r).toBeGreaterThan(150);
    expect(b).toBeLessThan(5);
    expect((g - b) / (r - b)).toBeCloseTo((0xa8 - 0x6b) / (0xff - 0x6b), 1);
    expect(readable('#808080', '#e1e7ee')).toMatch(/^#(..)\1\1$/);
  });
});

describe.each(THEMES.map((t) => [t.name, t] as const))('thème %s', (_, t) => {
  const grounds = [t.bg, t.bg2, t.surface, t.raised];
  it('garde textes et états lisibles sur tous les fonds', () => {
    for (const g of grounds) for (const c of [t.text, t.text2, t.out, t.ok, t.warn, t.err]) expect(contrast(c, g), `${c} sur ${g}`).toBeGreaterThanOrEqual(AA);
    expect(contrast(t.text, t.hover)).toBeGreaterThanOrEqual(AA);
  });
  it('garde visibles les contours des commandes', () => {
    for (const g of grounds) expect(contrast(t.ctl, g), `${t.ctl} sur ${g}`).toBeGreaterThanOrEqual(3);
  });
  it('rend lisible tout accent, même choisi à la main', () => {
    for (const a of ACCENTS) {
      const l = look(t.id, a, false);
      for (const g of grounds) expect(contrast(l.accent, g), `${a} sur ${g}`).toBeGreaterThanOrEqual(AA);
      expect(contrast(l.onAccent, l.accent)).toBeGreaterThanOrEqual(AA);
    }
  });
  it('écrit lisiblement sur ses couleurs pleines', () => {
    const l = look(t.id, '#54D6FF', false);
    for (const [on, c] of [[l.onOut, l.out], [l.onOk, l.ok], [l.onErr, l.err]] as const) expect(contrast(on, c)).toBeGreaterThanOrEqual(AA);
  });
});

describe('choix du thème', () => {
  it('suit Windows sur demande seulement', () => {
    expect(look('system', '#54D6FF', true).id).toBe('light');
    expect(look('system', '#54D6FF', false).id).toBe('vector');
    expect(look('black', '#54D6FF', true).id).toBe('black');
  });
  it('a les mêmes couleurs de départ dans app.css', () => {
    const l = look('vector', '#54d6ff', false);
    for (const k of ['bg', 'bg2', 'surface', 'raised', 'hover', 'line', 'line2', 'ctl', 'grid', 'text', 'text2', 'out', 'ok', 'warn', 'err', 'accent'] as const) expect(css).toContain(`--${k}: ${l[k]};`);
  });
});
