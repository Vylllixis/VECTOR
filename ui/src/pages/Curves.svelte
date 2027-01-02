<script lang="ts">
  import AnalysisNote from '../lib/AnalysisNote.svelte';
  import { app, live } from '../lib/app.svelte';
  import CurveEditor from '../lib/CurveEditor.svelte';
  import Field from '../lib/Field.svelte';
  import Icon from '../lib/Icon.svelte';
  import { num, pct } from '../lib/format';
  import { CURVES } from '../lib/labels';
  import Segmented from '../lib/Segmented.svelte';
  import { tip } from '../lib/tip';
  import CurveTools from '../lib/CurveTools.svelte';

  let c = $derived(app.draft[app.side].curve);
  let p = $derived(app.previews[app.side]);
  let dead = $derived(app.draft[app.side].deadzone);
  let ed = $state<CurveEditor>();
  let mid = $derived(p?.curve[100]?.[1] ?? 0.5);
</script>

<div class="page cols">
  <header>
    <div class="grow"><h1>Courbes</h1><p>Relie la course du stick à la sortie, après les zones mortes et avant la forme.</p></div>
    <Segmented label="Stick" value={app.side} options={[{ id: 'left', label: 'Gauche' }, { id: 'right', label: 'Droit' }]} onchange={(s) => (app.side = s)} />
    <div class="row"><button class="btn icon" aria-label="Annuler" use:tip={'Annuler (Ctrl+Z)'} disabled={!app.canUndo} onclick={() => app.undo()}><Icon name="undo" /></button><button class="btn icon" aria-label="Rétablir" use:tip={'Rétablir (Ctrl+Y)'} disabled={!app.canRedo} onclick={() => app.redo()}><Icon name="redo" /></button></div>
  </header>
  <AnalysisNote />
  <div class="body">
    <div class="ed">
      {#if p}<CurveEditor bind:this={ed} curve={c} samples={p.curve} compare={app.comparePreview?.curve ?? null}
        marker={() => { const f = live.frame; if (!f?.connected || f.mode === 'analysis') return null; const s = f.trace[app.side]; return { x: s.magnitude, y: s.curved }; }}
        onedit={(k, f) => app.editStick(`curve.${k}`, (s) => f(s.curve))} />{/if}
    </div>
    <div class="side">
      <CurveTools curve={c} editor={ed} onedit={(k, f) => app.editStick(`curve.${k}`, (s) => f(s.curve))} />
      <p class="dim small">À mi-course, la sortie vaut <span class="mono">{num(mid)}</span>, contre <span class="mono">0,500</span> en linéaire. {CURVES.find((k) => k.id === c.kind)?.hint}.</p>
      {#if app.comparePreview}<p class="dim small">Courbe en pointillés : {app.chosenB ? `profil B, ${app.chosenB.name}` : 'version enregistrée'}.</p>{/if}
      {#each p?.warnings ?? [] as w (w)}<div class="note warn"><Icon name="warn" /><span>{w}</span></div>{/each}
      <div class="fine">
        {#if dead.innerX !== dead.innerY}<p class="dim small">Zone morte intérieure : {pct(dead.innerX)} horizontale, {pct(dead.innerY)} verticale. Elle se règle dans le Stick Lab.</p>
        {:else}<Field label="Zone morte intérieure" value={dead.innerX} def={0} min={0} max={0.5} hint="Rappel : la course de la courbe commence après ce seuil." onchange={(v) => app.editStick('dz.inner', (s) => { s.deadzone.innerX = s.deadzone.innerY = v; if (v > 0 && s.deadzone.mode === 'none') s.deadzone.mode = 'radial'; })} />{/if}
      </div>
    </div>
  </div>
</div>

<style>
  .cols { display: flex; flex-direction: column; }
  .body { flex: 1; min-height: 340px; display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 28px; }
  .ed { min-height: 0; }
  .side { display: flex; flex-direction: column; gap: 12px; overflow: auto; padding-right: 4px; }
  .fine { border-top: 1px solid var(--line); padding-top: 6px; }
  @media (max-width: 900px) { .body { grid-template-columns: 1fr; } .ed { height: 420px; } .side { overflow: visible; } }
</style>
