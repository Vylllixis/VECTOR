<script lang="ts">
  import Icon from './Icon.svelte';
  import { tip } from './tip';
  let { label, checked, hint = '', tech = '', disabled = false, onchange }: { label: string; checked: boolean; hint?: string; tech?: string; disabled?: boolean; onchange: (v: boolean) => void } = $props();
</script>

<div class="t">
  <div class="grow">
    <span class="row" style="gap:4px">{label}{#if tech}<button class="help" type="button" aria-label="Détail technique : {label}" use:tip={tech}><Icon name="info" size={14} /></button>{/if}</span>
    {#if hint}<p>{hint}</p>{/if}
  </div>
  <button class="sw" type="button" role="switch" aria-checked={checked} aria-label={label} {disabled} onclick={() => onchange(!checked)}><span></span></button>
</div>

<style>
  .t { display: flex; align-items: center; gap: 12px; padding: 8px 0; min-height: 38px; }
  p { font-size: 12.5px; color: var(--text2); }
  .help { display: grid; place-items: center; width: 22px; height: 22px; padding: 0; border: 0; background: none; color: var(--text2); cursor: pointer; }
  .sw { flex: none; width: 38px; height: 22px; padding: 2px; border-radius: 11px; border: 1px solid var(--line2); background: var(--bg); cursor: pointer; transition: background var(--t2), border-color var(--t2); }
  .sw span { display: block; width: 16px; height: 16px; border-radius: 50%; background: var(--text2); transition: transform var(--t2) var(--ease), background var(--t2); }
  .sw[aria-checked='true'] { background: var(--accent); border-color: var(--accent); }
  .sw[aria-checked='true'] span { transform: translateX(16px); background: var(--on-accent); }
  .sw:disabled { opacity: 0.45; cursor: default; }
</style>
