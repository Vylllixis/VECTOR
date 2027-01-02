<script lang="ts">
  import { onMount } from 'svelte';
  import Act from '../lib/Act.svelte';
  import { Travel, type Step } from '../lib/travel';
  import AnalysisNote from '../lib/AnalysisNote.svelte';
  import { app, live, onFrame } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import CurveEditor from '../lib/CurveEditor.svelte';
  import CurveTools from '../lib/CurveTools.svelte';
  import Field from '../lib/Field.svelte';
  import { pct, roundTo } from '../lib/format';
  import Icon from '../lib/Icon.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import Toggle from '../lib/Toggle.svelte';
  import type { Pt, TriggerConfig } from '../lib/types';

  type T = 'lt' | 'rt';
  let which = $state<T>('lt');
  let c = $derived(app.draft[which]);
  let off = $derived(c.digital ? 'Ignorée en mode numérique.' : '');
  /** Borne liée à un autre réglage, sans les décimales parasites du calcul. */
  const cap = (v: number): number => roundTo(Math.max(0, Math.min(1, v)), 1e-6);
  let ed = $state<CurveEditor>();
  let samples = $state.raw<Pt[]>([]);
  let warnings = $state.raw<string[]>([]);
  const edit = (k: string, f: (t: TriggerConfig) => void): void => { const w = which; app.edit(`${w}.${k}`, (p) => f(p[w])); };
  $effect(() => {
    const curve = c.curve;
    api.previewCurve(curve).then(([s, w]) => { if (curve === c.curve) { samples = s; warnings = w; } }).catch((e) => app.toast('error', String(e)));
  });
  const marker = () => {
    const f = live.frame;
    if (!f?.connected || f.mode === 'analysis') return null;
    const m = Math.max(0, Math.min(1, (f.raw[which] - c.inner) / Math.max(1e-6, 1 - c.outer - c.inner)));
    return { x: m, y: samples[Math.round(m * 200)]?.[1] ?? m };
  };
  /** Mesure en cours : sur quelle gâchette, et à quelle étape. */
  let meter: Travel | null = null;
  let metered = $state<T>('lt');
  let step = $state<Step | null>(null);
  /** Valeur tenue, affichée pour que la personne sache si elle est vraiment à fond. */
  let held = $state<number | null>(null);
  /** Profil et manette du départ. */
  let scene = '';
  const where = (): string => `${app.draft.id} ${live.frame?.slot} ${live.frame?.mode}`;
  const SAY: Partial<Record<Step, string>> = { rest: 'Relâchez la gâchette…', press: 'Enfoncez-la à fond, et tenez une seconde.', held: 'La gâchette est enfoncée. Relâchez-la, puis recommencez.', moving: 'La gâchette bouge. Relâchez-la complètement, puis recommencez.', none: 'La gâchette n’est pas restée stable, ou sa course est trop courte. Les réglages n’ont pas changé.' };
  const measuring = $derived(step === 'rest' || step === 'press');
  const measure = (): void => {
    meter = measuring ? null : new Travel();
    metered = which;
    held = null;
    scene = where();
    step = meter?.step ?? null;
  };
  onMount(() => onFrame((now) => {
    const f = live.frame;
    if (!meter) return;
    // Manette perdue, autre gâchette ou autre profil : la mesure ne décrirait plus ce que l'on croit.
    if (!f?.connected || which !== metered || c.digital || where() !== scene) {
      app.toast('info', 'Mesure de la gâchette arrêtée : la manette, le profil ou la gâchette affichée a changé. Aucun réglage modifié.');
      meter = null;
      step = null;
      return;
    }
    const moved = meter.push(f.raw[metered], now);
    const h = meter.now;
    if (h !== held) held = h;
    if (!moved) return;
    step = meter.step;
    if (measuring) return;
    if (step === 'done') {
      const z = meter.zones;
      if (z.inner === c.inner && z.outer === c.outer) app.toast('ok', 'Cette gâchette utilise déjà toute sa course : rien à changer.');
      else {
        edit('course', (t) => Object.assign(t, z));
        const said = `${metered.toUpperCase()} réglée sur sa course réelle, de ${pct(meter.rest, 0)} à ${pct(meter.full, 0)}.`;
        // Une butée et une pression incomplète se ressemblent : seule la personne peut trancher.
        if (meter.full < 0.9) app.toast('warn', `${said} C’est normal avec une butée. Sinon, recommencez en appuyant à fond. Ctrl+Z pour annuler.`);
        else app.toast('ok', `${said} Ctrl+Z pour annuler.`);
      }
    }
    meter = null;
  }));
</script>

<div class="page">
  <header>
    <div class="grow"><h1>Gâchettes</h1><p>Chaque gâchette a sa propre course, sa courbe et son mode numérique.</p></div>
    <Segmented label="Gâchette" value={which} options={[{ id: 'lt', label: 'LT' }, { id: 'rt', label: 'RT' }]} onchange={(w) => (which = w)} />
    <button class="btn" onclick={() => { const from = which; const to: T = from === 'lt' ? 'rt' : 'lt'; app.edit('copie', (p) => (p[to] = structuredClone(p[from]))); app.toast('ok', `Réglages copiés vers ${to.toUpperCase()}.`); }}><Icon name="copy" />Copier vers {which === 'lt' ? 'RT' : 'LT'}</button>
  </header>

  <AnalysisNote />
  <div class="bars">
    {#each ['lt', 'rt'] as const as t (t)}
      {@const i = app.view?.raw[t] ?? 0}{@const o = app.view?.trace.output[t] ?? 0}
      <div class="b" class:cur={t === which}>
        <b>{t.toUpperCase()}</b>
        <div class="track" aria-hidden="true"><i class="i" style="transform:scaleX({i})"></i><i class="o" style="transform:scaleX({o})"></i>{#if app.draft[t].digital}<s class="th" style="left:{app.draft[t].threshold * 100}%"></s>{:else}<s style="left:{app.draft[t].inner * 100}%"></s><s style="left:{(1 - app.draft[t].outer) * 100}%"></s>{/if}</div>
        <span class="mono small"><span style="color:var(--accent)">{pct(i, 0)}</span> → <span style="color:var(--out)">{pct(o, 0)}</span></span>
      </div>
    {/each}
  </div>

  <div class="cols">
    <div>
      <Field label="Zone morte basse" value={c.inner} def={0} min={0} max={0.9} hi={cap(0.95 - c.outer)} step={0.005} disabled={c.digital} hint={off} tech="Début de course ignoré. Utile si le doigt repose sur la gâchette." onchange={(v) => edit('inner', (t) => (t.inner = v))} />
      <Field label="Zone morte haute" value={c.outer} def={0} min={0} max={0.9} hi={cap(0.95 - c.inner)} step={0.005} disabled={c.digital} hint={off} tech="Fin de course ignorée : 100 % est atteint plus tôt." onchange={(v) => edit('outer', (t) => (t.outer = v))} />
      <div class="row wrap" style="margin:4px 0 12px"><Act why={!app.view?.connected ? 'Branchez d’abord une manette.' : off} hint="Mesure la gâchette au repos puis à fond, et règle les deux zones mortes pour utiliser toute la plage." onclick={measure}>{measuring ? 'Annuler' : 'Régler sur ma gâchette'}</Act><span class="small grow" ><span role="status">{step && app.mode === 'simulation' && !measuring && SAY[step] ? 'Le signal de test bouge sans cesse : seule une vraie manette peut être mesurée.' : ((step && SAY[step]) ?? '')}</span>{#if held !== null} <span class="mono">{pct(held, 0)}</span>{/if}</span></div>
      <Field label="Sortie minimale" value={c.min} def={0} min={0} max={1} hi={cap(c.max - 0.005)} step={0.005} disabled={c.digital} hint={off || 'Valeur envoyée dès la sortie de la zone morte.'} onchange={(v) => edit('min', (t) => (t.min = v))} />
      <Field label="Sortie maximale" value={c.max} def={1} min={0} max={1} lo={cap(c.min + 0.005)} step={0.005} hint={c.digital && c.min > 0 ? `Reste au-dessus de la sortie minimale, ${pct(c.min)}.` : ''} onchange={(v) => edit('max', (t) => (t.max = v))} />
      <Toggle label="Mode numérique" checked={c.digital} hint="Tout ou rien, dès le seuil." tech="Au-dessus du seuil, la sortie vaut la sortie maximale. Elle retombe à zéro 3 % sous le seuil, pour éviter les basculements dus au bruit." onchange={(v) => edit('digital', (t) => (t.digital = v))} />
      {#if c.digital}<Field label="Seuil" value={c.threshold} def={0.5} min={0.01} max={1} step={0.005} onchange={(v) => edit('threshold', (t) => (t.threshold = v))} />{/if}
      <p class="note" style="margin-top:12px"><Icon name="info" /><span>XInput fournit 256 niveaux par gâchette. Les butées mécaniques de la Wolverine réduisent la course physique. VECTOR ne peut pas les lire : après les avoir changées, refaites <b>Régler sur ma gâchette</b>.</span></p>
    </div>
    <div class="ed" class:off={c.digital}><CurveEditor bind:this={ed} curve={c.curve} {samples} {marker} xLabel="Course utile de la gâchette" onedit={(k, f) => edit(`curve.${k}`, (t) => f(t.curve))} /></div>
    <div class="stack"><CurveTools curve={c.curve} editor={ed} onedit={(k, f) => edit(`curve.${k}`, (t) => f(t.curve))} />
      {#each c.digital ? [] : warnings as w (w)}<div class="note warn"><Icon name="warn" /><span>{w}</span></div>{/each}
      {#if c.digital}<p class="dim small">La courbe est ignorée en mode numérique.</p>{/if}</div>
  </div>
</div>

<style>
  .bars { display: grid; gap: 8px; margin-bottom: 20px; }
  .b { display: grid; grid-template-columns: 34px 1fr 110px; align-items: center; gap: 12px; color: var(--text2); }
  .b.cur b { color: var(--text); }
  .track { position: relative; height: 22px; background: var(--bg2); border: 1px solid var(--line); border-radius: 4px; overflow: hidden; }
  .track i { position: absolute; left: 0; width: 100%; height: 50%; transform-origin: left; }
  .track .i { top: 0; background: var(--accent); }
  .track .o { bottom: 0; background: var(--out); }
  .track s { position: absolute; top: 0; bottom: 0; width: 1px; background: var(--warn); }
  .track s.th { background: var(--text); }
  .cols { display: grid; grid-template-columns: minmax(240px, 1fr) minmax(280px, 1.3fr) minmax(220px, 0.9fr); gap: 28px; }
  .ed { max-height: 460px; transition: opacity var(--t3); }
  .ed.off { opacity: 0.35; }
  @media (max-width: 1400px) { .cols { grid-template-columns: 1fr 1fr; } }
  @media (max-width: 820px) { .cols { grid-template-columns: 1fr; } }
</style>
