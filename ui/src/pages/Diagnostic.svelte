<script lang="ts">
  import { onMount } from 'svelte';
  import Act from '../lib/Act.svelte';
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import { num, pct, signed } from '../lib/format';
  import Ext from '../lib/Ext.svelte';
  import Icon from '../lib/Icon.svelte';
  import { SIDE_LABEL } from '../lib/labels';
  import NoPad from '../lib/NoPad.svelte';
  import OutputDialog from '../lib/OutputDialog.svelte';
  import Polar from '../lib/Polar.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import type { EngineStats, Measures, ReportStats, Summary } from '../lib/types';
  import { fullTurn, measureWords } from '../lib/verdict';

  let stats = $state.raw<EngineStats | null>(null);
  let rep = $state.raw<ReportStats | null>(null);
  let m = $state.raw<Measures | null>(null);
  let measuring = $state(false);
  let source = $state(app.mode);
  let side = $state(app.side);
  let cut = $state(false);
  let dialog = $state(false);
  let sys = $derived(app.system);
  let slots = $derived(sys?.slots.length ?? 0);
  let ms360 = $derived(sys?.devices.some((d) => d.vid === 0x045e && d.pid === 0x028e) ?? false);

  onMount(() => {
    const tick = async (): Promise<void> => {
      if (app.minimized) return;
      stats = (await app.run(() => api.stats())) ?? stats;
      rep = (await app.run(() => api.reportStats())) ?? rep;
    };
    void tick();
    void app.refreshSystem();
    const id = setInterval(tick, 1000);
    return () => {
      clearInterval(id);
      void api.observeReports(false);
      if (measuring) void api.stopRecording();
    };
  });
  // Le moteur a arrêté l'enregistrement : analyser ce morceau comme une mesure complète tromperait.
  let seen = false;
  $effect(() => {
    if (!measuring) return void (seen = false);
    const on = app.view?.recording ?? false;
    const lost = seen && !on;
    seen ||= on;
    if (!lost && app.view?.connected && app.mode === source) return;
    measuring = false;
    cut = true;
    void api.stopRecording();
  });
  async function toggleMeasure(): Promise<void> {
    if (measuring) {
      measuring = false;
      m = (await app.run(() => api.measureEnd())) ?? null;
    } else {
      m = null;
      cut = false;
      source = app.mode;
      side = app.side;
      await app.run(() => api.measureBegin(app.side));
      measuring = true;
    }
  }
  const copy = async (): Promise<void> => {
    const text = await app.run(() => api.diagnosticText());
    if (text === undefined) return;
    if (await navigator.clipboard.writeText(text).then(() => true, () => false)) app.toast('ok', 'Diagnostic copié. Collez-le dans votre message.');
    else app.toast('error', 'Copie refusée par Windows. Utilisez Exporter.');
  };
  const svc = { absent: 'Absent', stopped: 'Installé, arrêté', running: 'Actif', unknown: 'État inconnu : Windows refuse la consultation' };
  const rows = (s: EngineStats): [string, Summary | null, string, string][] => [
    ['Intervalle entre deux lectures', s.loopUs, 'µs', 'Régularité de la boucle VECTOR. Dépend du minuteur Windows, pas de la manette.'],
    ['Intervalle entre changements de paquet', s.packetUs, 'µs', app.mode === 'simulation' ? 'Aucun paquet en simulation : seule une vraie manette en envoie.' : 'Le compteur XInput n’avance que si l’état change : bougez le stick en continu. Jamais plus court que l’intervalle entre deux lectures.'],
    ['Calcul des transformations', s.computeUs, 'µs', 'Mathématiques seules, chronomètre d’une résolution de 0,1 µs. Rien à calculer en mode Analyse.'],
    ['Appel d’envoi vers le pilote', s.sendUs, 'µs', 'Durée de l’appel, uniquement quand la sortie est active.'],
  ];
</script>

{#snippet summary(name: string, s: Summary | null, unit: string, help: string, k = 1, d = 1)}
  <tr><td>{name}<br /><span class="dim small">{help}</span></td>
    {#if s}{#each [s.mean, s.min, s.max, s.median, s.stdDev, s.p95, s.p99] as v, i (i)}<td class="mono">{num(v * k, d)}</td>{/each}<td class="mono">{s.count}</td><td>{unit}</td>
    {:else}<td class="dim" colspan="9">Pas encore de donnée</td>{/if}</tr>
{/snippet}
{#snippet head()}<thead><tr><th>Mesure</th><th class="n">Moyenne</th><th class="n">Min</th><th class="n">Max</th><th class="n">Médiane</th><th class="n">Écart-type</th><th class="n">P95</th><th class="n">P99</th><th class="n">N</th><th>Unité</th></tr></thead>{/snippet}

<div class="page">
  <header><div class="grow"><h1>Diagnostic</h1><p>État du système et mesures, avec leurs limites. Aucune de ces valeurs n’est une latence physique : il faudrait filmer ou instrumenter la manette.</p>
      <p class="small">Un problème ? <Ext to="troubleshooting">Dépannage</Ext> · <Ext to="report">Le signaler</Ext> · <Ext to="exports">Ouvrir le dossier des exports</Ext></p>
      <p class="small">Exporter crée un fichier sur ce PC, Copier donne le même texte à coller dans un message : versions, pilotes, modèles de manettes et mesures. Ni nom, ni profil, ni numéro de série. Rien n’est envoyé.</p></div>
    <button class="btn" onclick={() => app.refreshSystem()}><Icon name="reset" />Actualiser</button>
    <button class="btn" onclick={() => app.run(async () => app.toast('ok', `Enregistré : ${await api.exportDiagnostic()}`))}>Exporter</button>
    <button class="btn" onclick={() => void copy()}><Icon name="copy" />Copier</button></header>

  <section class="section" style="border-top:0;padding-top:0">
    <h2>Sortie et doubles entrées</h2>
    <table class="kv"><tbody>
      <tr><td>Manettes XInput visibles</td><td>{slots} sur 4{sys?.slots.length ? ` (emplacement ${sys.slots.map((s) => s.slot + 1).join(', ')})` : ''}</td></tr>
      <tr><td>Périphériques de jeu</td><td>{sys?.devices.map((d) => `${d.name} [${d.vid.toString(16).padStart(4, '0')}:${d.pid.toString(16).padStart(4, '0')}]`).join(', ') || 'aucun'}</td></tr>
      <tr><td>ViGEmBus (manette virtuelle)</td><td>{sys ? svc[sys.vigem] : ''}</td></tr>
      <tr><td>HidHide (masquage ciblé)</td><td>{sys ? svc[sys.hidhide] : ''}</td></tr>
      <tr><td>Arrêt d’urgence Ctrl+Alt+F12</td><td>{sys?.hotkey ? 'Prêt, y compris en jeu' : 'Indisponible : raccourci pris par un autre logiciel. Utilisez le bouton Arrêter.'}</td></tr>
    </tbody></table>
    {#if app.mode === 'output' && slots > 1}
      <div class="note warn"><Icon name="warn" /><span>VECTOR voit une autre manette en plus de sa propre sortie. Sans masquage, un jeu les voit aussi et peut réagir deux fois ou croire à deux joueurs. Avec HidHide, seul « .\vector-verify liste » montre ce que voit un jeu : il doit afficher une seule manette. <Ext to="outputGuide">Marche à suivre</Ext></span></div>
    {:else if slots > 1}
      <div class="note warn"><Icon name="warn" /><span>{slots} manettes XInput sont visibles. Si une seule est branchée, un autre outil (Steam Input, DS4Windows, reWASD) crée probablement une manette virtuelle.</span></div>
    {:else if ms360 && app.mode !== 'output'}
      <div class="note warn"><Icon name="warn" /><span>Une manette identifiée Xbox 360 est visible alors que la sortie VECTOR est inactive : vraie manette ou manette virtuelle d’un autre outil.</span></div>
    {/if}
    <button class="btn" onclick={() => (dialog = true)}>{app.mode === 'output' ? 'Gérer la sortie' : 'Prérequis et activation de la sortie'}</button>
  </section>

  <section class="section">
    <h2>Mesurer le stick</h2>
    <p>Une mesure par question. Stick lâché, sans y toucher : décalage du centre (drift) et tremblement. Tours complets en butée : circularité. Relâchements répétés : retour au centre. 60 000 lectures au maximum, soit une minute à 1 000 Hz.</p>
    <div class="row wrap"><Segmented label="Stick" value={app.side} options={[{ id: 'left', label: 'Gauche' }, { id: 'right', label: 'Droit' }]} onchange={(s) => { if (!measuring) app.side = s; }} />
      <Act kind={measuring ? '' : 'primary'} why={!app.view?.connected && `${app.absent?.text ?? 'Aucune manette détectée.'} La simulation permet aussi d’essayer.`} onclick={toggleMeasure}>{measuring ? 'Terminer et analyser' : 'Démarrer la mesure'}</Act>
      {#if measuring}<span class="mono dim">{app.view?.recorded ?? 0} lectures</span>{/if}</div>
    {#if app.absent?.act}<p class="dim"><NoPad /></p>{/if}
    {#if cut}<div class="note warn" role="alert" style="margin-top:12px"><Icon name="warn" /><span>Mesure interrompue par un débranchement, une veille ou un changement de mode. Recommencez-la.</span></div>{/if}
    {#if m}
      {#if source === 'simulation'}<div class="note warn" style="margin-top:12px"><Icon name="warn" /><span>Données simulées : ces résultats ne décrivent pas votre manette.</span></div>{/if}
      <p class="dim" style="margin-top:12px">{SIDE_LABEL[side]} : {m.samples} lectures sur {num(m.durationS, 1)} s, à la cadence de lecture de VECTOR.</p>
      <ul style="margin-top:8px">{#each measureWords(m) as t (t)}<li>{t}</li>{/each}</ul>
      {#if m.rest}
        <h3>Repos</h3>
        <p class="dim small">Drift moyen {signed(m.rest.mean.x, 4)} ; {signed(m.rest.mean.y, 4)}. Bruit (écart-type) {num(m.rest.noise.x, 4)} en X et {num(m.rest.noise.y, 4)} en Y. Déplacement du centre pendant la mesure : {num(m.rest.wander, 4)}. Une zone morte de Synapse masque ces défauts.</p>
      {/if}
      <div class="scroll"><table>{@render head()}<tbody>
        {#if m.rest}{@render summary('Distance au centre moyen', m.rest.distance, '%', 'Au repos.', 100, 3)}{/if}
        {#if m.circularity && fullTurn(m.circularity)}{@render summary('Rayon maximal par secteur', m.circularity.radius, '%', `Écart moyen au cercle : ${num(m.circularity.unitError, 2)} %. Secteurs parcourus : ${pct(m.circularity.coverage, 0)}.`, 100, 1)}{/if}
        {#if m.returns}{@render summary(`Retour au centre (${m.returns.events})`, m.returns.settleMs, 'ms', 'Du passage sous 80 % à une position stable à moins de 5 % du repos.')}
          {@render summary('Dépassement au retour', m.returns.overshoot, '%', 'Rebond de l’autre côté du centre.', 100, 2)}{@render summary('Position finale', m.returns.residual, '%', 'Distance au zéro après relâchement.', 100, 2)}{/if}
      </tbody></table></div>
      {#if m.circularity && fullTurn(m.circularity)}<div class="row wrap" style="gap:24px;margin-top:12px"><div style="width:240px;height:240px"><Polar sectors={m.circularity.sectors} /></div>
        <p class="dim">Maximum atteint : droite {num(m.circularity.axisMax[0] ?? 0)}, haut {num(m.circularity.axisMax[1] ?? 0)}, gauche {num(m.circularity.axisMax[2] ?? 0)}, bas {num(m.circularity.axisMax[3] ?? 0)}.</p></div>{/if}
    {/if}
  </section>

  <section class="section">
    <h2>Cadence et coût interne</h2>
    <p>{stats ? `Depuis ${num(stats.elapsedS, 0)} s : ${stats.reads} lectures, ${app.mode === 'simulation' ? 'aucun paquet de manette en simulation' : `${stats.newPackets} avec un nouvel état, ${stats.missed} états intermédiaires non lus`}, ${stats.overruns} tours en retard.` : ''} Statistiques sur les 8 192 dernières valeurs.</p>
    <div class="scroll"><table>{@render head()}<tbody>
      {#if stats}{#each rows(stats) as r (r[0])}{@render summary(r[0], r[1], r[2], r[3])}{/each}{/if}
      {#if rep && (rep.active || rep.messages)}{@render summary('Messages HID des manettes', rep.intervalUs, 'µs', `${rep.messages} messages, ${rep.reports} rapports en ${num(rep.elapsedS, 1)} s${rep.elapsedS > 0.5 ? `, soit ${num(rep.reports / rep.elapsedS, 0)} rapports/s` : ''}. Toutes les manettes confondues, sortie de VECTOR comprise. Mesure la file de messages Windows, pas l’USB.`)}{/if}
    </tbody></table></div>
    <div class="row wrap" style="margin-top:12px">
      <button class="btn" aria-pressed={rep?.active ?? false} onclick={() => app.run(async () => { await api.observeReports(!rep?.active); rep = await api.reportStats(); })}>{rep?.active ? 'Arrêter' : 'Compter'} les rapports HID</button>
      <button class="btn ghost" onclick={() => app.run(() => api.resetStats())}>Remettre à zéro</button></div>
    <p class="dim small" style="margin:12px 0 0">Razer annonce jusqu’à 8 000 Hz sur PC. VECTOR ne reprend pas ce chiffre : il affiche ce qu’il observe. « États non lus » compte les sauts du compteur XInput entre deux lectures.</p>
  </section>
</div>
{#if dialog}<OutputDialog onclose={() => (dialog = false)} />{/if}

<style>
  .kv { margin-bottom: 14px; max-width: 760px; }
  .kv td:first-child { color: var(--text2); width: 260px; }
  .note { margin-bottom: 14px; max-width: 90ch; }
  h3 { margin-top: 14px; }
</style>
