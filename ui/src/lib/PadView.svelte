<script lang="ts">
  import { onMount } from 'svelte';
  import { app, live, onFrame } from './app.svelte';
  import type { Camera, Pad3D } from './pad3d';
  import { borrowPad, padLost, returnPad } from './padkeep';

  /** `output` : montre la sortie calculée au lieu de la position reçue. */
  let { output = false, onfail }: { output?: boolean; onfail: (passing: boolean) => void } = $props();
  let host: HTMLElement;
  let pad = $state.raw<Pad3D | null>(null);
  let down = { x: 0, y: 0 };
  const cams: { id: Camera; label: string }[] = [{ id: 'front', label: 'Face' }, { id: 'top', label: 'Tranche' }, { id: 'back', label: 'Dos' }];

  $effect(() => pad?.setAccent(app.settings.accent));

  onMount(() => {
    let off = (): void => {};
    const ctl = new AbortController();
    /** `passing` : la carte graphique a redémarré, après une veille par exemple. La 3D reste choisie. */
    const fail = (e: unknown, passing = padLost()): void => {
      if (ctl.signal.aborted) return;
      console.warn(e);
      app.toast('warn', passing ? 'Vue 3D interrompue par la carte graphique : dessin 2D en attendant. Choisissez 3D pour la retrouver.' : 'Vue 3D indisponible sur ce PC : retour au dessin 2D.');
      onfail(passing);
    };
    const k = borrowPad(host);
    const canvas = k.canvas;
    canvas.setAttribute('aria-label', 'Wolverine V4 Pro en 3D. Glissez pour tourner, molette pour zoomer, cliquez une pièce pour la régler.');
    canvas.addEventListener('webglcontextlost', () => fail('contexte WebGL perdu', true), ctl);
    canvas.addEventListener('pointerdown', (e) => (down = { x: e.clientX, y: e.clientY }), ctl);
    canvas.addEventListener('click', open, ctl);
    k.pad
      .then((p) => {
        if (ctl.signal.aborted) return;
        pad = p;
        canvas.classList.add('ready');
        let last = 0;
        off = onFrame((now) => {
          // Derrière un jeu, environ dix images par seconde : la 3D occupe la même carte graphique que lui.
          if (!document.hasFocus() && now - last < 85) return;
          last = now;
          const f = live.frame;
          if (f) p.pose(output && f.mode !== 'analysis' ? f.trace.output : f.raw);
          p.render(now);
        });
      })
      .catch((e) => fail(e));
    return () => {
      ctl.abort();
      off();
      returnPad(k, host);
    };
  });

  function open(e: MouseEvent): void {
    if (!pad || Math.hypot(e.clientX - down.x, e.clientY - down.y) > 4) return; // rotation, pas un clic
    const n = pad.pick(e.offsetX, e.offsetY);
    if (n.startsWith('stick-')) {
      app.side = n.startsWith('stick-g') ? 'left' : 'right';
      app.page = 'lab';
    } else if (/^[LR]T/.test(n)) app.page = 'triggers';
    else if (/^([ABXY]|[LR]B|M\d|vue|menu|croix)/.test(n)) app.page = 'buttons';
  }
</script>

<div class="view" bind:this={host}>
  {#if !pad}<p class="dim load">Chargement du modèle…</p>{:else}
    <div class="cams" role="group" aria-label="Point de vue">{#each cams as c (c.id)}<button class="btn" onclick={() => pad?.look(c.id, app.reducedMotion)}>{c.label}</button>{/each}</div>
  {/if}
</div>

<style>
  .view { position: relative; width: 100%; height: 100%; min-height: 260px; }
  .view :global(canvas) { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: grab; touch-action: none; transition: opacity var(--t4) var(--ease); }
  .view :global(canvas.ready) { opacity: 1; }
  .view :global(canvas:active) { cursor: grabbing; }
  .load { position: absolute; inset: 0; display: grid; place-content: center; }
  .cams { position: absolute; right: 12px; bottom: 12px; display: flex; gap: 6px; }
  .cams .btn { min-height: 28px; padding: 0 10px; font-size: 12.5px; }
</style>
