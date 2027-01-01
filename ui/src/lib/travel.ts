/** Mesure de la course réelle d'une gâchette : au repos, puis enfoncée à fond et tenue. */
export type Step = 'rest' | 'press' | 'done' | 'moving' | 'held' | 'none';
const REST_MS = 1200;
const HOLD_MS = 1000;
const GIVE_UP_MS = 15000;
/** Écart toléré pendant la tenue : le doigt n'est jamais parfaitement immobile. */
const WOBBLE = 0.03;
/** En dessous, rien n'a vraiment été enfoncé, et la plage restante serait trop étroite. */
const MIN_TRAVEL = 0.1;
/** Un niveau XInput. */
const LEVEL = 1 / 255;

export class Travel {
  step: Step = 'rest';
  /** Plus haute valeur au repos, puis plus basse valeur tenue à fond. */
  rest = 0;
  full = 1;
  private low = 1;
  private top = 0;
  private from = -1;
  private since = -1;

  /** `v` de 0 à 1, `t` en millisecondes. Renvoie vrai si l'étape a changé. */
  push(v: number, t: number): boolean {
    const before = this.step;
    if (this.from < 0) this.from = t;
    if (this.step === 'rest') {
      this.rest = Math.max(this.rest, v);
      this.low = Math.min(this.low, v);
      if (this.rest > 0.5) this.step = 'held';
      else if (this.rest - this.low > 0.05) this.step = 'moving';
      else if (t - this.from >= REST_MS) {
        this.step = 'press';
        this.from = t;
      }
    } else if (this.step === 'press') {
      if (v > this.top + WOBBLE || v < this.top - WOBBLE || this.since < 0) {
        // Encore en mouvement : la tenue recommence d'ici.
        this.top = v;
        this.full = v;
        this.since = t;
      }
      this.full = Math.min(this.full, v);
      if (v - this.rest < MIN_TRAVEL) this.since = t;
      if (t - this.since >= HOLD_MS) this.step = 'done';
      else if (t - this.from >= GIVE_UP_MS) this.step = 'none';
    }
    return this.step !== before;
  }

  /** Zones mortes qui font partir la sortie de 0 au repos et atteindre 100 % à fond, avec une petite marge. */
  get zones(): { inner: number; outer: number } {
    const up = (x: number): number => Math.ceil(x * 200 - 1e-9) / 200;
    const inner = this.rest > 0 ? up(this.rest + 2 * LEVEL) : 0;
    const outer = this.full < 1 ? up(1 - this.full + LEVEL) : 0;
    return { inner, outer: Math.min(outer, 0.9, Math.floor((0.95 - inner) * 200 + 1e-9) / 200) };
  }
}
