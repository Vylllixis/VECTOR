<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';
  let { title, id, open = false, summary = '', children }: { title: string; id?: string; open?: boolean; summary?: string; children: Snippet } = $props();
</script>

<details {id} {open}>
  <summary><span class="ch"><Icon name="chevron" size={14} /></span><b>{title}</b><span class="dim small">{summary}</span></summary>
  <div class="in">{@render children()}</div>
</details>

<style>
  details { border-bottom: 1px solid var(--line); }
  summary { display: flex; align-items: center; gap: 8px; min-height: 44px; padding: 0 16px; cursor: pointer; list-style: none; transition: background var(--t1); }
  summary:hover { background: var(--surface); }
  summary:focus-visible { outline-offset: -2px; }
  b { font-weight: 600; }
  .dim { margin-left: auto; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ch { display: grid; color: var(--text2); transition: transform var(--t3) var(--ease); }
  details[open] .ch { transform: rotate(90deg); }
  .in { padding: 2px 16px 14px; }
  details[open] .in { animation: s var(--t3) var(--ease); }
  @keyframes s { from { opacity: 0; transform: translateY(-4px); } }
</style>
