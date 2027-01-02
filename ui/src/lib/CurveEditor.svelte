<script lang="ts">
  import { onMount } from 'svelte';
  import { onFrame } from './app.svelte';
  import { clamp, num, roundTo } from './format';
  import type { Curve, Pt } from './types';

  interface Props { curve: Curve; samples: Pt[]; compare?: Pt[] | null; marker: () => { x: number; y: number } | null; xLabel?: string; onedit?: ((key: string, f: (c: Curve) => void) => void) | undefined }
  let { curve, samples, compare = null, marker, xLabel = 'Course du stick, après la zone morte', onedit }: Props = $props();

  const S = 400;
  const MIN_DX = 0.005;
  let svg: SVGSVGElement;
  let dot: SVGGElement;
  let selected = $state(-1);
  const path = (p: Pt[]): string => p.map(([x, y], i) => `${i ? 'L' : 'M'}${(x * S).toFixed(2)} ${((1 - y) * S).toFixed(2)}`).join('');
  let bz = $derived(curve.bezier);

  const at = (e: { clientX: number; clientY: number }): { x: number; y: number } => {
    const m = svg.getScreenCTM();
    if (!m) return { x: 0, y: 0 };
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m.inverse());
    return { x: roundTo(clamp(p.x / S, 0, 1), 0.001), y: roundTo(clamp(1 - p.y / S, 0, 1), 0.001) };
  };
  export function move(i: number, x: number, y: number): void {
    onedit?.(`point${i}`, (c) => {
      const p = c.points[i];
      if (!p) return;
      const a = c.points[i - 1];
      const b = c.points[i + 1];
      // Extrémités fixées en x ; les autres points restent entre leurs voisins.
      p.x = !a ? 0 : !b ? 1 : roundTo(clamp(x, a.x + MIN_DX, b.x - MIN_DX), 0.001);
      p.y = roundTo(clamp(y, 0, 1), 0.001);
    });
  }
  export function add(x: number, y: number): void {
    onedit?.('ajout', (c) => {
      if (c.points.length >= 16 || c.points.some((p) => Math.abs(p.x - x) < MIN_DX)) return;
      c.points = [...c.points, { x, y }].sort((a, b) => a.x - b.x);
      selected = c.points.findIndex((p) => p.x === x);
    });
  }
  export function remove(i: number): void {
    if (i > 0 && i < curve.points.length - 1) onedit?.('suppression', (c) => void c.points.splice(i, 1));
    selected = -1;
  }
  const handle = (i: number, x: number, y: number): void =>
    onedit?.(`bezier${i}`, (c) => {
      c.bezier[i * 2] = roundTo(clamp(x, 0, 1), 0.001);
      c.bezier[i * 2 + 1] = roundTo(clamp(y, 0, 1), 0.001);
    });
  const drag = (e: PointerEvent, f: (x: number, y: number) => void): void => {
    e.preventDefault();
    e.stopPropagation();
    const el = e.currentTarget as SVGElement;
    el.focus();
    el.setPointerCapture(e.pointerId);
    const mv = (ev: PointerEvent): void => {
      const p = at(ev);
      f(p.x, p.y);
    };
    const up = (): void => {
      el.removeEventListener('pointermove', mv);
      el.removeEventListener('pointerup', up);
      el.removeEventListener('pointercancel', up);
    };
    el.addEventListener('pointermove', mv);
    el.addEventListener('pointerup', up);
    el.addEventListener('pointercancel', up);
  };
  const arrows = (e: KeyboardEvent, x: number, y: number, f: (x: number, y: number) => void): void => {
    const s = e.shiftKey ? 0.05 : 0.005;
    const d: Record<string, [number, number]> = { ArrowLeft: [-s, 0], ArrowRight: [s, 0], ArrowUp: [0, s], ArrowDown: [0, -s] };
    const v = d[e.key];
    if (!v) return;
    e.preventDefault();
    f(x + v[0], y + v[1]);
  };
  onMount(() =>
    onFrame(() => {
      const m = marker();
      dot.style.display = m ? '' : 'none';
      if (m) dot.setAttribute('transform', `translate(${clamp(m.x, 0, 1) * S} ${(1 - clamp(m.y, 0, 1)) * S})`);
    }),
  );
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<svg bind:this={svg} viewBox="-40 -14 {S + 56} {S + 54}" role="group" aria-label="Éditeur de courbe"
  ondblclick={(e) => { if (curve.kind === 'points') { const p = at(e); add(p.x, p.y); } }}>
  {#each [0, 0.25, 0.5, 0.75, 1] as g (g)}
    <path class="grid" d="M{g * S} 0V{S}M0 {g * S}H{S}" />
    <text x={g * S} y={S + 23} text-anchor="middle">{num(g, 2)}</text>
    {#if g}<text x="-7" y={(1 - g) * S + 4} text-anchor="end">{num(g, 2)}</text>{/if}
  {/each}
  <text class="lab" x={S / 2} y={S + 38} text-anchor="middle">{xLabel}</text>
  <path class="ref" d="M0 {S}L{S} 0" />
  {#if compare}<path class="cmp" d={path(compare)} />{/if}
  <path class="curve" d={path(samples)} />
  {#if curve.kind === 'bezier'}
    <path class="arm" d="M0 {S}L{bz[0] * S} {(1 - bz[1]) * S}M{S} 0L{bz[2] * S} {(1 - bz[3]) * S}" />
    {#each [0, 1] as i (i)}
      {@const x = bz[i * 2] ?? 0}{@const y = bz[i * 2 + 1] ?? 0}
      <circle class="pt" cx={x * S} cy={(1 - y) * S} r="9" tabindex="0" role="slider" aria-label="Poignée {i + 1}" aria-valuenow={y} aria-valuetext="x {num(x)}, y {num(y)}"
        onpointerdown={(e) => drag(e, (a, b) => handle(i, a, b))} onkeydown={(e) => arrows(e, x, y, (a, b) => handle(i, a, b))} />
    {/each}
  {:else if curve.kind === 'points'}
    {#each curve.points as p, i (i)}
      <circle class="pt" class:sel={i === selected} cx={p.x * S} cy={(1 - p.y) * S} r="9" tabindex="0" role="slider" aria-label="Point {i + 1}" aria-valuenow={p.y} aria-valuetext="x {num(p.x)}, y {num(p.y)}"
        onpointerdown={(e) => { selected = i; drag(e, (a, b) => move(i, a, b)); }} onfocus={() => (selected = i)} ondblclick={(e) => { e.stopPropagation(); remove(i); }}
        onkeydown={(e) => (e.key === 'Delete' ? remove(i) : arrows(e, p.x, p.y, (a, b) => move(i, a, b)))} />
    {/each}
  {/if}
  <g bind:this={dot} class="dot"><path d="M0 -9V9M-9 0H9" /><circle r="4.500" /></g>
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; touch-action: none; }
  .grid { stroke: var(--grid); stroke-width: 1; vector-effect: non-scaling-stroke; }
  .ref { stroke: var(--line2); stroke-dasharray: 5 5; vector-effect: non-scaling-stroke; }
  .cmp { fill: none; stroke: var(--text); stroke-dasharray: 2 5; vector-effect: non-scaling-stroke; }
  .curve { fill: none; stroke: var(--out); stroke-width: 2.25; vector-effect: non-scaling-stroke; }
  .arm { stroke: var(--text2); vector-effect: non-scaling-stroke; }
  .pt { fill: var(--bg2); stroke: var(--text); stroke-width: 2; cursor: grab; transition: r var(--t2) var(--ease), fill var(--t2); }
  .pt:hover { r: 11px; }
  .pt.sel { fill: var(--text); }
  .dot { pointer-events: none; }
  .dot path { stroke: var(--accent); stroke-width: 1.5; }
  .dot circle { fill: var(--bg); stroke: var(--accent); stroke-width: 2; }
  text { fill: var(--text2); font: 12px var(--mono); }
  .lab { font-family: var(--ui); font-size: 12.5px; }
</style>
