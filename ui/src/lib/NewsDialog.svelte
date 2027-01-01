<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from './app.svelte';
  import Modal from './Modal.svelte';
  import { versions } from './notes';
  import Notes from './Notes.svelte';
  let { onclose }: { onclose: () => void } = $props();
  onMount(() => {
    if (app.settings.seenVersion !== app.version) void app.saveSettings({ seenVersion: app.version });
  });
  // Le journal est livré avec VECTOR : lisible sans connexion, et chargé seulement ici.
  const log = import('../../../CHANGELOG.md?raw').then((m) => versions(m.default));
  const day = (d: string): string => new Date(`${d}T12:00`).toLocaleDateString('fr-FR', { dateStyle: 'long' });
</script>

<Modal title="Nouveautés" {onclose}>
  {#await log then all}
    {#each all as v, i (v.version)}
      <details open={i === 0}><summary><b>VECTOR {v.version}</b> <span class="dim small">{day(v.date)}{v.version === app.version ? ', votre version' : ''}</span></summary><Notes blocks={v.blocks} /></details>
    {/each}
  {/await}
</Modal>

<style>
  details { border-top: 1px solid var(--line); padding-top: 12px; }
  summary { cursor: pointer; margin-bottom: 8px; }
</style>
