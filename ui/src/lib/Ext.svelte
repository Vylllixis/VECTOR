<script lang="ts">
  import type { Snippet } from 'svelte';
  import { api } from './api';
  import { app } from './app.svelte';
  import type { Target } from './types';
  /** Lien ouvert par Windows : navigateur pour une page, Explorateur pour un dossier. La page ne s'affiche jamais dans VECTOR. */
  let { to, children }: { to: Target; children: Snippet } = $props();
</script>

<button class="link" onclick={() => void app.run(() => api.open(to))}>{@render children()}</button>
