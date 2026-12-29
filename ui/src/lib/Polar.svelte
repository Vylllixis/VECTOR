<script lang="ts">
  import { num } from './format';
  /** Rayon maximal atteint par secteur de 10°, comparé au cercle unité. */
  let { sectors }: { sectors: number[] } = $props();
  const wedge = (i: number, r: number): string => {
    const n = sectors.length;
    const a = (k: number): string => `${(100 * r * Math.cos((k / n) * 2 * Math.PI)).toFixed(1)} ${(-100 * r * Math.sin((k / n) * 2 * Math.PI)).toFixed(1)}`;
    return `M0 0L${a(i)}L${a(i + 1)}Z`;
  };
</script>

<svg viewBox="-146 -146 292 292" role="img" aria-label="Rayon maximal par direction">
  {#each sectors as r, i (i)}{#if r > 0}<path class="w" d={wedge(i, r)}><title>{i * 10}° à {i * 10 + 10}° : {num(r)}</title></path>{/if}{/each}
  <circle r="100" /><path class="ax" d="M-142 0H142M0 -142V142" />
</svg>

<style>
  svg { width: 100%; height: 100%; }
  .w { fill: color-mix(in srgb, var(--accent) 30%, transparent); stroke: var(--accent); stroke-width: 0.75; }
  circle { fill: none; stroke: var(--text); stroke-dasharray: 4 4; }
  .ax { stroke: var(--line2); }
</style>
