<script lang="ts">
  import { app } from './app.svelte';
  import Icon from './Icon.svelte';
</script>

{#if app.mode === 'analysis'}<div class="note analysis"><Icon name="info" /><span>Mode Analyse : vos réglages sont gardés, mais pas encore appliqués à ce que vous voyez.</span><button class="btn" onclick={() => app.setMode('preview')}>Prévisualiser</button></div>{/if}

<style>
  .analysis { align-items: center; margin-bottom: 14px; flex: none; }
  span { flex: 1; }
</style>
