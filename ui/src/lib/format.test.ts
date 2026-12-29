import { describe, expect, it } from 'vitest';
import { angle, num, parse, roundTo, signed } from './format';

describe('formats', () => {
  it('écrit les nombres à la française', () => {
    expect(num(0.5)).toBe('0,500');
    expect(num(Number.NaN)).toBe('0,000');
    expect(signed(-0.25, 2)).toBe('\u22120,25');
    expect(signed(-0.0001, 2)).toBe('\u20070,00');
  });
  it('lit virgule, point et unité', () => {
    expect(parse('12,5 %')).toBe(12.5);
    expect(parse('-0.3')).toBe(-0.3);
    expect(parse('abc')).toBeNull();
    expect(parse('')).toBeNull();
  });
  it('calcule un angle trigonométrique', () => {
    expect(angle(0, 1)).toBe(90);
    expect(angle(1, -1)).toBe(315);
    expect(angle(0, 0)).toBe(0);
  });
  it('arrondit sans résidu binaire', () => expect(roundTo(0.1 + 0.2, 0.001)).toBe(0.3));
});
