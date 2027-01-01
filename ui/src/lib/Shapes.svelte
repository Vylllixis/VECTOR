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
  const diagonal = ({ corner: { x, y } }: StickPreview): string => `${num(x, 2)} ; ${num(y, 2)}`;
  const half = (p: StickPreview): string => num(p.curve[(p.curve.length - 1) / 2]?.[1] ?? 0, 2);
  /** Deux tracés confondus ne veulent pas dire deux réglages identiques : cela s'écrit. */
  const same = (p: Pair): string => {
    const shape = ring(p.a.contours.target) === ring(p.b.contours.target);
    const curve = line(p.a.curve) === line(p.b.curve);
    if (shape && curve) return 'Même contour et même courbe : la différence est dans le tableau.';
    return shape ? 'Le contour est le même, seule la courbe change ici.' : curve ? 'La courbe est la même, seul le contour change ici.' : '';
  };
  const free = (c: Profile, side: Side): boolean => c[side].output.kind === 'native';
</script>

{#each pairs as p (p.side)}
  <figure>
    <figcaption><b>{SIDE_LABEL[p.side]}</b> <span class="key a">Actuel</span> <span class="key b">{title}</span></figcaption>
    <div class="row">
      <svg viewBox="-148 -148 296 296" role="img" aria-label="{SIDE_LABEL[p.side]} : contours de sortie superposés"><path class="ax" d="M-145 0H145M0 -145V145" /><path class="a" d={ring(p.a.contours.target)} /><path class="b" d={ring(p.b.contours.target)} /></svg>
      <svg viewBox="-108 -108 216 216" role="img" aria-label="{SIDE_LABEL[p.side]} : courbes superposées. À mi-course, {half(p.a)} actuellement, {half(p.b)} pour {title}"><path class="ax" d="M-100 -100V100H100" /><path class="a" d={line(p.a.curve)} /><path class="b" d={line(p.b.curve)} /></svg>
    </div>
    {#if same(p)}<p class="small">{same(p)}</p>{/if}
    <p class="dim small">Contour à gauche, courbe à droite. Stick à butée ronde poussé à fond en haut à droite, sortie X ; Y : <span class="mono">{diagonal(p.a)}</span> actuellement, <span class="mono">{diagonal(p.b)}</span> pour « {title} ».{#if free(a, p.side) !== free(b, p.side)}{' '}La forme native laisse en plus passer tout ce que votre stick donne au-delà du cercle.{/if}</p>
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
  @media (forced-colors: active) { path, .key::before { forced-color-adjust: none; } path.a { stroke: Highlight; } path.b { stroke: CanvasText; } .key::before { border-color: Highlight; } .key.b::before { border-color: CanvasText; } }
</style>
