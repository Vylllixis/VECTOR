<script lang="ts" generics="T extends string">
  interface Props { label: string; value: T; options: { id: T; label: string; hint?: string }[]; onchange: (v: T) => void }
  import { tip } from './tip';
  let { label, value, options, onchange }: Props = $props();
  let el: HTMLDivElement;
  const key = (e: KeyboardEvent): void => {
    const d = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -1 : 0;
    if (!d) return;
    e.preventDefault();
    const i = (options.findIndex((o) => o.id === value) + d + options.length) % options.length;
    const o = options[i];
    if (o) onchange(o.id);
    (el.children[i] as HTMLElement | undefined)?.focus();
  };
</script>

<div class="seg" role="radiogroup" aria-label={label} tabindex="-1" bind:this={el} onkeydown={key}>
  {#each options as o (o.id)}
    <button type="button" role="radio" aria-checked={o.id === value} tabindex={o.id === value || !options.some((x) => x.id === value) ? 0 : -1} use:tip={o.hint ?? ''} onclick={() => { if (o.id !== value) onchange(o.id); }}>{o.label}</button>
  {/each}
</div>

<style>
  .seg { display: inline-flex; flex-wrap: wrap; padding: 2px; gap: 2px; background: var(--bg); border: 1px solid var(--line); border-radius: 7px; }
  button { min-height: 26px; padding: 0 11px; border: 0; border-radius: 5px; background: none; color: var(--text2); cursor: pointer; white-space: nowrap; transition: background var(--t2), color var(--t1); }
  button:hover { color: var(--text); }
  button[aria-checked='true'] { background: var(--raised); color: var(--text); box-shadow: inset 0 0 0 1px var(--ctl); }
</style>
