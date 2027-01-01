import type { Pad } from './types';

/** Ce que Windows montre sur la manette virtuelle, comparé à ce que VECTOR lui envoie. */
export type Echo = 'wait' | 'ok' | 'absent' | 'differs';
/** Sortie tenue depuis ce temps, en secondes : la relecture a un léger retard, un geste en cours ne prouve rien. */
const STEADY = 0.3;
/** Absence tolérée avant d'être annoncée. */
const PATIENCE = 1;
const NEAR = 0.02;
/** XInput ne montre pas le bouton Guide. */
const SHOWN = 0xf3ff;

const axes = (p: Pad): number[] => [p.left.x, p.left.y, p.right.x, p.right.y, p.lt, p.rt];
const near = (a: Pad, b: Pad): boolean => {
  const v = axes(b);
  return ((a.buttons ^ b.buttons) & SHOWN) === 0 && axes(a).every((x, i) => Math.abs(x - (v[i] ?? 0)) <= NEAR);
};
const idle = (p: Pad): boolean => (p.buttons & SHOWN) === 0 && axes(p).every((x) => Math.abs(x) <= 0.1);

/** Plus grand écart entre les axes, pour le diagnostic. `null` : rien à comparer. */
const gap = (a: Pad, b: Pad | null): number | null => {
  if (!b) return null;
  const v = axes(b);
  return Math.max(...axes(a).map((x, i) => Math.abs(x - (v[i] ?? 0))));
};

export class EchoCheck {
  state: Echo = 'wait';
  /** Écart au dernier changement d'état. */
  gap: number | null = null;
  private held: Pad | null = null;
  private since = 0;
  /** Depuis quand la relecture manque. */
  private missing: number | null = null;

  /** `t` en secondes. */
  push(sent: Pad, seen: Pad | null, t: number): Echo {
    if (!this.held || !near(sent, this.held)) [this.held, this.since] = [sent, t];
    const before = this.state;
    if (!seen) {
      this.missing ??= t;
      if (t - this.missing >= PATIENCE) this.state = 'absent';
    } else {
      this.missing = null;
      if (this.state === 'absent') this.state = 'wait';
      if (t - this.since >= STEADY) {
        if (!near(sent, seen)) this.state = 'differs';
        // Au repos, une manette muette répondrait pareil : seul un geste retrouvé confirme, ou efface un désaccord.
        else if (!idle(sent)) this.state = 'ok';
      }
    }
    if (this.state !== before) this.gap = gap(sent, seen);
    return this.state;
  }
}

export const ECHO: Record<Echo, string> = {
  wait: 'Contrôle : tenez un stick ou un bouton une demi-seconde.',
  ok: 'Contrôle réussi : Windows montre sur la manette virtuelle ce que VECTOR envoie.',
  absent: 'Windows ne montre pas la manette virtuelle : le jeu ne reçoit sans doute rien. Arrêtez la sortie, puis réactivez-la.',
  differs: 'La manette virtuelle ne montre pas ce que VECTOR envoie. Arrêtez la sortie, puis réactivez-la. Si cela se répète, exportez un diagnostic.',
};
