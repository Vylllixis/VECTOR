<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import { api } from './api';
  import { app } from './app.svelte';
  import { ECHO, EchoCheck, type Echo } from './echo';
  import Ext from './Ext.svelte';
  import Icon from './Icon.svelte';
  import NoPad from './NoPad.svelte';
  import Modal from './Modal.svelte';
  let { onclose }: { onclose: () => void } = $props();
  let ok = $state(false);
  let busy = $state(false);
  let s = $derived(app.system);
  /** XInput ne dit pas si une manette est physique : VECTOR signale ce qui peut tromper, sans l'affirmer. */
  let doubt = $derived.by(() => {
    const n = s?.slots.length ?? 0;
    if (app.mode === 'simulation') return '';
    if (n > 1) return `${n} manettes visibles : vérifiez que VECTOR lit la bonne en bougeant un stick, sinon choisissez-la dans Paramètres`;
    return s?.devices.some((d) => d.vid === 0x045e && d.pid === 0x028e) ? 'Cette manette se présente comme une Xbox 360 : ce peut être celle d’un autre outil (Steam Input, DS4Windows)' : '';
  });
  let checks = $derived([
    ...(app.errors.length ? [{ ok: false, yes: '', no: 'Un réglage est refusé : le jeu recevrait les derniers réglages valides, pas ceux affichés', soft: true }] : []),
    { ok: app.view?.connected && app.mode !== 'simulation', yes: `Manette lue : ${app.padName}, emplacement ${(app.view?.slot ?? 0) + 1}`, no: app.mode === 'simulation' ? 'Quittez la simulation : elle n’est jamais transmise' : '' },
    ...(app.mode !== 'output' && app.view?.connected && doubt ? [{ ok: false, yes: '', no: doubt, soft: true }] : []),
    { ok: s?.vigem === 'running', yes: 'Pilote ViGEmBus actif', soft: s?.vigem === 'unknown', no: s?.vigem === 'unknown' ? 'État du pilote ViGEmBus inconnu : Windows refuse la consultation. L’activation dira s’il répond' : s?.vigem === 'stopped' ? 'Pilote ViGEmBus installé mais arrêté : redémarrez Windows, puis réinstallez-le si rien ne change' : 'Pilote ViGEmBus absent. VECTOR ne l’installe jamais lui-même.' },
    {
      ok: app.mode === 'output' ? s?.hiding === 'hidden' : s?.hidhide === 'running' && app.settings.hidePad,
      yes: app.mode === 'output' ? 'Vraie manette cachée aux jeux, contrôlé à l’activation' : 'HidHide actif : VECTOR cachera la vraie manette aux jeux, et la rendra à l’arrêt',
      no: app.mode === 'output' && s?.hiding === 'unverified' ? 'Masquage demandé, mais pas contrôlé : vérifiez que le jeu ne voit qu’une manette' : s?.hidhide !== 'running' ? `HidHide ${s?.hidhide === 'stopped' ? 'installé mais arrêté' : s?.hidhide === 'unknown' ? 'dans un état inconnu' : 'absent'} : le jeu verra deux manettes, et Rocket League peut passer en écran partagé` : 'La vraie manette n’est pas cachée : le jeu verra deux manettes',
      soft: true,
    },
    { ok: s?.hotkey, yes: 'Arrêt d’urgence Ctrl+Alt+F12 prêt', no: 'Raccourci d’urgence indisponible, bouton Arrêter seulement', soft: true },
  ]);
  let end = $state<HTMLButtonElement>();
  let echo = $state<Echo>('wait');
  let check = new EchoCheck();
  $effect(() => {
    const v = app.view;
    if (v?.mode !== 'output') {
      check = new EchoCheck();
      echo = 'wait';
    } else if (v.connected) {
      const now = check.push(v.trace.output, v.observed, v.t);
      // Gardé pour le diagnostic : il ne se voit plus une fois la sortie arrêtée.
      if (now !== untrack(() => echo) && now !== 'wait') void api.noteEcho(now, check.gap).catch(() => {});
      echo = now;
    }
  });
  // Le pilote ou la manette peuvent arriver pendant que ce dialogue est ouvert.
  onMount(() => {
    const id = setInterval(() => {
      // Sortie active : cette relecture passe par le fil qui lit la manette, rien ne doit le retarder.
      if (app.mode !== 'output' && !app.minimized) void app.watchSystem();
    }, 2000);
    return () => clearInterval(id);
  });
  let ready = $derived(checks.every((c) => c.ok || c.soft));
  async function activate(): Promise<void> {
    busy = true;
    const from = app.mode;
    const on = await app.setMode('output', () => cancelled);
    busy = false;
    if (on && !cancelled) {
      await app.refreshSystem();
      if (app.system?.hiding === 'unverified') app.toast('warn', 'VECTOR a demandé à HidHide de cacher la vraie manette, mais n’a pas pu le contrôler. Si le jeu en voit deux, arrêtez la sortie.');
    }
    if (!cancelled) {
      if (!on) return onclose();
      // Reste ouverte : le contrôle de la manette virtuelle s'y fait tout de suite.
      await tick();
      return end?.focus();
    }
    // Annulée avant même que le moteur ne commence : l'arrêt est redemandé. L'arrêt ramène en analyse.
    if (on) await app.stop();
    if (from === 'preview') await app.setMode('preview');
  }
  let cancelled = false;
  /** Fermer pendant l'activation l'annule : la sortie ne démarre jamais dans le dos de la personne. */
  function shut(): void {
    if (busy) {
      cancelled = true;
      void app.stop();
    }
    onclose();
  }
</script>

<Modal title="Sortie vers les jeux" onclose={shut}>
  {#if app.stopped && app.mode !== 'output'}<div class="note warn"><Icon name="warn" /><span>Dernière coupure : {app.stopped}</span></div>{/if}
  <p>VECTOR crée une manette Xbox 360 virtuelle et lui transmet l’état transformé. La manette disparaît dès l’arrêt.</p>
  {#if app.mode === 'output' && app.view?.connected}<div class="note" class:warn={echo === 'absent' || echo === 'differs'} role="status"><Icon name={echo === 'ok' ? 'ok' : echo === 'wait' ? 'info' : 'warn'} /><span>{ECHO[echo]}</span></div>{/if}
  <ul>{#each checks as c, i (i)}<li class:bad={!c.ok && !c.soft} class:soft={!c.ok && c.soft} class:good={c.ok}><Icon name={c.ok ? 'ok' : c.soft ? 'warn' : 'error'} size={16} /><span>{#if c.ok}{c.yes}{:else if c.no}{c.no}{:else}<NoPad />{/if}</span></li>{/each}</ul>
  <div class="note warn"><Icon name="warn" /><span>Aucune position officielle d’Epic ou de Psyonix sur les manettes virtuelles n’a été trouvée. N’utilisez pas la sortie en ligne : limitez-vous à vector-verify et à l’entraînement hors ligne sans anti-triche.</span></div>
  {#if s?.vigem === 'absent'}<p>Il faut d’abord installer le pilote vous-même : <Ext to="vigem">ViGEmBus 1.22.0, page officielle</Ext>. Il est signé, mais n’est plus maintenu depuis 2023. Sans lui, tout le reste de VECTOR fonctionne.</p>{/if}
  {#if s?.hidhide === 'absent'}<p>Pour que le jeu ne voie qu’une manette, installez aussi vous-même <Ext to="hidhide">HidHide, page officielle</Ext>, puis redémarrez Windows. VECTOR s’occupe du reste.</p>{/if}
  <p class="dim small"><Ext to="outputGuide">Guide de la sortie</Ext> : installation, masquage de la vraie manette, retour en arrière.</p>
  <label class="row"><input type="checkbox" checked={app.settings.rumble} disabled={busy} onchange={(e) => void app.saveSettings({ rumble: e.currentTarget.checked })} />Faire vibrer la vraie manette quand le jeu le demande.</label>
  {#if app.mode === 'output'}
    <div class="row end"><button class="btn" data-close bind:this={end} onclick={onclose}>Fermer</button><button class="btn danger" onclick={() => { void app.stop(); onclose(); }}><Icon name="stop" />Arrêter la sortie</button></div>
  {:else}
    {#if s && s.hidhide !== 'absent'}
      <label class="row"><input type="checkbox" checked={app.settings.hidePad} disabled={busy} onchange={(e) => void app.saveSettings({ hidePad: e.currentTarget.checked })} />Cacher la vraie manette aux jeux pendant la sortie.</label>
      <p class="dim small">Activez la sortie avant de lancer le jeu : un jeu déjà ouvert peut garder la vraie manette.</p>
    {/if}
    <label class="row"><input type="checkbox" bind:checked={ok} disabled={!ready} />J’ai compris ces limites et je veux activer la sortie.</label>
    <div class="row end"><button class="btn" onclick={shut}>{busy ? 'Annuler' : 'Fermer'}</button><button class="btn primary" disabled={!ready || !ok || busy} onclick={activate}>{busy ? 'Activation en cours…' : 'Activer la sortie'}</button></div>
  {/if}
</Modal>

<style>
  ul { display: flex; flex-direction: column; gap: 7px; }
  li { display: flex; align-items: center; gap: 9px; }
  .good :global(svg) { color: var(--ok); }
  .bad :global(svg) { color: var(--err); }
  .soft :global(svg) { color: var(--warn); }
  .end { justify-content: flex-end; }
</style>
