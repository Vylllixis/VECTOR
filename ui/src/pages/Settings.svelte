<script lang="ts">
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import Segmented from '../lib/Segmented.svelte';
  import Toggle from '../lib/Toggle.svelte';
  import Ext from '../lib/Ext.svelte';
  import { picker } from '../lib/picker';
  import { SIGNALS } from '../lib/labels';
  import type { Settings, Signal } from '../lib/types';
  const accents = [['#54D6FF', 'Cyan'], ['#7AA2FF', 'Bleu'], ['#4FE3C1', 'Turquoise'], ['#B8E986', 'Vert tendre'], ['#FFA86B', 'Orange'], ['#F1F5F9', 'Blanc']] as const;
  import { onMount } from 'svelte';
  import UpdateDialog from '../lib/UpdateDialog.svelte';
  let slots = $derived(app.system?.slots ?? []);
  onMount(() => void app.refreshSystem());
  let checking = $state(false);
  let checked = $state('');
  let asking = $state(false);
  async function check(): Promise<void> {
    checking = true;
    checked = '';
    const found = await app.run(() => app.findUpdate());
    checking = false;
    if (found) asking = true;
    else if (found === false) checked = 'VECTOR est à jour.';
  }
</script>

<div class="page">
  <header><h1>Paramètres</h1></header>
  <div class="w">
    <section class="section" style="border-top:0;padding-top:0">
      <h2>Lecture</h2>
      <label class="line"><span>Manette à lire<br /><span class="dim small">Automatique suit la première manette détectée, jamais la sortie de VECTOR.</span></span>
        <select class="select" use:picker value={app.slot} onchange={(e) => void app.chooseSlot(Number(e.currentTarget.value))}><option value={-1}>Automatique</option>{#if app.slot >= 0 && !slots.some((s) => s.slot === app.slot)}<option value={app.slot}>Emplacement {app.slot + 1} (vide)</option>{/if}{#each slots as s (s.slot)}<option value={s.slot} disabled={s.slot === app.view?.virtualSlot}>Emplacement {s.slot + 1}{s.slot === app.view?.virtualSlot ? ' (sortie VECTOR)' : ''}</option>{/each}</select></label>
      <label class="line"><span>Lectures par seconde<br /><span class="dim small">Plus élevé : moins d’états manqués, plus de processeur. 1 000 convient à la plupart des usages.</span></span>
        <select class="select" value={app.settings.rateHz} onchange={async (e) => { const list = e.currentTarget; if (!(await app.saveSettings({ rateHz: Number(list.value) }))) list.value = String(app.settings.rateHz); }}>{#each [250, 500, 1000, 2000] as r (r)}<option value={r}>{r} Hz</option>{/each}</select></label>
      <label class="line"><span>Signal de simulation<br /><span class="dim small">Même séquence à chaque lancement.</span></span>
        <select class="select" value={app.signal} onchange={(e) => { app.signal = e.currentTarget.value as Signal; void app.run(() => api.setSignal(app.signal, 1)); }}>{#each SIGNALS as s (s.id)}<option value={s.id}>{s.label}</option>{/each}</select></label>
    </section>
    <section class="section">
      <h2>Apparence</h2>
      <div class="line"><span>Couleur d’accent</span><div class="row" role="group" aria-label="Couleur d’accent">{#each accents as [c, n] (c)}<button class="sw" style="background:{c}" aria-label={n} aria-pressed={app.settings.accent.toUpperCase() === c} onclick={() => void app.saveSettings({ accent: c })}></button>{/each}</div></div>
      <div class="line"><span>Animations<br /><span class="dim small">Les données affichées ne sont jamais lissées.</span></span><Segmented label="Animations" value={app.settings.motion} options={[{ id: 'system', label: 'Comme Windows' }, { id: 'full', label: 'Complètes' }, { id: 'reduced', label: 'Réduites' }]} onchange={(m: Settings['motion']) => void app.saveSettings({ motion: m })} /></div>
      <Toggle label="Manette en 3D sur l’accueil" checked={app.settings.pad3d} hint="Votre Wolverine en volume, animée en direct. Désactivée par défaut : elle sollicite davantage la carte graphique." onchange={(v) => void app.saveSettings({ pad3d: v })} />
    </section>
    <section class="section">
      <h2>Mises à jour</h2>
      <Toggle label="Chercher au démarrage" checked={app.settings.updates} hint="VECTOR demande à GitHub le numéro de la dernière version. Rien ne s’installe sans votre accord." onchange={(v) => void app.saveSettings({ updates: v })} />
      <div class="line"><span>Version {app.version}<br /><span class="dim small" role="status">{checking ? 'Recherche en cours…' : app.update ? `VECTOR ${app.update.version} est disponible.` : checked}</span></span>
        {#if app.update}<button class="btn primary" onclick={() => (asking = true)}>Mettre à jour…</button>{:else}<button class="btn" disabled={checking} onclick={check}>Vérifier maintenant</button>{/if}</div>
    </section>
    <section class="section">
      <h2>Confidentialité</h2>
      <Toggle label="Journal local" checked={app.settings.logging} hint="Démarrages, arrêts, changements de mode et coupures non demandées de la sortie. 1 Mo au maximum, dans le dossier de données." onchange={(v) => void app.saveSettings({ logging: v })} />
      <p class="dim">VECTOR n’a ni compte, ni télémétrie, et fonctionne hors ligne. Ses seules connexions sont la recherche et le téléchargement des mises à jour ci-dessus : GitHub voit alors votre adresse IP et la version de VECTOR, comme pour une page visitée. L’affichage repose sur WebView2, un composant de Microsoft : ses services en ligne facultatifs sont coupés.</p>
      <p><Ext to="data">Ouvrir le dossier des données</Ext></p>
    </section>
    <section class="section">
      <h2>Raccourcis</h2>
      <table><tbody>
        <tr><td><code>Ctrl+Alt+F12</code></td><td>Arrêt d’urgence de la sortie, même en jeu{app.hotkey ? '' : ' (indisponible : déjà utilisé par un autre logiciel)'}</td></tr>
        <tr><td><code>Ctrl+Z</code> <code>Ctrl+Y</code></td><td>Annuler, rétablir un réglage</td></tr>
        <tr><td><code>Ctrl+S</code></td><td>Enregistrer le profil</td></tr>
        <tr><td><code>Ctrl+plus</code> <code>Ctrl+moins</code> <code>Ctrl+0</code></td><td>Agrandir, réduire ou rétablir la taille de l’interface. <code>Ctrl+molette</code> aussi.</td></tr>
        <tr><td><code>Échap</code></td><td>Fermer le dernier message, ou le panneau de réglages depuis celui-ci, en fenêtre étroite</td></tr>
        <tr><td>Flèches</td><td>Sur le graphique du Stick Lab, lire la sortie calculée en un point</td></tr>
        <tr><td><code>Ctrl+1</code> à <code>Ctrl+9</code></td><td>Changer de page</td></tr>
      </tbody></table>
      <p class="dim small" style="margin-top:14px">VECTOR {app.version} · <Ext to="help">Aide et documentation</Ext></p>
    </section>
  </div>
</div>

{#if asking}<UpdateDialog onclose={() => (asking = false)} />{/if}

<style>
  .w { max-width: 720px; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 9px 0; }
  .sw { width: 26px; height: 26px; border-radius: 50%; border: 0; cursor: pointer; transition: transform var(--t2) var(--ease); }
  .sw:hover { transform: scale(1.1); }
  .sw[aria-pressed='true'] { box-shadow: 0 0 0 3px var(--bg), 0 0 0 5px var(--text); }
</style>
