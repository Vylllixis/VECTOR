<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { app } from './app.svelte';
  import { MODE_LABEL, SIDE_LABEL } from './labels';
  import Icon from './Icon.svelte';
  import StickPlot from './StickPlot.svelte';
  import { tip } from './tip';

  let back: HTMLButtonElement;
  onMount(() => back.focus());
  /** « Arrêter la sortie » disparaît avec la sortie : le focus clavier ne doit pas se perdre. */
  $effect(() => {
    void app.mode;
    void tick().then(() => document.activeElement === document.body && back?.focus());
  });
  let who = $derived(app.listeningB && app.compare ? (app.chosenB ? `B : ${app.compare.name}` : 'Avant modification') : app.draft.name);
  let other = $derived(app.side === 'left' ? 'right' : 'left') as 'left' | 'right';
</script>

<main class="mini">
  <div class="bar">
    <button class="btn side" aria-label="Voir le {SIDE_LABEL[other].toLowerCase()}" use:tip={`Voir le ${SIDE_LABEL[other].toLowerCase()}`} onclick={() => (app.side = other)}>{SIDE_LABEL[app.side]}</button>
    <span class="grow"></span>
    {#if app.mode === 'output'}<button class="btn icon stop" aria-label="Arrêter la sortie" use:tip={'Arrêter la sortie : Ctrl+Alt+F12'} onclick={() => void app.stop()}><Icon name="stop" /></button>{/if}
    <button class="btn icon" bind:this={back} aria-label="Fenêtre complète" use:tip={'Revenir à la fenêtre complète'} onclick={() => void app.once(() => app.setMini(false))}><Icon name="panel" /></button>
  </div>
  <div class="plot"><StickPlot view="overlay" trails /></div>
  <p class="small dim">{app.view?.connected ? `${MODE_LABEL[app.mode]}, ${who}` : (app.absent?.title ?? 'Aucune manette')}</p>
</main>

<style>
  .mini { height: 100%; display: flex; flex-direction: column; background: var(--bg); }
  .bar { display: flex; align-items: center; gap: 6px; padding: 6px; }
  .side { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .bar .icon { flex: none; }
  .plot { flex: 1; min-height: 0; }
  p { padding: 2px 10px 8px; text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stop { background: var(--err); border-color: var(--err); color: var(--on-err); }
</style>
