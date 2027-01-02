<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { api } from './lib/api';
  import { batteryWords } from './lib/battery';
  import { app, startLoop, type Page } from './lib/app.svelte';
  import Act from './lib/Act.svelte';
  import Ext from './lib/Ext.svelte';
  import Icon, { type IconName } from './lib/Icon.svelte';
  import { MODES, SIGNALS } from './lib/labels';
  import Mini from './lib/Mini.svelte';
  import Modal from './lib/Modal.svelte';
  import NewsDialog from './lib/NewsDialog.svelte';
  import OutputDialog from './lib/OutputDialog.svelte';
  import Segmented from './lib/Segmented.svelte';
  import UpdateDialog from './lib/UpdateDialog.svelte';
  import { picker } from './lib/picker';
  import { tip } from './lib/tip';
  import type { Mode, Toast } from './lib/types';
  import Buttons from './pages/Buttons.svelte';
  import Calibration from './pages/Calibration.svelte';
  import Curves from './pages/Curves.svelte';
  import Diagnostic from './pages/Diagnostic.svelte';
  import Home from './pages/Home.svelte';
  import Lab from './pages/Lab.svelte';
  import Profiles from './pages/Profiles.svelte';
  import Settings from './pages/Settings.svelte';
  import Triggers from './pages/Triggers.svelte';

  const nav: { id: Page; label: string; icon: IconName }[] = [
    { id: 'home', label: 'Accueil', icon: 'home' }, { id: 'lab', label: 'Stick Lab', icon: 'lab' }, { id: 'curves', label: 'Courbes', icon: 'curves' },
    { id: 'triggers', label: 'Gâchettes', icon: 'triggers' }, { id: 'buttons', label: 'Boutons', icon: 'buttons' }, { id: 'calibration', label: 'Calibration', icon: 'calibration' },
    { id: 'diagnostic', label: 'Diagnostic', icon: 'diagnostic' }, { id: 'profiles', label: 'Profils', icon: 'profiles' }, { id: 'settings', label: 'Paramètres', icon: 'settings' },
  ];
  const pages = { home: Home, lab: Lab, curves: Curves, triggers: Triggers, buttons: Buttons, calibration: Calibration, diagnostic: Diagnostic, profiles: Profiles, settings: Settings };
  let Current = $derived(pages[app.page]);
  /** Le message de secours d'index.html n'a plus lieu d'être dès que quelque chose s'affiche. */
  $effect(() => {
    if (app.ready || app.fatal) document.getElementById('attente')?.remove();
  });
  /** Une question ne tient pas dans la vue compacte. */
  $effect(() => {
    if (app.mini && app.closing) void app.setMini(false);
  });
  /** Plus rien à perdre, ou vue compacte : la question n'a plus lieu d'être, et ne doit pas revenir plus tard. */
  $effect(() => {
    if (app.wanted && (!app.dirty || app.mini)) app.wanted = null;
  });
  const gravity = (t: Toast): number => ['info', 'ok', 'warn', 'error'].indexOf(t.level);
  let output = $state(false);
  let naming = $state(false);
  let name = $state('');
  /** Profil à activer une fois les réglages enregistrés sous un nouveau nom. */
  let next = '';
  let narrow = $state(innerWidth < 1100);
  let small = $derived(app.settings.sidebarCollapsed || narrow);
  const close = (quit: boolean): void => {
    app.closing = false;
    void api.answerClose(quit);
  };

  let title = $derived(nav.find((n) => n.id === app.page)?.label ?? '');
  $effect(() => {
    document.title = `${title}, VECTOR`;
  });
  let main = $state<HTMLElement>();
  /** Le contenu lui-même, qui défile : depuis `main`, Page suivante ne ferait rien. */
  const enter = (): void => {
    const page = main?.querySelector<HTMLElement>('.page, .lab') ?? main;
    if (page && page !== main) page.tabIndex = -1;
    page?.focus({ preventScroll: true });
  };
  /** Changement de page au clavier : la valeur en cours de frappe est validée, puis la tabulation part du contenu. */
  const go = (id: Page): void => {
    (document.activeElement as HTMLElement | null)?.blur();
    app.page = id;
    void tick().then(enter);
  };
  /** Le contrôle actif vient de disparaître avec sa page ou sa barre : la tabulation repart du contenu. */
  $effect(() => {
    void app.page;
    void app.mini;
    void app.dirty;
    void app.mode;
    void app.slot;
    void app.profiles;
    void app.draft;
    void app.settings;
    void tick().then(() => {
      if (document.activeElement === document.body) enter();
    });
  });
  let toasts: HTMLElement;
  let updating = $state(false);
  let news = $state(false);
  /** Fermé au clavier, un message passe la main au suivant, sinon au contenu. */
  const closeToast = (id: number, keyboard: boolean): void => {
    app.dismiss(id);
    void tick().then(() => {
      if (document.activeElement !== document.body) return;
      const next = keyboard && toasts.querySelector('button');
      if (next) next.focus({ preventScroll: true });
      else enter();
    });
  };
  onMount(() => void app.boot().then(startLoop));
  const REFUSED = 'Corrigez d’abord le réglage signalé en rouge.';
  const save = async (): Promise<void> => {
    // Une valeur corrigée à l'instant n'est plus refusée. Sans refus, rien n'attend : on enregistre l'état du moment.
    if (app.errors.length) await app.settled();
    if (!app.dirty) return;
    if (app.errors.length) return app.toast('warn', REFUSED);
    if (app.locked) {
      ask('');
    } else await app.save();
  };
  const ask = (then: string): void => {
    next = then;
    name = 'Mon réglage';
    naming = true;
  };
  /** Ne quitte le profil que si ses réglages sont enregistrés, ou abandonnés exprès. */
  const leave = async (keep: boolean): Promise<void> => {
    const id = app.wanted;
    if (!id) return;
    if (keep && app.locked) {
      app.wanted = null;
      return ask(id);
    }
    if (keep) {
      await app.save();
      if (app.dirty) return; // le refus est affiché dans la fenêtre
    }
    app.wanted = null;
    await app.activate(id);
  };
  const keys = (e: KeyboardEvent): void => {
    // Recharger la page ferait perdre l'annulation et les mesures ; F3 et F7 n'ont pas d'objet ici.
    if (['F3', 'F5', 'F7'].includes(e.key)) return e.preventDefault();
    // Entrée maintenue sur « Dupliquer » ouvrirait et validerait le dialogue en boucle ; Ctrl+S, l'historique.
    if (e.repeat && (e.key === 'Enter' || (e.ctrlKey && e.key.toLowerCase() === 's'))) return e.preventDefault();
    const field = e.target instanceof HTMLInputElement && e.target.type !== 'range' && e.target.type !== 'checkbox' ? e.target : null;
    // Un champ de réglage déjà validé n'a plus de frappe à annuler : Ctrl+Z y annule le réglage.
    const typing = !!field && field.dataset.draft !== 'false';
    // Un Échap déjà utilisé, par une infobulle ou une frappe annulée, ne ferme pas un message en plus.
    if (e.key === 'Escape' && !e.defaultPrevented && !document.querySelector('dialog')) {
      const inside = Number((e.target as HTMLElement).dataset?.toast);
      const id = inside || app.toasts.at(-1)?.id;
      if (id) closeToast(id, !!inside);
    }
    if (!e.ctrlKey || e.altKey || !app.ready) return;
    const k = e.key.toLowerCase();
    // Vue compacte : ni réglage, ni page, ni enregistrement ne changent sans que rien ne le montre.
    if (app.mini && (['s', 'z', 'y'].includes(k) || /^Digit[1-9]$/.test(e.code))) return e.preventDefault();
    // Un dialogue attend une réponse : rien ne change derrière lui. Ctrl+Z y annule la frappe, Ctrl+0 le zoom.
    if (document.querySelector('dialog') && (['s', 'z', 'y'].includes(k) || /^Digit/.test(e.code))) {
      if (k === 's') e.preventDefault();
      return;
    }
    if (k === 's') {
      // Une valeur tapée sans Entrée est validée en quittant le champ : elle fait partie de l'enregistrement.
      field?.blur();
      void save();
      field?.focus(); // avant un éventuel dialogue, qui le lui rendra
    }
    else if (k === 'z' && !typing) e.shiftKey ? app.redo() : app.undo();
    else if (k === 'y' && !typing) app.redo();
    else if (/^Digit[1-9]$/.test(e.code)) go(nav[Number(e.code[5]) - 1]?.id ?? app.page);
    else if (!['r', 'p', 'f', 'g', 'j', 'u'].includes(k)) return; // raccourcis de navigateur sans objet ici
    e.preventDefault();
  };
  const change = async (e: Event & { currentTarget: HTMLSelectElement }): Promise<void> => {
    const list = e.currentTarget;
    const id = list.value;
    await app.choose(id);
    list.value = app.settings.activeProfile; // refusé ou en attente : la liste n'affiche que le profil actif
  };
</script>

<svelte:window onkeydown={keys} onresize={() => (narrow = innerWidth < 1100)} oncontextmenu={(e) => e.preventDefault()} />

{#if app.fatal}
  <div class="fatal"><h1>VECTOR n’a pas pu démarrer</h1><p>Fermez cette fenêtre, puis relancez VECTOR. Vos profils restent sur ce PC.</p><p class="sel">{app.fatal}</p>
    <p><Ext to="data">Ouvrir le dossier des données</Ext> · <Ext to="troubleshooting">Dépannage</Ext> · <Ext to="report">Le signaler</Ext></p></div>
{:else if app.ready && app.mini}
  <Mini onoutput={() => { void app.refreshSystem(); output = true; }} />
{:else if app.ready}
  <div class="shell" class:small>
    <nav aria-label="Navigation principale">
      <div class="brand"><svg width="26" height="26" viewBox="0 0 26 26" aria-hidden="true"><circle cx="13" cy="13" r="9" fill="none" stroke="var(--accent)" stroke-width="1.5" /><path d="M13 1v6M13 19v6M1 13h6M19 13h6" stroke="var(--accent)" stroke-width="1.5" /><path d="M13 13l5-5" stroke="var(--out)" stroke-width="2" /><circle cx="18" cy="8" r="2.500" fill="var(--text)" /></svg><b>VECTOR</b></div>
      <ul>{#each nav as n (n.id)}<li><button aria-current={app.page === n.id ? 'page' : undefined} aria-label={n.label} use:tip={small ? n.label : ''} onclick={(e) => (e.detail === 0 ? go(n.id) : (app.page = n.id))}><Icon name={n.icon} size={20} /><span>{n.label}</span></button></li>{/each}</ul>
      {#if app.update}<button class="new" aria-label="Mettre à jour" use:tip={small ? `Mettre à jour vers VECTOR ${app.update.version}` : ''} onclick={() => (updating = true)}><Icon name="update" size={20} /><span>Mettre à jour</span></button>
      {:else if app.settings.seenVersion !== app.version}<button class="new" aria-label="Nouveautés" use:tip={small ? `Nouveautés de VECTOR ${app.version}` : ''} onclick={() => (news = true)}><Icon name="info" size={20} /><span>Nouveautés</span></button>{/if}
      {#if !narrow}<button class="fold" aria-label={small ? 'Déplier la barre' : 'Replier la barre'} onclick={() => void app.saveSettings({ sidebarCollapsed: !app.settings.sidebarCollapsed })}><Icon name="menu" size={20} /><span>Replier</span></button>{/if}
    </nav>

    <div class="top">
      <div class="dev" class:off={!app.view?.connected}>
        <span class="led" class:sim={app.mode === 'simulation'}></span>
        <span><b>{app.mode === 'simulation' ? 'Simulation' : app.view?.connected ? app.padName : (app.absent?.title ?? 'Aucune manette')}</b>
          <small>{app.mode === 'simulation' ? app.system?.slots.length ? 'Manette détectée, non utilisée' : 'Signal de test, pas de manette' : app.view?.connected ? `Connectée, ${(app.mode !== 'output' && batteryWords(app.battery)) || `emplacement ${(app.view.slot ?? 0) + 1}`}` : app.unread ? 'Mode non pris en charge' : app.slot >= 0 ? `Recherche limitée à l’emplacement ${app.slot + 1}` : app.absent?.act ? 'Non utilisée : voir l’accueil' : 'Recherche en cours'}</small></span>
      </div>
      <Segmented label="Mode" value={app.mode as Mode} options={MODES} onchange={(m) => void app.setMode(m)} />
      {#if app.mode === 'simulation'}<select class="select" aria-label="Signal de simulation" value={app.signal} onchange={(e) => { app.signal = e.currentTarget.value as typeof app.signal; void app.run(() => api.setSignal(app.signal, 1)); }}>{#each SIGNALS as s (s.id)}<option value={s.id}>{s.label}</option>{/each}</select>{/if}
      <span class="grow"></span>
      {#if app.canUndo || app.canRedo}
        <div class="row steps"><button class="btn icon" aria-label="Annuler le dernier réglage" use:tip={'Annuler le dernier réglage (Ctrl+Z)'} disabled={!app.canUndo} onclick={() => app.undo()}><Icon name="undo" /></button><button class="btn icon" aria-label="Rétablir le réglage" use:tip={'Rétablir le réglage (Ctrl+Y)'} disabled={!app.canRedo} onclick={() => app.redo()}><Icon name="redo" /></button></div>
      {/if}
      {#if app.dirty}
        <div class="row dirty"><button class="btn icon" aria-label="Abandonner les modifications" use:tip={'Abandonner tous les réglages non enregistrés'} onclick={() => app.discard()}><Icon name="reset" /></button><Act kind="primary" why={app.errors.length > 0 && REFUSED} onclick={() => void save()}>{app.locked ? 'Enregistrer sous' : 'Enregistrer'}</Act></div>
      {/if}
      <label class="prof" data-actif={app.settings.activeProfile}><small>Profil actif{app.dirty ? ', modifié' : ''}</small><select class="select" use:picker value={app.settings.activeProfile} onchange={change}>{#each app.profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select></label>
      {#if app.mode === 'output'}<button class="btn stop" onclick={() => void app.stop()} use:tip={'Arrêt d’urgence : Ctrl+Alt+F12'}><Icon name="stop" />Arrêter la sortie</button>
      {:else}<button class="btn out" use:tip={'Envoyer vos réglages aux jeux : conditions et activation'} onclick={() => { void app.refreshSystem(); output = true; }}><span class="o"></span>{app.stopped ? 'Sortie coupée : pourquoi ?' : 'Sortie inactive'}</button>{/if}
      <!-- Ici, et non dans une page : un seul réglage refusé bloque tout le profil. -->
      {#if app.errors.length}<div class="note error refused" role="alert"><Icon name="error" /><span>{app.errors.join('\n')}{'\n'}D’ici là, les derniers réglages valides restent actifs, et vos changements ne sont ni appliqués ni protégés d’un arrêt brutal.</span></div>{/if}
    </div>

    <p class="sr" aria-live="polite">{title}</p>
    <main tabindex="-1" bind:this={main}>{#key app.page}<Current />{/key}</main>
  </div>
{/if}

{#if news}<NewsDialog onclose={() => (news = false)} />{/if}
{#if updating}<UpdateDialog onclose={() => (updating = false)} />{/if}
{#if output}<OutputDialog onclose={() => (output = false)} />{/if}
{#if naming}<Modal title="Enregistrer sous un nouveau nom" onclose={() => (naming = false)}>
  <p class="dim">Native est verrouillé pour rester une référence. Vos réglages iront dans un nouveau profil.</p>
  <form class="stack" onsubmit={async (e) => { e.preventDefault(); if (await app.once(() => app.saveAs(name))) { naming = false; if (next) await app.activate(next); } }}><label class="stack" style="gap:6px">Nom<input class="input" maxlength="60" required bind:value={name} /></label>
    <div class="row" style="justify-content:flex-end"><button class="btn" type="button" onclick={() => (naming = false)}>Annuler</button><button class="btn primary">Enregistrer</button></div></form>
</Modal>{/if}

{#if app.wanted}<Modal title={`Passer à « ${app.profiles.find((p) => p.id === app.wanted)?.name ?? ''} » ?`} onclose={() => (app.wanted = null)}>
  <p>Des réglages de « {app.draft.name} » ne sont pas enregistrés.</p>
  <div class="row wrap" style="justify-content:flex-end"><button class="btn" onclick={() => (app.wanted = null)}>Rester ici</button><Act kind="primary" why={app.errors.length > 0 && REFUSED} onclick={() => void leave(true)}>{app.locked ? 'Enregistrer sous…' : 'Enregistrer et passer'}</Act><button class="btn danger" onclick={() => void leave(false)}>Abandonner et passer</button></div>
</Modal>{/if}

<!-- Le premier bouton reçoit le focus : Alt+F4 puis Entrée ne doit rien perdre. -->
{#if app.closing}<Modal title="Quitter sans enregistrer ?" onclose={() => close(false)}>
  <p>Des réglages de « {app.draft.name} » ne sont pas enregistrés.</p>
  <div class="row" style="justify-content:flex-end"><button class="btn primary" onclick={() => close(false)}>Rester dans VECTOR</button><button class="btn danger" onclick={() => close(true)}>Quitter sans enregistrer</button></div>
</Modal>{/if}

<!-- Vue compacte : un seul message, le plus grave puis le plus récent. Les autres attendent la fenêtre complète. -->
<div class="toasts" class:one={app.mini} aria-live="polite" bind:this={toasts}>
  {#each app.mini ? app.toasts.toSorted((a, b) => gravity(a) - gravity(b) || a.id - b.id).slice(-1) : app.toasts as t (t.id)}<div class="toast {t.level}" role={t.level === 'error' ? 'alert' : 'status'}><Icon name={t.level} size={16} /><span>{t.text}</span><button aria-label="Fermer" data-toast={t.id} onclick={(e) => closeToast(t.id, e.detail === 0)}><Icon name="error" size={14} /></button></div>{/each}
</div>

<style>
  .fatal { min-height: 100%; align-content: start; background: var(--bg); padding: 60px; display: grid; gap: 12px; }
  .shell { height: 100%; display: grid; grid-template: auto minmax(0, 1fr) / 204px minmax(0, 1fr); }
  .shell.small { grid-template-columns: 60px minmax(0, 1fr); }
  nav { grid-row: 1 / 3; display: flex; flex-direction: column; background: var(--bg2); border-right: 1px solid var(--line); padding: 14px 10px; overflow: hidden auto; }
  .brand { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 7px; margin-bottom: 16px; }
  .brand b { font-size: 15px; letter-spacing: 0.12em; }
  .brand svg { flex: none; }
  nav ul { flex: 1; display: flex; flex-direction: column; gap: 2px; }
  nav button { position: relative; display: flex; align-items: center; gap: 12px; width: 100%; height: 38px; padding: 0 10px; border: 0; border-radius: var(--r); background: none; color: var(--text2); cursor: pointer; text-align: left; transition: background var(--t1), color var(--t1); }
  nav button:hover { background: var(--surface); color: var(--text); }
  nav button[aria-current] { background: var(--raised); color: var(--text); }
  nav button[aria-current]::before { content: ''; position: absolute; left: 0; top: 8px; bottom: 8px; width: 3px; border-radius: 2px; background: var(--accent); }
  nav button[aria-current] :global(svg) { color: var(--accent); }
  nav button :global(svg) { flex: none; }
  nav .new { flex: none; color: var(--accent); background: var(--surface); border: 1px solid var(--line2); margin-bottom: 4px; }
  .small nav span, .small .brand b { display: none; }
  .top { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; padding: 9px 16px; background: var(--bg2); border-bottom: 1px solid var(--line); min-height: 58px; }
  .refused { flex: 1 0 100%; max-height: 30vh; overflow-y: auto; }
  .dev { display: flex; align-items: center; gap: 10px; min-width: 170px; }
  .dev b { display: block; font-weight: 600; line-height: 1.25; }
  small { display: block; font-size: 12px; color: var(--text2); line-height: 1.25; }
  .led { width: 9px; height: 9px; border-radius: 50%; background: var(--ok); transition: background var(--t3); }
  .off .led { background: none; border: 2px solid var(--text2); }
  .led.sim { background: var(--warn); border-radius: 2px; }
  /* Se resserre avant que la barre ne passe à la ligne : la page sauterait au premier réglage. */
  .prof { display: flex; flex-direction: column; gap: 1px; flex: 1000 1 98px; min-width: 0; max-width: 164px; }
  .prof small { white-space: nowrap; }
  .prof .select { min-height: 26px; padding: 0 4px; border-color: transparent; background: none; margin-left: -4px; font-weight: 600; width: calc(100% + 4px); }
  .prof .select:hover { border-color: var(--line2); }
  .o { width: 8px; height: 8px; border-radius: 50%; border: 2px solid var(--text2); }
  .stop { background: var(--err); border-color: var(--err); color: var(--on-err); font-weight: 600; }
  .stop:hover:not(:disabled) { background: color-mix(in srgb, var(--err) 85%, var(--text)); }
  .steps { gap: 4px; margin-right: -3px; }
  .dirty { gap: 6px; animation: d var(--t3) var(--ease); }
  @keyframes d { from { opacity: 0; transform: translateX(8px); } }
  main { min-height: 0; overflow: hidden; outline: none; }
  .toasts { position: fixed; left: 50%; translate: -50% 0; bottom: 92px; z-index: 80; display: flex; flex-direction: column; gap: 8px; width: min(400px, calc(100vw - 32px)); }
  @media (max-height: 560px) { .toasts { bottom: 12px; max-height: calc(100vh - 24px); overflow: auto; } }
  .toasts.one { bottom: 6px; width: calc(100vw - 12px); }
  .one .toast { padding: 6px 8px; font-size: 12px; }
  .one .toast span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .toast { display: flex; gap: 10px; align-items: flex-start; padding: 11px 12px; background: var(--raised); border: 1px solid var(--line2); border-radius: 8px; box-shadow: 0 8px 24px var(--shade); font-size: 13.5px; white-space: pre-line; animation: tin var(--t3) var(--ease); }
  .toast span { flex: 1; min-width: 0; max-height: 40vh; overflow: auto; overflow-wrap: anywhere; }
  .toast button { display: grid; padding: 2px; border: 0; background: none; color: var(--text2); cursor: pointer; }
  .toast > :global(svg) { flex: none; margin-top: 2px; }
  .toast.ok > :global(svg) { color: var(--ok); }
  .toast.warn > :global(svg) { color: var(--warn); }
  .toast.error > :global(svg) { color: var(--err); }
  .toast.info > :global(svg) { color: var(--accent); }
  @keyframes tin { from { opacity: 0; transform: translateY(10px); } }
</style>
