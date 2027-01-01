<script lang="ts">
  import { onMount } from 'svelte';
  import { app, live, onFrame } from './app.svelte';
  import type { Camera, Pad3D } from './pad3d';

  /** `output` : montre la sortie calculée au lieu de la position reçue. */
  let { output = false, onfail }: { output?: boolean; onfail: () => void } = $props();
  let canvas: HTMLCanvasElement;
  let pad = $state.raw<Pad3D | null>(null);
  let down = { x: 0, y: 0 };
  const cams: { id: Camera; label: string }[] = [{ id: 'front', label: 'Face' }, { id: 'top', label: 'Tranche' }, { id: 'back', label: 'Dos' }];

  $effect(() => pad?.setAccent(app.settings.accent));

  onMount(() => {
    let gone = false;
    let off = (): void => {};
    const fail = (e: unknown): void => {
      if (gone) return;
      console.warn(e);
      app.toast('warn', 'Vue 3D indisponible sur ce PC : retour au dessin 2D.');
      onfail();
    };
    canvas.addEventListener('webglcontextlost', () => fail('contexte WebGL perdu'));
    // Chargé à la demande : tant que la 3D n'est pas activée, elle ne coûte ni mémoire ni démarrage.
    import('./pad3d')
      .then((m) => m.Pad3D.create(canvas))
      .then((p) => {
        if (gone) return p.dispose();
        pad = p;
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
      .catch(fail);
    return () => {
      gone = true;
      off();
      pad?.dispose();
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

<div class="view">
  <canvas bind:this={canvas} class:ready={!!pad} aria-label="Wolverine V4 Pro en 3D. Glissez pour tourner, molette pour zoomer, cliquez une pièce pour la régler." onpointerdown={(e) => (down = { x: e.clientX, y: e.clientY })} onclick={open}></canvas>
  {#if !pad}<p class="dim load">Chargement du modèle…</p>{:else}
    <div class="cams" role="group" aria-label="Point de vue">{#each cams as c (c.id)}<button class="btn" onclick={() => pad?.look(c.id, app.reducedMotion)}>{c.label}</button>{/each}</div>
  {/if}
</div>

<style>
  .view { position: relative; width: 100%; height: 100%; min-height: 260px; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: grab; touch-action: none; transition: opacity var(--t4) var(--ease); }
  canvas.ready { opacity: 1; }
  canvas:active { cursor: grabbing; }
  .load { position: absolute; inset: 0; display: grid; place-content: center; }
  .cams { position: absolute; right: 12px; bottom: 12px; display: flex; gap: 6px; }
  .cams .btn { min-height: 28px; padding: 0 10px; font-size: 12.5px; }
</style>
