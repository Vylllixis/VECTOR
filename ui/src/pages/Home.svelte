<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import Ext from '../lib/Ext.svelte';
  import Icon from '../lib/Icon.svelte';
  import OutputDialog from '../lib/OutputDialog.svelte';
  import { MODE_LABEL, SHAPES, CURVES } from '../lib/labels';
  import NoPad from '../lib/NoPad.svelte';
  import Pad from '../lib/Pad.svelte';
  import PadView from '../lib/PadView.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import { inner, pct } from '../lib/format';

  /** 3D interrompue pour cette fois : le choix enregistré ne change pas. */
  let lost = $state(false);
  let solid = $derived(app.settings.pad3d && !lost);
  let v = $derived(app.view);
  let l = $derived(app.draft.left);
  let r = $derived(app.draft.right);
  const sum = (s: typeof l): string => {
    const shape = SHAPES.find((x) => x.id === s.output.kind)?.label ?? '';
    const curve = CURVES.find((x) => x.id === s.curve.kind)?.label ?? '';
    return `${s.output.kind === 'free' ? 'Forme libre' : `Forme ${shape.toLowerCase()}`}${s.output.kind === 'hybrid' ? ` ${pct(s.output.hybrid, 0)}` : ''}, courbe ${curve.toLowerCase()}, zone morte ${s.deadzone.mode === 'none' ? 'nulle' : inner(s.deadzone)}`;
  };
  let output = $state(false);
</script>

<div class="page home">
  <div class="pad" class:solid>
    {#if solid}<PadView onfail={(passing) => { if (passing) lost = true; else void app.saveSettings({ pad3d: false }); }} />{:else}<Pad />{/if}
    <div class="dim3"><Segmented label="Vue de la manette" value={solid ? '3d' : '2d'} options={[{ id: '2d', label: '2D' }, { id: '3d', label: '3D', hint: 'Wolverine V4 Pro en volume. Utilise davantage la carte graphique.' }]} onchange={(v) => { lost = false; void app.saveSettings({ pad3d: v === '3d' }); }} /></div>
  </div>
  <div class="info">
    <h1>{app.mode === 'simulation' ? 'Simulation' : v?.connected ? app.padName : app.unread ? 'Manette branchée, mais illisible' : app.absent && app.absent.title !== 'Aucune manette' ? app.absent.title : 'Branchez une manette'}</h1>
    <p class="dim">
      {#if app.mode === 'simulation'}{app.system?.slots.length ? 'Une manette est branchée. Quittez la simulation pour l’utiliser.' : 'Mouvements de démonstration : aucune manette n’est lue et rien n’est transmis.'}
      {:else if v?.connected}Emplacement {(v.slot ?? 0) + 1}, mode {MODE_LABEL[app.mode].toLowerCase()}. Cliquez sur une zone de la manette pour la régler.
      {:else if app.absent?.act}<NoPad />
      {:else if app.unread}Windows voit « {app.unread.name} », dans un mode que VECTOR ne lit pas. Il faut une manette compatible Xbox (XInput). Sur la Wolverine, choisissez le mode PC XInput, voyant vert. <Ext to="troubleshooting">Dépannage</Ext>
      {:else}VECTOR détecte automatiquement les manettes compatibles Xbox (XInput). La Wolverine doit être en mode PC XInput, voyant vert.{/if}
    </p>
    <div class="row wrap">
      <button class="btn primary" onclick={() => (app.page = 'lab')}><Icon name="lab" />Ouvrir le Stick Lab</button>
      {#if !v?.connected}<button class="btn" onclick={() => app.setMode('simulation')}>Essayer en simulation</button>{:else if app.mode === 'simulation'}<button class="btn" onclick={() => app.setMode('analysis')}>{app.system?.slots.length ? 'Utiliser ma manette' : 'Quitter la simulation'}</button>{:else}<button class="btn" onclick={() => (app.page = 'calibration')}>Calibrer</button>{/if}
    </div>
    <dl>
      <dt>Profil</dt><dd>{app.draft.name}{app.dirty ? ' (modifié)' : ''}</dd>
      <dt>Stick gauche</dt><dd>{sum(l)}</dd>
      <dt>Stick droit</dt><dd>{sum(r)}</dd>
      <dt>Sortie vers les jeux</dt>
      <dd>{app.mode === 'output' ? 'Active' : !app.system ? 'Vérification…' : app.system.vigem === 'running' ? 'Disponible, inactive' : app.system.vigem === 'stopped' ? 'Indisponible : pilote ViGEmBus arrêté' : app.system.vigem === 'unknown' ? 'État du pilote ViGEmBus inconnu' : 'Indisponible : pilote ViGEmBus absent'}
        <br /><button class="link" onclick={() => { void app.refreshSystem(); output = true; }}>{app.mode === 'output' ? 'Gérer la sortie' : 'Voir comment l’activer'}</button></dd>
    </dl>
    {#if app.mode === 'preview' || app.mode === 'analysis'}<p class="note"><Icon name="info" /><span>{app.mode === 'analysis' ? 'Lecture seule : vos réglages ne sont pas appliqués.' : 'Prévisualisation : les jeux reçoivent toujours l’entrée d’origine.'}</span></p>{/if}
    {#if v?.connected && app.mode !== 'simulation'}<button class="btn ghost" style="align-self:flex-start" onclick={() => app.run(async () => { if (!(await api.vibrate(0.4, 0.4, 300))) app.toast('warn', 'La manette n’a pas accepté la vibration.'); })}>Tester la vibration</button>{/if}
  </div>
</div>
{#if output}<OutputDialog onclose={() => (output = false)} />{/if}

<style>
  .home { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(300px, 1fr); gap: 40px; align-items: center; }
  .pad { position: relative; }
  .pad:not(.solid) { padding-top: 44px; }
  .pad.solid { height: min(560px, 68vh); }
  .dim3 { position: absolute; left: 0; top: 0; }
  .info { display: flex; flex-direction: column; gap: 14px; max-width: 460px; }
  h1 { font-size: 26px; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 8px 18px; border-top: 1px solid var(--line); padding-top: 14px; }
  dt { color: var(--text2); }
  @media (max-width: 940px) { .home { grid-template-columns: 1fr; align-items: start; gap: 16px; } .info { max-width: none; } .pad { max-height: 364px; } .pad :global(svg) { max-height: 320px; } }
</style>
