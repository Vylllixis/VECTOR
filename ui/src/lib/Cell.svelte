<script lang="ts">
  /** Valeur d'un tableau. Comme dans Field : une frappe non validée est signalée, Échap l'annule. */
  import { untrack } from 'svelte';
  import { app } from './app.svelte';
  import { num, parse } from './format';
  let { label, value, disabled = false, onset }: { label: string; value: number; disabled?: boolean; onset: (v: number) => void } = $props();
  let typing = $state<string | null>(null);
  let open = $derived(typing !== null);
  $effect(() => {
    if (!open) return;
    untrack(() => app.setTyping(true));
    return () => untrack(() => app.setTyping(false));
  });
  const commit = (): void => {
    const v = typing === null ? null : parse(typing);
    typing = null;
    if (v !== null) onset(v);
  };
</script>

<input class="input mono" inputmode="decimal" aria-label={label} {disabled} aria-invalid={typing !== null && parse(typing) === null} data-draft={typing !== null} value={typing ?? num(value)}
  oninput={(e) => (typing = e.currentTarget.value === num(value) ? null : e.currentTarget.value)} onblur={commit}
  onkeydown={(e) => { if (e.key === 'Enter') commit(); else if (e.key === 'Escape' && typing !== null) { e.preventDefault(); typing = null; } }} />

<style>
  input { width: 74px; }
  input[aria-invalid='true'] { color: var(--err); }
</style>
