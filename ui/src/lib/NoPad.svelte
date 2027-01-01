<script lang="ts">
  /** Pourquoi aucune manette n'est lue, et le bouton qui règle la situation quand il y en a un. */
  import { app } from './app.svelte';
  let a = $derived(app.absent);
</script>

{#if a}<span>{a.text}</span>{#if a.act}{@const act = a.act}{' '}<button class="link" onclick={() => void app.chooseSlot(act.slot)}>{act.label}</button>{/if}{/if}
