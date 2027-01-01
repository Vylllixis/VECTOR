<script lang="ts">
  import { app } from './app.svelte';
  import { untrack } from 'svelte';
  import { clamp, num, parse, roundTo } from './format';
  import Icon from './Icon.svelte';
  import { tip } from './tip';

  type Unit = 'pct' | 'x' | 'deg' | 'ms' | 'raw';
  interface Props {
    label: string; value: number; def: number; min: number; max: number; lo?: number; hi?: number; step?: number; unit?: Unit;
    hint?: string; tech?: string; disabled?: boolean; onchange: (v: number) => void;
  }
  let { label, value, def, min, max, lo = min, hi = max, step = 0.001, unit = 'pct', hint = '', tech = '', disabled = false, onchange }: Props = $props();

  const id = $props.id();
  const UNIT: Record<Unit, { k: number; d: number; s: string }> = { pct: { k: 100, d: 1, s: '%' }, x: { k: 1, d: 2, s: '×' }, deg: { k: 1, d: 1, s: '°' }, ms: { k: 1, d: 1, s: 'ms' }, raw: { k: 1, d: 2, s: '' } };
  let u = $derived(UNIT[unit]);
  let shown = $derived(num(value * u.k, u.d));
  let typing = $state<string | null>(null);
  let open = $derived(typing !== null);
  $effect(() => {
    if (!open) return;
    untrack(() => app.setTyping(true));
    return () => untrack(() => app.setTyping(false));
  });
  let bad = $derived(typing !== null && parse(typing) === null);
  let modified = $derived(Math.abs(value - def) > 1e-9);

  /** `lo` et `hi` dépendent d'un autre réglage. Le curseur garde `min` et `max` : ses pas partent de `min`. */
  const set = (v: number): void => {
    const n = clamp(roundTo(clamp(v, min, max), step / 10), lo, hi);
    if (n !== value) onchange(n);
  };
  const commit = (): void => {
    const v = typing === null ? null : parse(typing);
    typing = null;
    if (v !== null) set(v / u.k);
  };
  const nudge = (e: MouseEvent, dir: number): void => set(value + dir * step * (e.shiftKey ? 10 : 1));
</script>

<div class="field" class:disabled>
  <div class="head">
    <label for={id}>{label}</label>
    {#if tech}<button class="help" type="button" aria-label="Détail technique : {label}" use:tip={`${tech}\nDéfaut : ${num(def * u.k, u.d)} ${u.s}. Maj + clic sur − ou + : pas dix fois plus grand.`}><Icon name="info" size={14} /></button>{/if}
    <span class="grow"></span>
    {#if modified}<button class="help" type="button" {disabled} aria-label="Réinitialiser {label}" use:tip={`Revenir à ${num(def * u.k, u.d)} ${u.s}`} onclick={() => { set(def); document.getElementById(id)?.focus(); }}><Icon name="reset" size={14} /></button>{/if}
    <span class="num">
      <button type="button" tabindex="-1" {disabled} aria-label="Diminuer {label}" onclick={(e) => nudge(e, -1)}><Icon name="minus" size={11} /></button>
      <input class="mono" {disabled} inputmode="decimal" aria-label="{label}, valeur exacte" aria-invalid={bad} data-draft={typing !== null} value={typing ?? shown}
        oninput={(e) => (typing = e.currentTarget.value === shown ? null : e.currentTarget.value)} onblur={commit} onfocus={(e) => e.currentTarget.select()}
        onkeydown={(e) => {
          if (e.key === 'Enter') commit();
          else if (e.key === 'Escape' && typing !== null) { e.preventDefault(); typing = null; }
          else if (e.key === 'ArrowUp' || e.key === 'ArrowDown') { e.preventDefault(); const typed = typing === null ? null : parse(typing); typing = null; set((typed === null ? value : typed / u.k) + (e.key === 'ArrowUp' ? 1 : -1) * step * (e.shiftKey ? 10 : 1)); }
        }} />
      <i>{u.s}</i>
      <button type="button" tabindex="-1" {disabled} aria-label="Augmenter {label}" onclick={(e) => nudge(e, 1)}><Icon name="plus" size={11} /></button>
    </span>
  </div>
  <input {id} type="range" {min} {max} {step} {value} {disabled} aria-valuetext="{shown} {u.s}" style="--p:{((value - min) / (max - min)) * 100}%" oninput={(e) => { const r = e.currentTarget; set(r.valueAsNumber); r.value = String(value); }} />
  {#if hint || unit === 'pct'}<p class="hint"><span>{hint}</span>{#if unit === 'pct'}<span class="mono">{num(value, 3)}</span>{/if}</p>{/if}
</div>

<style>
  .field { padding: 8px 0; }
  .disabled { opacity: 0.5; }
  .head { display: flex; align-items: center; gap: 4px; min-height: 26px; }
  .help { display: grid; place-items: center; width: 22px; height: 22px; padding: 0; border: 0; border-radius: 4px; background: none; color: var(--text2); cursor: pointer; transition: color var(--t1); }
  .help:hover { color: var(--text); }
  .num { display: inline-flex; align-items: center; height: 26px; background: var(--bg); border: 1px solid var(--ctl); border-radius: 5px; transition: border-color var(--t1); }
  .num:hover, .num:focus-within { border-color: var(--text2); }
  .num button { display: grid; place-items: center; width: 20px; height: 24px; padding: 0; border: 0; background: none; color: var(--text2); cursor: pointer; }
  .num button:hover { color: var(--text); }
  .num input { width: 46px; border: 0; background: none; text-align: right; padding: 0; font-size: 12.5px; outline: none; user-select: text; }
  .num input[aria-invalid='true'] { color: var(--err); }
  .num:focus-within { outline: 2px solid var(--accent); outline-offset: 1px; }
  i { font-style: normal; font-size: 11.5px; color: var(--text2); min-width: 16px; padding-left: 3px; }
  .hint { display: flex; justify-content: space-between; gap: 12px; font-size: 12.5px; color: var(--text2); }
  input[type='range'] { appearance: none; width: 100%; height: 22px; margin: 0; background: none; cursor: pointer; display: block; }
  input[type='range']::-webkit-slider-runnable-track { height: 3px; border-radius: 2px; background: linear-gradient(90deg, var(--accent) var(--p), var(--line) var(--p)); }
  input[type='range']::-webkit-slider-thumb { appearance: none; width: 14px; height: 14px; margin-top: -5.5px; border-radius: 50%; background: var(--text); border: 3px solid var(--bg2); box-shadow: 0 0 0 1px var(--line2); transition: transform var(--t2) var(--ease); }
  input[type='range']:hover::-webkit-slider-thumb { transform: scale(1.15); }
</style>
