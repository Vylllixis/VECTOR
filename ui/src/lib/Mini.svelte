<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { app } from './app.svelte';
  import { pct } from './format';
  import { BUTTONS, MODE_LABEL, SIDE_LABEL } from './labels';
  import Icon from './Icon.svelte';
  import StickPlot from './StickPlot.svelte';
  import { tip } from './tip';

  /** Ouvre la fenêtre de la sortie, une fois la fenêtre complète revenue. L'activation y reste explicite. */
  let { onoutput }: { onoutput: () => void } = $props();
  let back: HTMLButtonElement;
  onMount(() => back.focus());
  /** « Arrêter la sortie » disparaît avec la sortie : le focus clavier ne doit pas se perdre. */
  $effect(() => {
    void app.mode;
    void tick().then(() => document.activeElement === document.body && back?.focus());
  });
  let who = $derived(app.listeningB && app.compare ? (app.chosenB ? `B : ${app.compare.name}` : 'Avant modification') : app.draft.name);
  let other = $derived(app.side === 'left' ? 'right' : 'left') as 'left' | 'right';
  /** Boutons tenus : ceux de la manette en analyse, sinon ceux de la sortie. */
  let held = $derived(app.view?.connected ? (app.mode === 'analysis' ? app.view.raw : app.view.trace.output).buttons : 0);
</script>

<main class="mini">
  <div class="bar">
    <button class="btn side" aria-label="Voir le {SIDE_LABEL[other].toLowerCase()}" use:tip={`Voir le ${SIDE_LABEL[other].toLowerCase()}`} onclick={() => (app.side = other)}>{SIDE_LABEL[app.side]}</button>
    <span class="grow"></span>
    {#if app.mode === 'output'}<button class="btn icon stop" aria-label="Arrêter la sortie" use:tip={'Arrêter la sortie : Ctrl+Alt+F12'} onclick={() => void app.stop()}><Icon name="stop" /></button>
    {:else}
      {@const why = app.stopped ? 'Sortie coupée : pourquoi ?' : 'Sortie inactive : ouvrir sa fenêtre'}
      <button class="btn icon" class:cut={app.stopped} aria-label={why} use:tip={why} onclick={() => void app.once(async () => { await app.setMini(false); if (!app.miniNow) onoutput(); })}><Icon name="plug" /></button>
    {/if}
    <button class="btn icon" bind:this={back} aria-label="Fenêtre complète" use:tip={'Revenir à la fenêtre complète'} onclick={() => void app.once(() => app.setMini(false))}><Icon name="panel" /></button>
  </div>
  <div class="plot"><StickPlot view="overlay" trails /></div>
  <div class="bars">
    {#each ['lt', 'rt'] as const as t (t)}
      {@const i = app.view?.raw[t] ?? 0}{@const o = app.view?.trace.output[t] ?? 0}
      <div><b>{t.toUpperCase()}</b><span class="track" aria-hidden="true"><i class="i" style="transform:scaleX({i})"></i><i class="o" style="transform:scaleX({o})"></i></span><span class="mono">{pct(app.mode === 'analysis' ? i : o, 0)}</span></div>
    {/each}
  </div>
  <div class="held">{#each BUTTONS as b (b.bit)}{#if held & b.bit}<span>{b.label}</span>{/if}{/each}</div>
  <p class="small dim">{app.view?.connected ? `${MODE_LABEL[app.mode]}, ${who}` : (app.absent?.title ?? 'Aucune manette')}</p>
</main>

<style>
  .mini { height: 100%; display: flex; flex-direction: column; background: var(--bg); }
  .bar { display: flex; align-items: center; gap: 6px; padding: 6px; }
  .side { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bar .icon { flex: none; }
  .plot { flex: 1; min-height: 0; }
  .bars { display: flex; gap: 12px; padding: 0 10px 4px; font-size: 12px; }
  .bars div { flex: 1; min-width: 0; display: flex; align-items: center; gap: 6px; }
  .track { position: relative; flex: 1; min-width: 0; height: 10px; background: var(--bg2); border: 1px solid var(--line); border-radius: 3px; overflow: hidden; }
  .track i { position: absolute; left: 0; width: 100%; height: 50%; transform-origin: left; }
  .i { top: 0; background: var(--accent); }
  .o { bottom: 0; background: var(--out); }
  /* Largeur fixe : la barre ne bouge pas quand le nombre change. */
  .bars .mono { flex: none; width: 5ch; text-align: right; }
  /* Hauteur réservée : le graphique ne saute pas à chaque appui. */
  .held { display: flex; justify-content: center; gap: 4px; height: 22px; padding: 0 10px; overflow: hidden; font-size: 12px; font-weight: 600; }
  .held span { flex: none; min-width: 22px; padding: 0 5px; line-height: 20px; text-align: center; border: 1px solid var(--out); border-radius: 4px; }
  /* Fenêtre très petite ou zoom fort : la place va d'abord au stick. */
  @media (max-height: 280px), (max-width: 200px) { .bars, .held { display: none; } }
  p { padding: 2px 10px 8px; text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cut { color: var(--warn); border-color: var(--warn); }
  .stop { background: var(--err); border-color: var(--err); color: var(--on-err); }
</style>
