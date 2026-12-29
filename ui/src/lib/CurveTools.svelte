<script lang="ts">
  import type CurveEditor from './CurveEditor.svelte';
  import Field from './Field.svelte';
  import { num, parse } from './format';
  import Icon from './Icon.svelte';
  import { CURVES } from './labels';
  import type { Curve, CurveKind } from './types';

  let { curve, editor, onedit }: { curve: Curve; editor: CurveEditor | undefined; onedit: (key: string, f: (c: Curve) => void) => void } = $props();
  let preset = $derived(!['linear', 'points', 'bezier'].includes(curve.kind));
  const coord = (i: number, axis: 'x' | 'y', s: string): void => {
    const v = parse(s);
    const p = curve.points[i];
    if (v !== null && p) editor?.move(i, axis === 'x' ? v : p.x, axis === 'y' ? v : p.y);
  };
  /** Ajoute un point au milieu du plus grand intervalle. */
  const addMid = (): void => {
    let best = 0;
    curve.points.forEach((p, i) => {
      const w = (k: number): number => (curve.points[k + 1]?.x ?? 0) - (curve.points[k]?.x ?? 0);
      if (p && i < curve.points.length - 1 && w(i) > w(best)) best = i;
    });
    const a = curve.points[best];
    const b = curve.points[best + 1];
    if (a && b) editor?.add(Number(((a.x + b.x) / 2).toFixed(3)), Number(((a.y + b.y) / 2).toFixed(3)));
  };
</script>

<label class="pick">Type<select class="select" value={curve.kind} onchange={(e) => { const k = e.currentTarget.value as CurveKind; onedit('kind', (c) => (c.kind = k)); }}>
  {#each CURVES as k (k.id)}<option value={k.id}>{k.label}</option>{/each}</select></label>
{#if preset}
  <Field label="Intensité" value={curve.strength} def={0.5} min={0} max={1} step={0.01} hint="0 % : droite linéaire." tech="Règle la courbure sans changer les extrémités : 0 reste 0 et 1 reste 1." onchange={(v) => onedit('strength', (c) => (c.strength = v))} />
{:else if curve.kind === 'bezier'}
  <p class="dim small">Déplacez les deux poignées, à la souris ou aux flèches.</p>
  <table><tbody>{#each [0, 1] as i (i)}<tr><td>Poignée {i + 1}</td>
    {#each [0, 1] as a (a)}<td><input class="input mono" aria-label="Poignée {i + 1}, {a ? 'y' : 'x'}" value={num(curve.bezier[i * 2 + a] ?? 0)} onchange={(e) => { const v = parse(e.currentTarget.value); if (v !== null && v >= 0 && v <= 1) onedit(`bz${i}${a}`, (c) => (c.bezier[i * 2 + a] = v)); e.currentTarget.value = num(curve.bezier[i * 2 + a] ?? 0); }} /></td>{/each}</tr>{/each}</tbody></table>
{:else if curve.kind === 'points'}
  <p class="dim small">Double-clic pour ajouter ou supprimer un point. Flèches pour déplacer, Suppr pour effacer.</p>
  <table>
    <thead><tr><th>Point</th><th>Entrée</th><th>Sortie</th><th></th></tr></thead>
    <tbody>{#each curve.points as p, i (i)}
      {@const end = i === 0 || i === curve.points.length - 1}
      <tr><td>{i + 1}</td>
        <td><input class="input mono" aria-label="Point {i + 1}, entrée" disabled={end} value={num(p.x)} onchange={(e) => { coord(i, 'x', e.currentTarget.value); e.currentTarget.value = num(curve.points[i]?.x ?? 0); }} /></td>
        <td><input class="input mono" aria-label="Point {i + 1}, sortie" value={num(p.y)} onchange={(e) => { coord(i, 'y', e.currentTarget.value); e.currentTarget.value = num(curve.points[i]?.y ?? 0); }} /></td>
        <td>{#if !end}<button class="btn ghost icon" aria-label="Supprimer le point {i + 1}" onclick={() => editor?.remove(i)}><Icon name="trash" size={16} /></button>{/if}</td></tr>
    {/each}</tbody>
  </table>
  <button class="btn" disabled={curve.points.length >= 16} onclick={addMid}><Icon name="plus" />Ajouter un point</button>
{/if}
<button class="btn ghost" onclick={() => onedit('raz', (c) => { c.kind = 'linear'; c.strength = 0.5; c.points = [{ x: 0, y: 0 }, { x: 0.5, y: 0.5 }, { x: 1, y: 1 }]; c.bezier = [0.4, 0.2, 0.6, 0.8]; })}><Icon name="reset" />Revenir à la droite linéaire</button>

<style>
  .pick { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .input { width: 74px; }
  td { padding: 4px 8px 4px 0; vertical-align: middle; }
</style>
