<script lang="ts">
  import { app } from './app.svelte';
  import Field from './Field.svelte';
  import { clamp, num, pct, roundTo, smooth } from './format';
  import { SHAPES } from './labels';
  import type { Shape, ShapeKind } from './types';

  let { shape, def, label, only, onedit }: { shape: Shape; def: Shape; label: string; only?: ShapeKind[]; onedit: (key: string, f: (s: Shape) => void) => void } = $props();
  type Sym = 'none' | 'axes' | 'full';
  let sym = $state<Sym>('axes');
  let sel = $state(0);
  let info = $derived(SHAPES.find((s) => s.id === shape.kind));
  let n = $derived(shape.radii.length);
  /** Point choisi, toujours dans le contour actuel : annuler peut en retirer. */
  let at = $derived(sel % n);
  let svg = $state<SVGSVGElement>();
  /** Un seul arrêt de tabulation : gauche et droite changent de point, haut et bas son rayon. */
  const keys = (e: KeyboardEvent, i: number, r: number): void => {
    const turn = e.key === 'ArrowLeft' ? 1 : e.key === 'ArrowRight' ? -1 : 0;
    const d = e.key === 'ArrowUp' ? 1 : e.key === 'ArrowDown' ? -1 : 0;
    if (!turn && !d) return;
    e.preventDefault();
    if (d) return setR(i, r + d * (e.shiftKey ? 0.05 : 0.005));
    sel = (i + turn + n) % n;
    svg?.querySelectorAll<SVGElement>('.h')[sel]?.focus();
  };
  const S = 100;
  const pos = (i: number, r: number): [number, number] => [S * r * Math.cos((i / n) * 2 * Math.PI), -S * r * Math.sin((i / n) * 2 * Math.PI)];

  /** Aperçu du contour, avec la même interpolation bornée que le moteur (Shape::free_radius). */
  let outline = $derived(
    Array.from({ length: n * 8 }, (_, k) => {
      const i = Math.floor(k / 8);
      const t = (k % 8) / 8;
      const a = shape.radii[i] ?? 1;
      return `${k ? 'L' : 'M'}${pos(k / 8, a + ((shape.radii[(i + 1) % n] ?? 1) - a) * smooth(t)).map((v) => v.toFixed(1)).join(' ')}`;
    }).join('') + 'Z',
  );
  /** Indices liés par symétrie : axes = gauche/droite et haut/bas ; full = également les diagonales. */
  const twins = (i: number): number[] => {
    if (sym === 'none') return [i];
    const s = new Set([i, (n - i) % n, (n / 2 - i + n) % n, (n / 2 + i) % n]);
    if (sym === 'full' && n % 8 === 0) for (const k of [...s]) for (const t of [n / 4 - k, n / 4 + k]) s.add(((t % n) + n) % n);
    return [...s];
  };
  const setR = (i: number, r: number): void =>
    onedit('radii', (s) => {
      for (const k of twins(i)) s.radii[k] = roundTo(clamp(r, 0.05, 1.414), 0.001);
    });
  /** Change le nombre de points en ré-échantillonnant le contour actuel. */
  const resample = (m: number): void =>
    onedit('nombre', (s) => {
      const old = s.radii;
      s.radii = Array.from({ length: m }, (_, i) => {
        const x = (i / m) * old.length;
        const a = old[Math.floor(x) % old.length] ?? 1;
        const b = old[(Math.floor(x) + 1) % old.length] ?? 1;
        return roundTo(a + (b - a) * smooth(x % 1), 0.001);
      });
      sel = 0;
    });
  const drag = (e: PointerEvent, i: number): void => {
    e.preventDefault();
    sel = i;
    const el = e.currentTarget as SVGElement;
    const svg = el.closest('svg') as SVGSVGElement;
    el.setPointerCapture(e.pointerId);
    const mv = (ev: PointerEvent): void => {
      const m = svg.getScreenCTM();
      if (!m) return;
      const p = new DOMPoint(ev.clientX, ev.clientY).matrixTransform(m.inverse());
      const t = (i / n) * 2 * Math.PI;
      setR(i, (p.x * Math.cos(t) - p.y * Math.sin(t)) / S);
    };
    el.addEventListener('pointermove', mv);
    el.addEventListener('lostpointercapture', () => el.removeEventListener('pointermove', mv), { once: true });
  };
</script>

<label class="pick">{label}
  <select class="select" value={shape.kind} onchange={(e) => { const k = e.currentTarget.value as ShapeKind; onedit('kind', (s) => (s.kind = k)); }}>
    {#each SHAPES.filter((s) => !only || only.includes(s.id) || s.id === shape.kind) as s (s.id)}<option value={s.id}>{s.label}</option>{/each}
  </select>
</label>
<p class="dim small">{info?.hint}.</p>

{#if shape.kind === 'hybrid'}
  <Field label="Part de carré" value={shape.hybrid} def={def.hybrid} min={0} max={1} step={0.01}
    hint={`Diagonale : ${num(1 + shape.hybrid * (Math.SQRT2 - 1), 3)} de norme, soit ${num((1 + shape.hybrid * (Math.SQRT2 - 1)) / Math.SQRT2, 3)} par axe.`}
    tech={'Le pourcentage p mélange les deux rayons dans chaque direction : R(θ) = (1 − p) × 1 + p × 1/max(|cos θ|, |sin θ|). À 0 %, la norme maximale vaut 1 partout (cercle). À 100 %, chaque axe peut atteindre 1 (carré) et la norme vaut 1,414 en diagonale. Les directions cardinales ne changent jamais.'}
    onchange={(v) => onedit('hybrid', (s) => (s.hybrid = v))} />
  <div class="row marks">{#each [0, 0.25, 0.5, 0.75, 1] as p (p)}<button class="btn" aria-pressed={Math.abs(shape.hybrid - p) < 0.001} onclick={() => onedit(`repere${p}`, (s) => (s.hybrid = p))}>{pct(p, 0)}</button>{/each}</div>
{:else if shape.kind === 'roundedSquare'}
  <Field label="Rayon des coins" value={shape.corner} def={def.corner} min={0} max={1} step={0.01} tech="0 % donne un carré, 100 % un cercle. Les bords droits se raccordent à un arc de ce rayon." onchange={(v) => onedit('corner', (s) => (s.corner = v))} />
{:else if shape.kind === 'ellipse'}
  <Field label="Demi-axe horizontal" value={shape.a} def={def.a} min={0.1} max={1} step={0.01} onchange={(v) => onedit('a', (s) => (s.a = v))} />
  <Field label="Demi-axe vertical" value={shape.b} def={def.b} min={0.1} max={1} step={0.01} onchange={(v) => onedit('b', (s) => (s.b = v))} />
{:else if shape.kind === 'superellipse'}
  <Field label="Exposant" value={shape.n} def={def.n} min={0.5} max={20} step={0.1} unit="raw" hint="1 : losange. 2 : cercle. Au-delà : vers le carré." tech="Contour |x|ⁿ + |y|ⁿ = 1. Sous 1, les côtés se creusent." onchange={(v) => onedit('n', (s) => (s.n = v))} />
{:else if shape.kind === 'free'}
  <svg viewBox="-150 -150 300 300" role="group" aria-label="Rayon maximal par angle. Gauche et droite changent de point, haut et bas son rayon." bind:this={svg}>
    <circle r={S} class="g" /><path class="g" d="M-145 0H145M0 -145V145M-100 -100H100V100H-100Z" />
    <path class="shape" d={outline} />
    {#each shape.radii as r, i (i)}
      {@const p = pos(i, r)}
      <circle class="h" class:sel={twins(at).includes(i)} cx={p[0]} cy={p[1]} r="6" tabindex={i === at ? 0 : -1} role="slider" aria-label="Rayon à {num((i / n) * 360, 1)}°" aria-valuemin={0.05} aria-valuemax={1.414} aria-valuenow={r} aria-valuetext={num(r, 3)}
        onpointerdown={(e) => drag(e, i)} onfocus={() => (sel = i)}
        onkeydown={(e) => keys(e, i, r)} />
    {/each}
  </svg>
  <Field label="Rayon à {num((at / n) * 360, 1)}°" value={shape.radii[at] ?? 1} def={1} min={0.05} max={1.414} step={0.005} tech="Rayon maximal dans cette direction. Entre deux points, l’interpolation reste entre leurs deux valeurs et se referme sans saut à 0°/360°. Chaque axe reste limité à 1." onchange={(v) => setR(at, v)} />
  <div class="row wrap">
    <label class="pick grow">Symétrie<select class="select" bind:value={sym}><option value="none">Aucune</option><option value="axes">2 axes</option><option value="full">4 axes</option></select></label>
    <label class="pick">Points<select class="select" value={n} onchange={(e) => resample(Number(e.currentTarget.value))}>{#each [...new Set([8, 16, 24, 32, n])].sort((a, b) => a - b) as k (k)}<option value={k}>{k}</option>{/each}</select></label>
  </div>
{/if}
{#if app.errors.length === 0 && ['square', 'hybrid', 'free'].includes(shape.kind) && !only}
  <p class="dim small">La limite d’un axe et la norme sont deux choses distinctes : ici, la norme peut dépasser 1 en diagonale alors que chaque axe reste entre −1 et 1.</p>
{/if}

<style>
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 4px 0; }
  .marks { padding-bottom: 6px; gap: 4px; }
  .marks .btn { flex: 1; padding: 0 2px; min-height: 28px; font-size: 12.5px; }
  svg { width: 100%; max-height: 260px; touch-action: none; }
  .g { fill: none; stroke: var(--line); vector-effect: non-scaling-stroke; }
  .shape { fill: color-mix(in srgb, var(--out) 12%, transparent); stroke: var(--out); stroke-width: 1.75; }
  .h { fill: var(--bg2); stroke: var(--text2); stroke-width: 1.5; cursor: grab; }
  .h.sel { stroke: var(--text); fill: var(--out); }
</style>
