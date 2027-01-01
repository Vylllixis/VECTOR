<script lang="ts">
  import { api } from './api';
  import { num } from './format';
  import { SIDE_LABEL } from './labels';
  import type { Profile, Pt, Side, StickPreview } from './types';
  /** Contour visé et courbe de deux profils superposés, pour chaque stick qui diffère. Calculés par le moteur. */
  let { a, b, title }: { a: Profile; b: Profile; title: string } = $props();

  interface Pair { side: Side; a: StickPreview; b: StickPreview }
  let pairs = $state.raw<Pair[]>([]);
  let turn = 0;
  $effect(() => {
    const mine = ++turn;
    const sides = (['left', 'right'] as const).filter((s) => JSON.stringify(a[s]) !== JSON.stringify(b[s]));
    void Promise.all(sides.map(async (side) => ({ side, a: await api.previewStick(a[side]), b: await api.previewStick(b[side]) })))
      // Le tableau dit déjà les différences : sans dessin, rien ne manque.
      .catch(() => [])
      .then((r) => { if (mine === turn) pairs = r.filter((p) => !p.a.errors.length && !p.b.errors.length); });
  });
  const ring = (p: Pt[]): string => p.map(([x, y], i) => `${i ? 'L' : 'M'}${(x * 100).toFixed(1)} ${(-y * 100).toFixed(1)}`).join('');
  const line = (p: Pt[]): string => p.map(([x, y], i) => `${i ? 'L' : 'M'}${(x * 200 - 100).toFixed(1)} ${(100 - y * 200).toFixed(1)}`).join('');
  /** Valeur de l'axe horizontal à 45°, stick en butée : le contour part de la droite et fait un tour complet. */
  const diagonal = ({ contours: { target } }: StickPreview): string => num(Math.abs(target[(target.length - 1) / 8]?.[0] ?? 0), 2);
</script>

{#each pairs as p (p.side)}
  <figure>
    <figcaption><b>{SIDE_LABEL[p.side]}</b> <span class="key a">Actuel</span> <span class="key b">{title}</span></figcaption>
    <div class="row">
      <svg viewBox="-148 -148 296 296" role="img" aria-label="Contour de sortie des deux profils"><path class="ax" d="M-145 0H145M0 -145V145" /><path class="a" d={ring(p.a.contours.target)} /><path class="b" d={ring(p.b.contours.target)} /></svg>
      <svg viewBox="-108 -108 216 216" role="img" aria-label="Courbe des deux profils"><path class="ax" d="M-100 -100V100H100" /><path class="a" d={line(p.a.curve)} /><path class="b" d={line(p.b.curve)} /></svg>
    </div>
    <p class="dim small">Contour à gauche, courbe à droite. En diagonale, l’axe horizontal vise <span class="mono">{diagonal(p.a)}</span> actuellement, <span class="mono">{diagonal(p.b)}</span> avec l’autre. Calculé pour un stick qui va jusqu’au bout.</p>
  </figure>
{/each}

<style>
  figure { margin: 0 0 14px; }
  .row { gap: 16px; margin: 8px 0; }
  svg { flex: 1; min-width: 0; max-height: 200px; }
  path { fill: none; stroke-width: 2; vector-effect: non-scaling-stroke; }
  .ax { stroke: var(--line2); stroke-width: 1; }
  path.a { stroke: var(--accent); }
  path.b { stroke: var(--text); stroke-dasharray: 3 4; }
  .key { margin-left: 12px; font-size: 13px; }
  .key::before { content: ''; display: inline-block; width: 18px; margin-right: 6px; vertical-align: middle; border-top: 2px solid var(--accent); }
  .key.b::before { border-top: 2px dashed var(--text); }
</style>
