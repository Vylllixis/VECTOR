import { describe, expect, it } from 'vitest';
import { stack, TOASTS_MAX } from './toasts';
import type { Toast } from './types';

const feed = (...m: [Toast['level'], string][]): string[] =>
  m.reduce<Toast[]>((l, [level, text], id) => stack(l, { id, level, text }), []).map((t) => t.text);

describe('pile de messages', () => {
  it('ne garde que la dernière confirmation', () => {
    expect(feed(['ok', 'a'], ['warn', 'b'], ['ok', 'c'])).toEqual(['b', 'c']);
  });
  it('remplace un message répété', () => {
    expect(feed(['warn', 'a'], ['warn', 'b'], ['warn', 'a'])).toEqual(['b', 'a']);
  });
  it('garde une erreur ancienne quand les messages affluent', () => {
    const l = feed(['error', 'grave'], ['warn', '1'], ['info', '2'], ['warn', '3'], ['warn', '4'], ['ok', '5']);
    expect(l).toEqual(['grave', '3', '4', '5']);
    expect(l.length).toBe(TOASTS_MAX);
  });
  it('montre toujours le dernier message, même après quatre erreurs', () => {
    expect(feed(['error', '1'], ['error', '2'], ['error', '3'], ['error', '4'], ['ok', '5'])).toEqual(['2', '3', '4', '5']);
  });
});
