<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { num } from '../lib/format';
  import type { Press } from '../lib/types';
  import AnalysisNote from '../lib/AnalysisNote.svelte';
  import { app } from '../lib/app.svelte';
  import Icon from '../lib/Icon.svelte';
  import { BUTTONS } from '../lib/labels';
  let raw = $derived(app.view?.raw.buttons ?? 0);
  let out = $derived(app.view?.trace.output.buttons ?? 0);
  let changed = $derived(app.draft.buttons.filter((t, i) => t !== i).length);
  /** Boutons qu'aucune source n'émet plus. */
  let lost = $derived(BUTTONS.filter((_, i) => !app.draft.buttons.includes(i)).map((b) => b.name));
  let presses = $state.raw<Press[]>([]);
  let quick = $derived(BUTTONS.flatMap((b, i) => (presses[i]?.quick ? [{ name: b.name, ...presses[i] }] : [])));
  const count = async (): Promise<void> => {
    if (!app.minimized) presses = (await app.run(() => api.presses())) ?? presses;
  };
  onMount(() => {
    void count();
    const id = setInterval(count, 500);
    return () => clearInterval(id);
  });
</script>

<div class="page">
  <header>
    <div class="grow"><h1>Boutons</h1><p>Un bouton en remplace un autre. Pas de macro, de répétition automatique ni d’enchaînement.</p></div>
    <button class="btn" disabled={!changed} onclick={() => app.edit('boutons.raz', (p) => (p.buttons = p.buttons.map((_, i) => i)))}><Icon name="reset" />Rétablir l’ordre d’origine</button>
  </header>
  <AnalysisNote />
  {#if app.mode === 'simulation'}<p class="note sim"><Icon name="info" /><span>Simulation : ces états et ces appuis viennent du signal de test, pas d’un bouton.</span></p>{/if}
  <div class="cols">
    <table>
      <thead><tr><th>Bouton physique</th><th>État</th><th>Appuis</th><th>Devient</th><th></th></tr></thead>
      <tbody>
        {#each BUTTONS as b, i (b.bit)}
          <tr>
            <td>{b.name}</td>
            <td><span class="led" class:on={raw & b.bit}>{raw & b.bit ? 'Pressé' : 'Relâché'}</span></td>
            <td class="mono" class:warn={presses[i]?.quick}>{presses[i]?.count ?? 0}</td>
            <td><select class="select" aria-label="{b.name} devient" value={app.draft.buttons[i] ?? -1} onchange={(e) => { const v = Number(e.currentTarget.value); app.edit(`bouton${i}`, (p) => (p.buttons[i] = v < 0 ? null : v)); }}>
              {#each BUTTONS as t, k (t.bit)}<option value={k}>{t.name}{k === i ? ' (origine)' : ''}</option>{/each}<option value={-1}>Désactivé</option></select></td>
            <td>{#if app.draft.buttons[i] !== i}<button class="btn ghost icon" aria-label="Rétablir {b.name}" onclick={() => app.edit(`bouton${i}`, (p) => (p.buttons[i] = i))}><Icon name="reset" size={16} /></button>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <div class="stack">
      <div><h2>Sortie calculée</h2><div class="row wrap chips">{#each BUTTONS as b (b.bit)}<span class="chip" class:on={out & b.bit}>{b.label}</span>{/each}</div></div>
      {#if lost.length}<div class="note warn"><Icon name="warn" /><span>Plus aucun bouton ne donne : {lost.join(', ')}. Avec la sortie, le jeu ne {lost.length > 1 ? 'les' : 'le'} recevra plus.</span></div>{/if}
      <div class="section">
        <h2>Un bouton s’appuie deux fois ?</h2>
        <p>Appuyez une vingtaine de fois sur un bouton, un appui à la fois, et comparez avec la colonne Appuis. VECTOR signale tout réappui moins de 30 ms après un relâchement.</p>
        {#if quick.length}<div class="note warn"><Icon name="warn" /><div>{#each quick as q (q.name)}<p><b>{q.name}</b> : {q.quick} réappui{q.quick > 1 ? 's' : ''} très rapide{q.quick > 1 ? 's' : ''}, au plus court {num(q.shortestMs ?? 0, 0)} ms.</p>{/each}<p>Si vous n’avez appuyé qu’une fois, le contact rebondit : c’est le signe d’un bouton usé. VECTOR le constate, il ne le corrige pas.</p></div></div>{/if}
        <button class="btn" onclick={() => app.run(async () => { await api.resetPresses(); await count(); })}><Icon name="reset" />Recompter depuis zéro</button>
      </div>
      <div class="section">
        <h2>Boutons supplémentaires de la Wolverine</h2>
        <p>La V4 Pro ajoute six boutons : M1 et M2 au-dessus, M3 à M6 à l’arrière. XInput n’a pas d’identifiant pour eux.</p>
        <p>Associés dans Synapse à un bouton standard, ils apparaissent ici comme ce bouton. Associés à une touche ou sans affectation, VECTOR ne les voit pas et ne surveille pas le clavier pour les retrouver.</p>
        <p>Le bouton Xbox n’est pas non plus transmis par l’API documentée.</p>
      </div>
    </div>
  </div>
</div>

<style>
  td.warn { color: var(--warn); font-weight: 600; }
  .cols { display: grid; grid-template-columns: minmax(420px, 1.2fr) 1fr; gap: 36px; align-items: start; }
  td { vertical-align: middle; padding: 4px 12px 4px 0; height: 42px; }
  .led { display: inline-block; min-width: 78px; padding: 2px 8px; border-radius: 4px; color: var(--text2); transition: background var(--t1); }
  .led.on { background: var(--accent); color: var(--on-accent); font-weight: 600; }
  .chips { margin-top: 10px; gap: 6px; }
  .chip { min-width: 40px; padding: 4px 9px; text-align: center; border: 1px solid var(--line); border-radius: 5px; color: var(--text2); transition: background var(--t1); }
  .chip.on { background: var(--out); border-color: var(--out); color: var(--on-out); font-weight: 600; }
  .section p + p { margin-top: 0; }
  @media (max-width: 960px) { .cols { grid-template-columns: minmax(0, 1fr); } }
  /* Zoom de 200 % : la liste rétrécit, son texte complet reste dans le menu ouvert. */
  @media (max-width: 620px) {
    td { padding-right: 6px; }
    td .select { width: 100%; min-width: 96px; }
    .led { min-width: 0; }
  }
</style>
