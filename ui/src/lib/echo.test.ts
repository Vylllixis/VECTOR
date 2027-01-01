import { describe, expect, it } from 'vitest';
import { EchoCheck } from './echo';
import type { Pad } from './types';

const pad = (x: number, buttons = 0): Pad => ({ left: { x, y: 0 }, right: { x: 0, y: 0 }, lt: 0, rt: 0, buttons });
/** Joue [envoyé, relu, durée en secondes] à 60 images par seconde. */
const play = (...parts: [(t: number) => Pad, (t: number) => Pad | null, number][]): string => {
  const e = new EchoCheck();
  let t = 5;
  for (const [sent, seen, s] of parts) for (const end = t + s; t < end; t += 1 / 60) e.push(sent(t), seen(t), t);
  return e.state;
};
const at = (x: number, b = 0) => (): Pad => pad(x, b);

describe('contrôle de la sortie', () => {
  it('ne conclut rien au repos', () => expect(play([at(0), at(0), 3])).toBe('wait'));
  it('confirme un stick ou un bouton tenu', () => {
    expect(play([at(0), at(0), 1], [at(0.8), at(0.8), 0.5])).toBe('ok');
    expect(play([at(0, 0x1000), at(0, 0x1000), 0.5])).toBe('ok');
  });
  it('garde la confirmation au retour au repos', () => expect(play([at(0.8), at(0.8), 0.5], [at(0), at(0), 2])).toBe('ok'));
  it('ne prend pas le retard d’un geste rapide pour un désaccord', () => {
    const turn = (t: number): Pad => pad(Math.sin(t * 12));
    expect(play([turn, (t) => turn(t - 0.03), 4])).toBe('wait');
  });
  it('signale une manette virtuelle muette, absente ou différente', () => {
    expect(play([at(0.8), at(0), 2])).toBe('differs');
    expect(play([at(0), at(0, 0x1000), 2])).toBe('differs');
    expect(play([at(0.8), () => null, 2])).toBe('absent');
  });
  it('pardonne une absence brève et se reprend', () => {
    expect(play([at(0.8), at(0.8), 0.5], [at(0.8), () => null, 0.5], [at(0.8), at(0.8), 0.5])).toBe('ok');
    expect(play([at(0.8), () => null, 2], [at(0.8), at(0.8), 0.5])).toBe('ok');
  });
  it('ignore le bouton Guide, que XInput ne montre pas', () => expect(play([at(0, 0x0400), at(0), 3])).toBe('wait'));
});
