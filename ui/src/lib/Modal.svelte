<script lang="ts">
  import { onDestroy, untrack, type Snippet } from 'svelte';
  import { app } from './app.svelte';
  import type { Toast } from './types';
  import Icon from './Icon.svelte';
  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
  // Un bouton qui retire le dialogue de la page ne rend pas le focus : le navigateur ne le fait que par close().
  const open = (d: HTMLDialogElement): { destroy(): void } => {
    const back = document.activeElement as HTMLElement | null;
    d.showModal();
    return {
      destroy: () =>
        queueMicrotask(() => {
          const other = document.querySelector('dialog');
          if (other && !other.contains(back)) return; // un autre dialogue a pris la suite
          (back?.isConnected && back !== document.body ? back : document.querySelector('main'))?.focus({ preventScroll: true });
        }),
    };
  };
  // Un dialogue rend les notifications inertes : un refus ou une erreur survenus pendant qu'il est ouvert s'affichent dedans.
  const opened = untrack(() => app.toasts.at(-1)?.id ?? 0);
  let problem = $derived<Toast | undefined>(app.toasts.findLast((x) => x.id > opened && (x.level === 'error' || x.level === 'warn')));
  // Lu ici, puis le dialogue se ferme : inutile de le garder derrière. À l'instant, il n'a pas pu être lu.
  let read: { id: number; at: number } | undefined;
  $effect(() => {
    if (problem && problem.id !== read?.id) read = { id: problem.id, at: Date.now() };
  });
  onDestroy(() => {
    if (read && Date.now() - read.at > 1500) app.dismiss(read.id);
  });
</script>

<dialog use:open aria-label={title} onclose={onclose} onclick={(e) => e.target === e.currentTarget && e.currentTarget.close()}>
  <div class="in"><h2>{title}</h2>{@render children()}{#if problem}<div class="note {problem.level}" role="alert"><Icon name={problem.level} /><span>{problem.text}</span></div>{/if}
    <button class="btn ghost icon x" aria-label="Fermer" onclick={(e) => e.currentTarget.closest('dialog')?.close()}><Icon name="error" size={16} /></button></div>
</dialog>

<style>
  dialog { width: min(560px, calc(100vw - 32px)); max-height: 86vh; padding: 0; color: var(--text); background: var(--surface); border: 1px solid var(--line2); border-radius: 10px; box-shadow: 0 20px 60px var(--shade); animation: m var(--t3) var(--ease); }
  dialog::backdrop { background: #05070bb8; }
  /* En dernier dans la page : le premier champ du dialogue garde le focus à l'ouverture. */
  .x { position: absolute; top: 12px; right: 12px; }
  h2 { padding-right: 36px; }
  .in { position: relative; padding: 20px 22px; display: flex; flex-direction: column; gap: 14px; }
  .note span { min-width: 0; overflow-wrap: anywhere; }
  @keyframes m { from { opacity: 0; transform: translateY(8px) scale(0.985); } }
</style>
