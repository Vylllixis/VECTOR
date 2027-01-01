<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import Segmented from '../lib/Segmented.svelte';
  import Toggle from '../lib/Toggle.svelte';
  import Ext from '../lib/Ext.svelte';
  import { picker } from '../lib/picker';
  import { tip } from '../lib/tip';
  import { SIGNALS } from '../lib/labels';
  import { SYSTEM, THEMES } from '../lib/theme';
  import type { Settings, Signal } from '../lib/types';
  const accents = [['#54D6FF', 'Cyan'], ['#7AA2FF', 'Bleu'], ['#4FE3C1', 'Turquoise'], ['#B8E986', 'Vert tendre'], ['#FFA86B', 'Orange'], ['#F1F5F9', 'Blanc']] as const;
  import NewsDialog from '../lib/NewsDialog.svelte';
  import UpdateDialog from '../lib/UpdateDialog.svelte';
  const own = $derived(!accents.some(([c]) => c === app.settings.accent.toUpperCase()));
  const [dark, light] = [THEMES.find((t) => t.id === 'vector'), THEMES.find((t) => t.id === 'light')];
  const themes = [...THEMES.map((t) => ({ id: t.id, name: t.name, a: t, b: t })), { id: SYSTEM, name: 'Selon Windows', a: dark, b: light }];
  let slots = $derived(app.system?.slots ?? []);
  onMount(() => void app.refreshSystem());
  let checking = $state(false);
  let checked = $state('');
  let asking = $state(false);
  let news = $state(false);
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
      <fieldset><legend>Thème</legend>
        <div class="themes">{#each themes as t (t.id)}<label class="theme"><input class="sr" type="radio" name="theme" value={t.id} checked={app.settings.theme === t.id} onchange={async (e) => { const all = e.currentTarget.closest('fieldset'); if (!(await app.saveSettings({ theme: t.id }))) for (const i of all?.querySelectorAll('input') ?? []) i.checked = i.value === app.settings.theme; }} />
          <svg viewBox="0 0 96 54" aria-hidden="true">{#each [t.a, t.b] as c, i (i)}{#if c}<g clip-path={i ? 'inset(0 0 0 50%)' : undefined}><path d="M0 0h96v54H0z" fill={c.bg} /><path d="M0 0h20v54H0z" fill={c.bg2} /><path d="M5 9h10M5 16h10M5 23h10" stroke={c.text2} stroke-width="2" /><circle cx="44" cy="28" r="15" fill="none" stroke={c.line2} /><path d="M29 28h30M44 13v30" stroke={c.line} /><path d="M44 28l9-8" stroke={c.out} stroke-width="2.5" /><path d="M68 14h20M68 21h14" stroke={c.text} stroke-width="2" /><path d="M68 34h20v9H68z" fill={c.raised} stroke={c.line2} /></g>{/if}{/each}</svg>
          <span>{t.name}</span></label>{/each}</div></fieldset>
      <div class="line"><span>Couleur d’accent<br /><span class="dim small">Éclaircie ou assombrie si besoin, pour rester lisible sur le thème choisi.</span></span><div class="row" role="group" aria-label="Couleur d’accent">{#each accents as [c, n] (c)}<button class="sw" style="background:{c}" aria-label={n} aria-pressed={app.settings.accent.toUpperCase() === c} onclick={() => void app.saveSettings({ accent: c })}></button>{/each}<label class="sw own" class:on={own} style={own ? `background:${app.settings.accent}` : ''} use:tip={'Choisir une autre couleur'}><input type="color" aria-label="Autre couleur" value={app.settings.accent.toLowerCase()} onchange={(e) => void app.saveSettings({ accent: e.currentTarget.value.toUpperCase() })} /></label></div></div>
      <div class="line"><span>Animations<br /><span class="dim small">Les données affichées ne sont jamais lissées.</span></span><Segmented label="Animations" value={app.settings.motion} options={[{ id: 'system', label: 'Comme Windows' }, { id: 'full', label: 'Complètes' }, { id: 'reduced', label: 'Réduites' }]} onchange={(m: Settings['motion']) => void app.saveSettings({ motion: m })} /></div>
      <Toggle label="Manette en 3D sur l’accueil" checked={app.settings.pad3d} hint="Votre Wolverine en volume, animée en direct. Désactivée par défaut : elle sollicite davantage la carte graphique." onchange={(v) => void app.saveSettings({ pad3d: v })} />
    </section>
    <section class="section">
      <h2>Mises à jour</h2>
      <Toggle label="Chercher au démarrage" checked={app.settings.updates} hint="VECTOR demande à GitHub le numéro de la dernière version. Rien ne s’installe sans votre accord." onchange={(v) => void app.saveSettings({ updates: v })} />
      <div class="line"><span>Version {app.version}<br /><span class="dim small" role="status">{checking ? 'Recherche en cours…' : app.update ? `VECTOR ${app.update.version} est disponible.` : checked}</span></span>
        {#if app.update}<button class="btn primary" onclick={() => (asking = true)}>Mettre à jour…</button>{:else}<button class="btn" disabled={checking} onclick={check}>Vérifier maintenant</button>{/if}</div>
      <p><button class="link" onclick={() => (news = true)}>Nouveautés de chaque version</button></p>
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
        <tr><td><code>Ctrl+Alt+F11</code></td><td>Échanger le profil actif et le profil B, même en jeu. Une courte vibration confirme.{app.system?.swap === false ? ' (indisponible : déjà utilisé par un autre logiciel)' : ''}</td></tr>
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

{#if news}<NewsDialog onclose={() => (news = false)} />{/if}
{#if asking}<UpdateDialog onclose={() => (asking = false)} />{/if}

<style>
  .w { max-width: 720px; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 9px 0; }
  .sw { width: 26px; height: 26px; border-radius: 50%; border: 0; cursor: pointer; transition: transform var(--t2) var(--ease); }
  .sw { box-shadow: inset 0 0 0 1px var(--ctl); }
  .sw:hover { transform: scale(1.1); }
  fieldset { margin: 0 0 6px; padding: 9px 0 0; border: 0; min-width: 0; }
  legend { padding: 0; float: left; width: 100%; margin-bottom: 8px; }
  .themes { clear: both; display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 12px; }
  /* Repère du bouton radio caché : sans lui, le focus ferait défiler toute la fenêtre. */
  .theme { position: relative; display: grid; gap: 6px; cursor: pointer; font-size: 13px; color: var(--text2); text-align: center; }
  .theme svg { display: block; width: 100%; border-radius: 8px; outline: 1px solid var(--line2); transition: outline-color var(--t1); forced-color-adjust: none; }
  .theme:hover { color: var(--text); }
  .theme:hover svg { outline-color: var(--text2); }
  .theme input:checked ~ svg { outline: 2px solid var(--accent); outline-offset: 2px; }
  .theme input:checked ~ span { color: var(--text); font-weight: 600; }
  .theme input:focus-visible ~ svg { box-shadow: 0 0 0 6px var(--bg), 0 0 0 8px var(--text); }
  @media (forced-colors: active) { .theme input:checked ~ svg { outline: 3px solid Highlight; } .theme input:focus-visible ~ span { outline: 2px solid CanvasText; } }
  .own { position: relative; background: conic-gradient(#f66, #fd6, #6e9, #6cf, #a8f, #f66); }
  .own input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; }
  .own:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
  .own.on, .sw[aria-pressed='true'] { box-shadow: 0 0 0 3px var(--bg), 0 0 0 5px var(--text); }
</style>
