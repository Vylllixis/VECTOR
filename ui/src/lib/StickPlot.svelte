<script lang="ts" module>
  export type View = 'overlay' | 'input' | 'output' | 'split' | 'history' | 'density' | 'pad3d';
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import { app, live, onFrame } from './app.svelte';
  import { color, contour, fit, grid, heat, history, mapArt, marker, mesh, probe, trail, zones, type MapArt, type Plot } from './draw';
  import { signed } from './format';
  import { describe } from './response';
  import type { Frame, Pt, StickPreview, TrailPoint, Vec2 } from './types';

  let { view, polar = false, trails = true, frozen = false, seconds = 1, plain = false }: { view: View; polar?: boolean; trails?: boolean; frozen?: boolean; seconds?: number; /** Entrée seule, sans la réponse du profil. */ plain?: boolean } = $props();

  let canvas: HTMLCanvasElement;
  let dens: [number[], number[]] | null = null;
  let snap: { frame: Frame | null; trail: TrailPoint[] } | null = null;
  // Contours affichés : transition purement visuelle vers les contours calculés par le moteur.
  let from: StickPreview | null = null;
  let to: StickPreview | null = null;
  let t0 = 0;
  let last = '';
  let art: MapArt | null = null;
  let artId = 0;
  /** Fond déjà dessiné, et ce dont il dépend : il ne change qu'avec un réglage ou la taille du graphique. */
  const back = document.createElement('canvas');
  let backDeps: unknown[] = [];
  /** Souris au-dessus du graphique, en pixels du canevas. */
  let mouse: { x: number; y: number } | null = null;
  /** Position sondée au clavier, en coordonnées du stick. */
  let aim = $state.raw<Vec2 | null>(null);
  /** Densité reçue, comptée pour redessiner. */
  let densId = 0;
  const ARROWS: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };
  const still = $derived(view === 'density' || view === 'history');
  const spoken = $derived.by(() => {
    if (!aim || !app.map || still) return '';
    const out = app.map.sample(aim);
    return `Stick ${signed(aim.x)}, ${signed(aim.y)}. Sortie ${signed(out.x)}, ${signed(out.y)}. ${describe(app.map.zoneAt(aim), out)}.`;
  });
  function keys(e: KeyboardEvent): void {
    if (e.ctrlKey || e.altKey || still) return;
    const d = ARROWS[e.key];
    if (d) {
      const step = e.shiftKey ? 0.01 : 0.05;
      const move = (v: number, k: number): number => Math.max(-1, Math.min(1, Math.round((v + k * step) * 100) / 100));
      aim = aim ? { x: move(aim.x, d[0]), y: move(aim.y, d[1]) } : { x: 0, y: 0 };
    } else if (e.key === 'Escape' && aim) aim = null;
    else return;
    e.preventDefault();
  }

  $effect(() => {
    snap = frozen ? { frame: live.frame, trail: live.trail.slice() } : null;
  });
  $effect(() => {
    const p = app.previews[app.side];
    from = to && mix(performance.now());
    to = p;
    t0 = performance.now();
  });

  // La carte suit le réglage affiché, le stick choisi et l'écoute du profil B.
  $effect(() => {
    void app.previews;
    void app.listeningB;
    void app.side;
    void app.refreshMap();
  });
  $effect(() => {
    art = app.map && mapArt(app.map);
    artId++;
  });

  const lerp = (a: Pt[], b: Pt[], k: number): Pt[] => b.map((q, i) => [(a[i]?.[0] ?? q[0]) * (1 - k) + q[0] * k, (a[i]?.[1] ?? q[1]) * (1 - k) + q[1] * k]);
  function mix(now: number): StickPreview | null {
    if (!to) return null;
    const x = app.reducedMotion || !from ? 1 : Math.min(1, (now - t0) / 200);
    if (x >= 1 || !from) return to;
    const k = 1 - (1 - x) ** 3;
    const a = from.contours;
    const b = to.contours;
    return { ...to, contours: { inner: lerp(a.inner, b.inner, k), limit: lerp(a.limit, b.limit, k), target: lerp(a.target, b.target, k) } };
  }

  function paint(now: number): void {
    const frame = snap ? snap.frame : live.frame;
    const pts = snap ? snap.trail : live.trail;
    const lastT = frame?.t ?? 0;
    // Une trajectoire finit de s'effacer après le dernier point ; ensuite, le temps ne change plus l'image.
    const moving = (trails || view === 'history') && lastT - (pts.at(-1)?.[0] ?? -Infinity) < (view === 'history' ? 5 : seconds) + 0.1;
    // Rien n'a changé : aucun dessin, donc aucun coût graphique.
    const key = [view, polar, trails, seconds, canvas.clientWidth, canvas.clientHeight, devicePixelRatio, app.settings.accent, now - t0 < 260 ? now : 0, frame?.connected, moving ? lastT : `s${frame?.seq}`, frame?.raw.left.x, frame?.raw.left.y, frame?.raw.right.x, frame?.raw.right.y, frame?.mode, app.comparePreview ? 1 : 0, artId, mouse?.x, mouse?.y, aim?.x, aim?.y, view === 'density' ? densId : 0].join();
    if (key === last) return;
    last = key;
    const f = fit(canvas);
    if (!f) return;
    const { ctx, w, h } = f;
    const cIn = color('--accent');
    const cOut = color('--out');
    if (view === 'history') {
      history(ctx, w, h, pts, lastT, 5, { input: cIn, output: cOut }, { input: true, output: frame?.mode !== 'analysis' });
      return;
    }
    const shape = mix(now)?.contours;
    const split = view === 'split' || view === 'density';
    const panels: ('both' | 'input' | 'output')[] = split ? ['input', 'output'] : [view === 'input' ? 'input' : view === 'output' ? 'output' : 'both'];
    const stacked = split && h > w;
    const plots = panels.map((kind, i): [typeof kind, Plot] => {
      const pw = split && !stacked ? w / 2 : w;
      const ph = stacked ? h / 2 : h;
      return [kind, { ctx, w: pw, h: ph, cx: (stacked ? 0 : i * pw) + pw / 2, cy: (stacked ? i * ph : 0) + ph / 2, r: Math.max(20, Math.min(pw, ph) / 2 - 26) }];
    });
    const other = app.comparePreview;
    const background = (kind: 'both' | 'input' | 'output', p: Plot): void => {
      grid(p, polar);
      if (art && shape && !plain && view !== 'density') {
        if (kind !== 'output') zones(p, art, shape.limit, kind === 'input');
        else mesh(p, art, cOut);
      }
      if (view === 'density' && dens) heat(p, dens[kind === 'input' ? 0 : 1], kind === 'input' ? cIn : cOut);
      if (shape) {
        if (kind !== 'output') {
          contour(p, shape.limit, cIn, { dash: [4, 4], width: 1.25 });
        }
        if (kind !== 'input') {
          contour(p, shape.target, cOut, { width: 1.75 });
          if (other) contour(p, other.contours.target, '#f1f5f9', { dash: [2, 5], width: 1.25 });
        }
      }
      if (split) {
        const { ctx } = p;
        ctx.fillStyle = '#a0aec0';
        ctx.font = '12px "Segoe UI Variable Text", "Segoe UI", sans-serif';
        ctx.textAlign = 'left';
        ctx.textBaseline = 'top';
        ctx.fillText(kind === 'input' ? 'Entrée' : 'Sortie calculée', p.cx - p.w / 2 + 12, p.cy - p.h / 2 + 8);
      }
    };
    const deps = [view, polar, canvas.width, canvas.height, stacked, devicePixelRatio, cIn, cOut, art, shape, other, view === 'density' ? dens : null];
    if (deps.some((d, i) => d !== backDeps[i])) {
      backDeps = deps;
      const b = back.getContext('2d');
      if (!b) return;
      back.width = canvas.width; // efface aussi
      back.height = canvas.height;
      b.setTransform(ctx.getTransform());
      for (const [kind, p] of plots) background(kind, { ...p, ctx: b });
    }
    ctx.save();
    ctx.resetTransform();
    ctx.drawImage(back, 0, 0);
    ctx.restore();
    const analysis = frame?.mode === 'analysis';
    const alone = view === 'output' && !!aim; // au clavier, le point doit se voir même sans l'entrée
    for (const [kind, p] of plots) {
      if (!frame?.connected || view === 'density') {
        if (kind !== 'output' || alone) look(p, cIn, cOut);
        continue;
      }
      if (trails) {
        if (kind !== 'output') trail(p, pts, 1, cIn, lastT, seconds);
        if (kind !== 'input' && !analysis) trail(p, pts, 3, cOut, lastT, seconds, 2.5);
      }
      const s = frame.trace[app.side];
      if (kind === 'both' && !analysis) {
        ctx.strokeStyle = '#a0aec0';
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(p.cx + s.raw.x * p.r, p.cy - s.raw.y * p.r);
        ctx.lineTo(p.cx + s.output.x * p.r, p.cy - s.output.y * p.r);
        ctx.stroke();
      }
      if (kind !== 'input' && !analysis) marker(p, s.output, 'diamond', cOut);
      if (kind !== 'output') marker(p, s.raw, 'ring', cIn);
      if (kind !== 'input' && frame.observed) marker(p, frame.observed[app.side], 'cross', color('--ok'));
      if (kind !== 'output' || alone) look(p, cIn, cOut);
    }
  }

  /** Sonde : ce que donnerait le stick à l'endroit pointé, sans manette. */
  function look(p: Plot, input: string, output: string): void {
    if (!app.map || view === 'density') return;
    const at = aim ?? (mouse && { x: (mouse.x - p.cx) / p.r, y: (p.cy - mouse.y) / p.r });
    if (!at) return;
    if (Math.abs(at.x) > 1 || Math.abs(at.y) > 1) return;
    const out = app.map.sample(at);
    probe(p, at, out, [`Stick   ${signed(at.x)}  ${signed(at.y)}`, `Sortie  ${signed(out.x)}  ${signed(out.y)}`, describe(app.map.zoneAt(at), out)], { input, output });
  }

  onMount(() => {
    const off = onFrame(paint);
    // Carte graphique redémarrée, après une veille par exemple : le fond gardé est vide, il faut le refaire.
    const redo = (): void => void ((backDeps = []), (last = ''));
    for (const c of [canvas, back]) c.addEventListener('contextrestored', redo);
    const id = setInterval(() => {
      if (view === 'density' && !frozen && !app.minimized) api.density(app.side).then((d) => ((dens = d), densId++)).catch(() => {});
    }, 250);
    return () => {
      off();
      clearInterval(id);
    };
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_interactive_element_to_noninteractive_role -->
<canvas bind:this={canvas} tabindex={still ? undefined : 0} role={still ? 'img' : 'application'} aria-label={view === 'history' ? 'Historique des axes sur cinq secondes' : view === 'density' ? 'Densité des positions du stick' : 'Graphique du stick. Les flèches déplacent un point pour lire la sortie calculée, avec Maj pour avancer finement. Échap l’efface.'} onkeydown={keys} onblur={() => (aim = null)} onpointermove={(e) => ((mouse = { x: e.offsetX, y: e.offsetY }), (aim = null))} onpointerleave={() => (mouse = null)}></canvas>
<span class="spoken" aria-live="polite">{spoken}</span>

<style>
  canvas { display: block; width: 100%; height: 100%; }
  canvas:focus-visible { outline-offset: -2px; }
  .spoken { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
