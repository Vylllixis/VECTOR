<script lang="ts">
  import type { Block, Part } from './notes';
  let { blocks }: { blocks: Block[] } = $props();
</script>

{#snippet line(parts: Part[])}{#each parts as p, i (i)}{#if p.kind === 'strong'}<b>{p.text}</b>{:else if p.kind === 'code'}<code>{p.text}</code>{:else}{p.text}{/if}{/each}{/snippet}

<div class="notes sel">
  {#each blocks as b, i (i)}
    {#if b.kind === 'list'}<ul>{#each b.items as item, k (k)}<li>{@render line(item)}</li>{/each}</ul>
    {:else if b.kind === 'title'}<h4>{@render line(b.parts)}</h4>
    {:else}<p class="dim">{@render line(b.parts)}</p>{/if}
  {/each}
</div>

<style>
  .notes { display: grid; gap: 8px; font-size: 13.5px; overflow-wrap: anywhere; }
  h4 { margin: 6px 0 0; font-size: 13px; font-weight: 600; }
  ul { display: grid; gap: 6px; padding-left: 16px; list-style: disc; }
  li::marker { color: var(--accent); }
</style>
