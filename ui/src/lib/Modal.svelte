<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
  const open = (d: HTMLDialogElement): void => d.showModal();
</script>

<dialog use:open aria-label={title} onclose={onclose} onclick={(e) => e.target === e.currentTarget && e.currentTarget.close()}>
  <div class="in"><h2>{title}</h2>{@render children()}</div>
</dialog>

<style>
  dialog { width: min(560px, calc(100vw - 32px)); max-height: 86vh; padding: 0; color: var(--text); background: var(--surface); border: 1px solid var(--line2); border-radius: 10px; box-shadow: 0 20px 60px #000a; animation: m var(--t3) var(--ease); }
  dialog::backdrop { background: #05070bb8; }
  .in { padding: 20px 22px; display: flex; flex-direction: column; gap: 14px; }
  @keyframes m { from { opacity: 0; transform: translateY(8px) scale(0.985); } }
</style>
