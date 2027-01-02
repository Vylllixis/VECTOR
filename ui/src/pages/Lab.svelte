<script lang="ts" module>
  /** Affichage à retrouver au retour de la vue compacte, qui remplace toute la page. */
  let kept: { view: View; shown: 'input' | 'output'; polar: boolean; trails: boolean; frozen: boolean; panel: boolean } | null = null;
</script>

<script lang="ts">
  import { onDestroy } from 'svelte';
  import Act from '../lib/Act.svelte';
  import { app, clearTrail } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import { angle, num, pct, signed } from '../lib/format';
  import Icon from '../lib/Icon.svelte';
  import { SIDE_LABEL } from '../lib/labels';
  import NoPad from '../lib/NoPad.svelte';
  import PadView from '../lib/PadView.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import StickPlot, { type View } from '../lib/StickPlot.svelte';
  import { tip } from '../lib/tip';
  import { describe } from '../lib/response';
  import type { Side, Vec2 } from '../lib/types';
  import StickSettings from './StickSettings.svelte';

  /** Ailleurs, rien ne dirait que le moteur joue l'autre version. */
  onDestroy(() => {
    if (app.miniNow) kept = { view, shown, polar, trails, frozen, panel };
    else void app.leaveB();
  });
  /** Un brouillon refusé par le moteur ne pourrait pas reprendre la main après l'écoute. */
  let invalid = $derived(!app.listeningB && app.errors.length > 0 && 'Corrigez d’abord le réglage signalé en rouge.');

  const was = kept;
  kept = null;
  let view = $state<View>(was?.view ?? 'overlay');
  let shown = $state<'input' | 'output'>(was?.shown ?? 'input');
  let polar = $state(was?.polar ?? false);
  let trails = $state(was?.trails ?? true);
  let frozen = $state(was?.frozen ?? false);
  let panel = $state(was?.panel ?? innerWidth >= 1000);
  let wide = $state(innerWidth >= 1000);
  let toggle: HTMLButtonElement;
  /** Fenêtre étroite : le panneau couvre le graphique, Échap le referme. Dans un champ, Échap annule d'abord la frappe. */
  const closable = (el: HTMLElement): void =>
    el.addEventListener('keydown', (e) => {
      if (e.key !== 'Escape' || wide || e.defaultPrevented || (e.target as HTMLElement).dataset.draft === 'true') return;
      e.preventDefault();
      panel = false;
      toggle.focus();
    });
  let chain = $state(false);
  let v = $derived(app.view);
  let t = $derived(v?.trace[app.side]);
  let analysis = $derived(app.mode === 'analysis');
  const norm = (a: Vec2): number => Math.hypot(a.x, a.y);
  let zone = $derived(t && v?.connected && app.map && !analysis && norm(t.raw) > 0.02 ? app.map.zoneAt(t.raw) : null);
  let status = $derived(frozen ? { kind: 'free', text: 'Affichage figé' } : zone && t ? { kind: zone, text: describe(zone, t.output) } : null);
  const views: { id: View; label: string; hint: string }[] = [
    { id: 'overlay', label: 'Superposition', hint: 'Entrée et sortie sur le même graphique' },
    { id: 'split', label: 'Côte à côte', hint: 'Deux graphiques séparés' },
    { id: 'input', label: 'Entrée', hint: 'Position reçue de la manette' },
    { id: 'output', label: 'Sortie', hint: 'Position calculée par VECTOR' },
    { id: 'history', label: 'Historique', hint: 'X et Y sur 5 secondes' },
    { id: 'pad3d', label: 'Manette 3D', hint: 'Votre Wolverine en volume, avec le graphique en médaillon' },
    { id: 'density', label: 'Densité', hint: 'Zones les plus parcourues depuis la remise à zéro. Échelle logarithmique : un endroit peu visité reste visible' },
  ];
  const chooseSide = (s: Side): void => {
    app.side = s;
  };
  let stages = $derived(
    t
      ? [
          ['Entrée', `${signed(t.raw.x)}  ${signed(t.raw.y)}`],
          ['Centre', `${signed(t.centered.x)}  ${signed(t.centered.y)}`],
          ['Filtres', `${signed(t.filtered.x)}  ${signed(t.filtered.y)}`],
          ['Rotation', `${signed(t.rotated.x)}  ${signed(t.rotated.y)}`],
          ['Aimant', `${signed(t.snapped.x)}  ${signed(t.snapped.y)}`],
          ['Zones mortes', `m = ${num(t.magnitude)}`],
          ['Courbe', `f = ${num(t.curved)}`],
          ['Forme, anti-zone morte', `${signed(t.shaped.x)}  ${signed(t.shaped.y)}`],
          ['Sensibilité', `${signed(t.scaled.x)}  ${signed(t.scaled.y)}`],
          ['Limites, inversion', `${signed(t.output.x)}  ${signed(t.output.y)}`],
        ]
      : [],
  );
</script>

<svelte:window onresize={() => { if (innerWidth < 1000 && wide) panel = false; wide = innerWidth >= 1000; }} />
<div class="lab" class:panel>
  <h1 class="sr">Stick Lab</h1>
  <div class="bar row wrap">
    <Segmented label="Stick" value={app.side} options={[{ id: 'left', label: 'Gauche' }, { id: 'right', label: 'Droit' }]} onchange={chooseSide} />
    <Segmented label="Affichage" value={view} options={views} onchange={(x) => (view = x)} />
    <span class="grow"></span>
    {#if app.compare && !app.chosenB}
      <Act pressed={app.listeningB} why={(analysis && 'Passez en Prévisualisation pour comparer en direct.') || invalid} hint={`Revoir la version enregistrée sans perdre vos réglages. Son contour est en pointillés blancs.${app.mode === 'output' ? ' Le jeu reçoit la version choisie.' : ''}`} onclick={() => void app.toggleAB()}>{app.listeningB ? 'Avant' : 'Après'}<span class="sr">&nbsp;: {app.listeningB ? 'version enregistrée' : 'vos réglages'}</span></Act>
    {:else if app.compare}
      <Act pressed={app.listeningB} why={(analysis && 'Passez en Prévisualisation pour comparer les deux profils en direct.') || invalid} hint={`A : profil actif. B : ${app.compare.name}. Le contour B est en pointillés blancs.`} onclick={() => void app.toggleAB()}>{app.listeningB ? 'B' : 'A'}<span class="dim">{app.listeningB ? app.compare.name : app.draft.name}</span></Act>
    {/if}
    <button class="btn icon" aria-pressed={polar} aria-label="Grille polaire" use:tip={'Grille polaire'} onclick={() => (polar = !polar)}><Icon name="lab" /></button>
    <button class="btn icon" aria-pressed={trails} aria-label="Trajectoire récente" use:tip={'Trajectoire de la dernière seconde'} onclick={() => (trails = !trails)}><Icon name="curves" /></button>
    <button class="btn icon" aria-pressed={frozen} aria-label="Figer le graphique" use:tip={'Figer l’affichage. Le moteur continue.'} onclick={() => (frozen = !frozen)}><Icon name={frozen ? 'play' : 'pause'} /></button>
    <button class="btn icon" aria-label="Vue compacte" use:tip={'Petite fenêtre gardée devant les autres, par exemple un jeu en mode fenêtré'} onclick={() => void app.once(() => app.setMini(true))}><Icon name="pin" /></button>
    <button class="btn icon" aria-label="Effacer les tracés et mesures" use:tip={'Effacer trajectoire, densité et mesures'} onclick={() => { clearTrail(); void api.resetStats(); }}><Icon name="reset" /></button>
    <button class="btn icon" bind:this={toggle} aria-pressed={panel} aria-label="Panneau de réglages" use:tip={'Afficher ou masquer les réglages'} onclick={() => (panel = !panel)}><Icon name="panel" /></button>
  </div>

  <div class="plot">
    <div class="stage">
    {#if view === 'pad3d'}
      <PadView output={shown === 'output'} onfail={() => (view = 'overlay')} />
      <div class="inset"><StickPlot view="overlay" {polar} {trails} {frozen} /></div>
      <div class="which" inert={panel && !wide}><Segmented label="Mouvement affiché" value={shown} options={[{ id: 'input', label: 'Entrée', hint: 'Les sticks suivent votre main' }, { id: 'output', label: 'Sortie', hint: 'Les sticks suivent la sortie calculée' }]} onchange={(x) => (shown = x)} /></div>
    {:else}<StickPlot {view} {polar} {trails} {frozen} />{/if}
    {#if view === 'pad3d' && status}<span class="badge {status.kind}">{status.text}</span>{/if}
    {#if !v?.connected}<div class="empty"><Icon name="plug" size={26} /><p><NoPad /></p><button class="btn" onclick={() => app.setMode('simulation')}>Lancer la simulation</button></div>{/if}
    </div>
    {#if view !== 'pad3d'}<ul class="legend" class:line={view === 'history'} aria-label="Légende">
      {#if view !== 'history' && view !== 'density'}<li class="now {status?.kind ?? ''}">{status?.text ?? '—'}</li>{:else if frozen}<li class="now">Affichage figé</li>{/if}
      {#if view === 'history'}<li><svg width="20" height="16"><path d="M0 8h20" stroke="var(--accent)" stroke-dasharray="5 3" stroke-width="1.5" /></svg>Entrée</li>
      {#if !analysis}<li><svg width="20" height="16"><path d="M0 8h20" stroke="var(--out)" stroke-width="2.500" /></svg>Sortie calculée</li>{/if}
      {:else if view !== 'density'}<li><svg width="16" height="16"><circle cx="8" cy="8" r="5" fill="none" stroke="var(--accent)" stroke-width="2" /></svg>Entrée</li>
      {#if !analysis}<li><svg width="16" height="16"><path d="M8 2l6 6-6 6-6-6z" fill="var(--out)" /></svg>Sortie calculée</li>{/if}
      {#if v?.observed}<li><svg width="16" height="16"><path d="M8 1v14M1 8h14" stroke="var(--ok)" stroke-width="2" /></svg>Sortie observée (XInput)</li>{/if}
      {:else}<li>Plus la teinte est vive, plus le stick est passé par là.</li>{/if}
      {#if view !== 'history'}
        <li><svg width="16" height="16"><path d="M0 8h16" stroke="var(--accent)" stroke-dasharray="4 3" stroke-width="1.5" /></svg>Limite d’entrée</li>
        <li><svg width="16" height="16"><path d="M0 8h16" stroke="var(--out)" stroke-width="2" /></svg>Contour cible</li>
        {#if app.compare}<li><svg width="16" height="16"><path d="M0 8h16" stroke="var(--text)" stroke-dasharray="2 4" stroke-width="1.5" /></svg>{app.chosenB ? 'Contour B' : 'Avant'}</li>{/if}
        {#if app.map?.has.dead}<li><svg width="16" height="16"><rect x="2" y="2" width="12" height="12" fill="var(--warn)" fill-opacity="0.25" stroke="var(--warn)" /></svg>Zone morte : sortie nulle</li>{/if}
        {#if app.map?.has.locked}<li><svg width="16" height="16"><path d="M6 1h4v5h5v4h-5v5H6v-5H1V6h5z" fill="var(--ok)" fill-opacity="0.2" stroke="var(--ok)" /></svg>Direction calée sur un axe</li>{/if}
        {#if app.map?.has.saturated}<li><svg width="16" height="16"><rect x="2" y="2" width="12" height="12" fill="var(--err)" fill-opacity="0.2" stroke="var(--err)" /></svg>Valeur plafonnée</li>{/if}
      {/if}
    </ul>{/if}
  </div>

  {#if panel}<aside use:closable aria-label="Réglages du {SIDE_LABEL[app.side].toLowerCase()}">
    {#if analysis}<div class="hintbar">Mode Analyse : les réglages ne sont pas appliqués. <button class="btn" onclick={() => app.setMode('preview')}>Prévisualiser</button></div>{/if}
    <StickSettings />
  </aside>{/if}

  <div class="readout">
    {#if t && v}
      <dl>
        <div class="in"><dt>Entrée X</dt><dd>{signed(t.raw.x)}</dd></div>
        <div class="in"><dt>Entrée Y</dt><dd>{signed(t.raw.y)}</dd></div>
        <div><dt>Distance</dt><dd>{num(norm(t.raw))}</dd></div>
        <div><dt>Angle</dt><dd>{num(angle(t.raw.x, t.raw.y), 1)}°</dd></div>
        <div class="out"><dt>Sortie X</dt><dd>{signed(t.output.x)}</dd></div>
        <div class="out"><dt>Sortie Y</dt><dd>{signed(t.output.y)}</dd></div>
        <div><dt>Distance</dt><dd>{num(norm(t.output))}</dd></div>
        <div><dt>Angle</dt><dd>{num(angle(t.output.x, t.output.y), 1)}°</dd></div>
        <div><dt>Écart</dt><dd>{num(Math.hypot(t.output.x - t.raw.x, t.output.y - t.raw.y))}</dd></div>
        <div><dt>Course utile</dt><dd>{pct(Math.min(t.magnitude, 1), 0)}</dd></div>
        <div class:sat={t.saturated}><dt>Saturation</dt><dd>{t.saturated ? 'Oui' : 'Non'}</dd></div>
      </dl>
      <button class="btn ghost" inert={panel && !wide} aria-expanded={chain} onclick={() => (chain = !chain)}>{chain ? 'Masquer' : 'Voir'} les étapes</button>
      {#if chain}<ol class="chain">{#each stages as s, i (s[0])}<li><span class="dim small">{i + 1}. {s[0]}</span><span class="mono">{s[1]}</span></li>{/each}</ol>{/if}
    {/if}
  </div>
</div>

<style>
  .lab { height: 100%; display: grid; overflow: auto; grid-template: auto minmax(220px, 1fr) auto / minmax(0, 1fr); animation: page var(--t4) var(--ease); }
  .lab.panel { grid-template-columns: minmax(0, 1fr) 348px; }
  /* Fenêtre basse ou zoom fort : la page défile plutôt que de rétrécir le graphique. */
  @media (max-height: 560px) { .lab { grid-template-rows: auto minmax(340px, 1fr) auto; } }
  .bar { grid-column: 1 / -1; padding: 10px 16px; border-bottom: 1px solid var(--line); gap: 8px; }
  .plot { container-type: size; position: relative; display: flex; flex-direction: column; min-height: 0; background: var(--bg); }
  .stage { position: relative; flex: 1; min-height: 0; }
  aside { grid-row: 2 / 4; grid-column: 2; overflow-y: auto; background: var(--bg2); border-left: 1px solid var(--line); animation: side var(--t3) var(--ease); }
  @keyframes side { from { opacity: 0; transform: translateX(12px); } }
  .hintbar { display: flex; align-items: center; gap: 10px; padding: 10px 16px; font-size: 13px; background: var(--surface); border-bottom: 1px solid var(--line); }
  /* Sous le graphique. À côté seulement quand la fenêtre, large et basse, laisse une vraie marge. */
  .legend { display: flex; flex-wrap: wrap; gap: 3px 16px; padding: 2px 14px 9px; font-size: 12px; color: var(--text2); pointer-events: none; }
  @container (min-width: 700px) and (min-aspect-ratio: 2/1) {
    .legend:not(.line) { position: absolute; left: 0; bottom: 0; flex-direction: column; flex-wrap: nowrap; }
  }
  .legend li { display: flex; align-items: center; gap: 7px; }
  .badge { position: absolute; top: 12px; left: 14px; color: var(--text2); font-size: 13px; pointer-events: none; }
  .inset { position: absolute; left: 12px; bottom: 12px; width: min(250px, 34%); aspect-ratio: 1; background: color-mix(in srgb, var(--bg) 85%, transparent); border: 1px solid var(--line); border-radius: var(--r); }
  .which { position: absolute; right: 12px; top: 12px; }
  /* Largeur fixe : les repères voisins ne bougent pas quand l'état change. */
  .now { min-width: 178px; font-size: 13px; }
  .dead { color: var(--warn); }
  .locked { color: var(--ok); }
  .saturated { color: var(--err); }
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; color: var(--text2); background: color-mix(in srgb, var(--bg) 75%, transparent); }
  .readout { border-top: 1px solid var(--line); padding: 8px 16px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px 18px; background: var(--bg2); min-height: 58px; }
  dl { display: flex; flex-wrap: wrap; gap: 4px 20px; flex: 1; }
  dt { font-size: 12px; color: var(--text2); }
  dd { font: 500 15px var(--mono); font-variant-numeric: tabular-nums; white-space: pre; }
  .in dd { color: var(--accent); }
  .out dd { color: var(--out); }
  .sat dd { color: var(--warn); }
  .chain { flex-basis: 100%; display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 6px 14px; padding: 4px 0 6px; animation: page var(--t3) var(--ease); }
  .chain li { display: flex; flex-direction: column; border-left: 2px solid var(--line2); padding-left: 8px; }
  .chain .mono { font-size: 12.5px; white-space: pre; }
  @media (max-width: 999px) {
    .lab.panel { grid-template-columns: minmax(0, 1fr); }
    aside { grid-row: 2 / 4; grid-column: 1; z-index: 2; justify-self: end; width: min(348px, 100%); box-shadow: -12px 0 30px var(--shade); }
    .plot, .readout { grid-column: 1; }
    .plot { grid-row: 2; }
    .readout { grid-row: 3; }
  }
</style>
