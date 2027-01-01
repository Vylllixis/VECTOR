<script lang="ts">
  /** Bouton qui dit pourquoi il est indisponible : un bouton `disabled` ne reçoit ni survol ni focus. */
  import type { Snippet } from 'svelte';
  import { app } from './app.svelte';
  import { tip } from './tip';
  let { why = '', hint = '', kind = '', label, pressed, onclick, children }: { why?: string | false; hint?: string; kind?: string; label?: string; pressed?: boolean; onclick: () => void; children: Snippet } = $props();
</script>

<button class="btn {kind}" aria-label={label} aria-pressed={pressed} aria-disabled={why ? true : undefined} use:tip={why || hint} onclick={() => (why ? app.toast('warn', why) : onclick())}>{@render children()}</button>
