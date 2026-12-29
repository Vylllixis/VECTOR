<script lang="ts" module>
  export type View = 'overlay' | 'input' | 'output' | 'split' | 'history' | 'density';
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import { app, live, onFrame } from './app.svelte';
  import { color, contour, fit, grid, heat, history, marker, trail, type Plot } from './draw';
  import type { Frame, Pt, StickPreview, TrailPoint } from './types';

  let { view, polar = false, trails = true, frozen = false, seconds = 1 }: { view: View; polar?: boolean; trails?: boolean; frozen?: boolean; seconds?: number } = $props();

  let canvas: HTMLCanvasElement;
  let dens: [number[], number[]] | null = null;
  let snap: { frame: Frame | null; trail: TrailPoint[] } | null = null;
  // Contours affichés : transition purement visuelle vers les contours calculés par le moteur.
  let from: StickPreview | null = null;
  let to: StickPreview | null = null;
  let t0 = 0;
  let last = '';

  $effect(() => {
    snap = frozen ? { frame: live.frame, trail: live.trail.slice() } : null;
  });
  $effect(() => {
    const p = app.previews[app.side];
    from = to && mix(performance.now());
    to = p;
    t0 = performance.now();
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
    // Rien n'a changé : aucun dessin, donc aucun coût graphique.
    const key = [view, polar, trails, seconds, canvas.clientWidth, canvas.clientHeight, devicePixelRatio, app.settings.accent, now - t0 < 260, trails || view === 'history' ? lastT : frame?.seq, frame?.raw.left.x, frame?.raw.left.y, frame?.raw.right.x, frame?.raw.right.y, frame?.mode, app.comparePreview ? 1 : 0, dens ? dens[0].length : 0].join();
    if (key === last && view !== 'density') return;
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
    panels.forEach((kind, i) => {
      const pw = split && !stacked ? w / 2 : w;
      const ph = stacked ? h / 2 : h;
      const p: Plot = { ctx, w: pw, h: ph, cx: (stacked ? 0 : i * pw) + pw / 2, cy: (stacked ? i * ph : 0) + ph / 2, r: Math.max(20, Math.min(pw, ph) / 2 - 26) };
      grid(p, polar);
      const analysis = frame?.mode === 'analysis';
      if (view === 'density') {
        if (dens) heat(p, dens[kind === 'input' ? 0 : 1], kind === 'input' ? cIn : cOut);
      }
      if (shape) {
        if (kind !== 'output') {
          contour(p, shape.inner, '#fbbf24', { fill: '#fbbf2414', width: 1 });
          contour(p, shape.limit, cIn, { dash: [4, 4], width: 1.25 });
        }
        if (kind !== 'input') {
          contour(p, shape.target, cOut, { width: 1.75 });
          if (app.comparePreview) contour(p, app.comparePreview.contours.target, '#f1f5f9', { dash: [2, 5], width: 1.25 });
        }
      }
      if (split) {
        ctx.fillStyle = '#a0aec0';
        ctx.font = '12px "Segoe UI Variable Text", "Segoe UI", sans-serif';
        ctx.textAlign = 'left';
        ctx.textBaseline = 'top';
        ctx.fillText(kind === 'input' ? 'Entrée' : 'Sortie calculée', p.cx - pw / 2 + 12, p.cy - ph / 2 + 8);
      }
      if (!frame?.connected || view === 'density') return;
      if (trails) {
        if (kind !== 'output') trail(p, pts, 1, cIn, lastT, seconds);
        if (kind !== 'input' && !analysis) trail(p, pts, 3, cOut, lastT, seconds);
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
    });
  }

  onMount(() => {
    const off = onFrame(paint);
    const id = setInterval(() => {
      if (view === 'density' && !frozen && !document.hidden) api.density(app.side).then((d) => (dens = d)).catch(() => {});
    }, 250);
    return () => {
      off();
      clearInterval(id);
    };
  });
</script>

<canvas bind:this={canvas} aria-label="Position du stick : entrée, sortie calculée et contours"></canvas>

<style>
  canvas { display: block; width: 100%; height: 100%; }
</style>
