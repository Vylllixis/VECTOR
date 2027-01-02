<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import Act from '../lib/Act.svelte';
  import CenterDialog from '../lib/CenterDialog.svelte';
  import { date, num, pct, signed } from '../lib/format';
  import Icon from '../lib/Icon.svelte';
  import { CALIB, SIDE_LABEL } from '../lib/labels';
  import Polar from '../lib/Polar.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import StickPlot from '../lib/StickPlot.svelte';
  import { uncentered } from '../lib/parts';
  import { drift, same, trendWords } from '../lib/trend';
  import type { CalibEntry, CalibReport, Vec2 } from '../lib/types';
  import { calibWords, gameWords } from '../lib/verdict';

  /** -1 : pas commencé. 0 à 4 : captures. 5 : résultats. */
  let step = $state(-1);
  let left = $state(0);
  let running = $state(false);
  let report = $state.raw<CalibReport | null>(null);
  let failure = $state('');
  let before = $state(false);
  let timer = 0;
  let source = $state(app.mode);
  let slot: number | null = null;
  /** Change à chaque arrêt : une réponse tardive du moteur ne s'applique pas à la tentative suivante. */
  let attempt = 0;
  let cur = $derived(CALIB[step]);
  /** Calibrations gardées, et pourquoi elles ne se lisent pas. */
  let kept = $state.raw<CalibEntry[]>([]);
  let keptError = $state('');
  let erasing = $state(false);
  /** Centre mesuré sur une vraie manette, à reporter sur d'autres profils. */
  let sharing = $state.raw<Vec2 | null>(null);
  /** Sans manette identifiée, le dernier modèle mesuré. */
  let model = $derived(app.padModel ?? kept.filter((e) => e.side === app.side).at(-1)?.pad ?? '');
  let past = $derived(same(kept, app.side, model));
  const keep = async (): Promise<void> => {
    // Le stick affiché peut changer pendant que Windows répond.
    const side = app.side;
    await app.refreshSystem();
    const pad = app.padModel;
    if (pad) await load(() => api.keepCalibration(side, pad));
    else keptError = 'Mesure non gardée dans le suivi : VECTOR ne sait pas laquelle des manettes branchées il a mesurée. Ne laissez que la vôtre, puis recommencez.';
  };
  /** La question remplace le bouton : le focus suit, et reste sur le choix prudent. */
  let eraser = $state<HTMLElement>();
  const ask = async (on: boolean): Promise<void> => {
    erasing = on;
    await tick();
    (eraser?.querySelector<HTMLElement>('[data-first]') ?? cols?.querySelector('h2'))?.focus({ preventScroll: true });
  };
  const load = async (f: () => Promise<CalibEntry[]>): Promise<void> => {
    try {
      kept = await f();
      keptError = '';
    } catch (e) {
      keptError = String(e);
    }
  };
  void load(api.calibrations);
  const erase = async (): Promise<void> => {
    await load(async () => (await api.clearCalibrations(), []));
    await ask(false);
  };

  const stop = (): void => {
    clearInterval(timer);
    attempt++;
    running = false;
  };
  onDestroy(() => {
    stop();
    void api.stopRecording();
  });
  // Changer de mode arrête l'enregistrement et peut mêler une vraie manette et une simulation.
  $effect(() => {
    const other = app.mode !== 'simulation' && !!app.view?.connected && app.view.slot !== slot;
    if (step < 0 || step > 4 || (app.mode === source && !other)) return;
    stop();
    void api.stopRecording();
    step = -1;
    failure = `${app.mode === source ? 'VECTOR lit maintenant une autre manette, ou la même sur un autre emplacement' : 'Le mode a changé pendant la calibration'} : les captures ont été abandonnées.`;
  });
  // Une autre manette a pu être branchée à la place : XInput ne les distingue pas. Une coupure brève ne compte pas.
  let absent = $derived(step >= 0 && step <= 4 && source !== 'simulation' && !app.view?.connected);
  $effect(() => {
    if (!absent) return;
    const id = setTimeout(() => {
      stop();
      void api.stopRecording();
      step = -1;
      failure = 'Manette déconnectée : les captures ont été abandonnées, car une autre manette a pu prendre sa place. Rebranchez la vôtre, puis recommencez.';
    }, 700);
    return () => clearTimeout(id);
  });
  async function begin(): Promise<void> {
    if (!app.view?.connected) return app.toast('warn', `${app.absent?.text ?? 'Aucune manette détectée.'} La simulation permet aussi de découvrir les étapes.`);
    source = app.mode;
    slot = app.view.slot;
    before = app.mode === 'preview';
    report = null;
    failure = '';
    await app.run(() => api.calibBegin());
    step = 0;
  }
  async function capture(): Promise<void> {
    const c = cur;
    if (!c || running) return;
    failure = '';
    running = true;
    const mine = ++attempt;
    await app.run(() => api.calibStep(app.side, c.id));
    if (mine !== attempt) return;
    let seen = false;
    const end = performance.now() + c.seconds * 1000;
    left = c.seconds;
    timer = window.setInterval(async () => {
      left = Math.max(0, (end - performance.now()) / 1000);
      const cut = seen && !app.view?.recording;
      seen ||= !!app.view?.recording;
      if (cut || !app.view?.connected) {
        stop();
        failure = cut && app.view?.connected ? 'Capture interrompue. Recommencez cette étape.' : 'Manette déconnectée. Rebranchez-la puis recommencez cette étape.';
        return;
      }
      if (left > 0) return;
      clearInterval(timer);
      await app.run(() => api.stopRecording());
      await finish(step, mine);
      if (mine === attempt) running = false;
    }, 50);
  }
  /** Une étape ratée se refait tout de suite, sans attendre la fin des cinq. */
  async function finish(done: number, mine: number): Promise<void> {
    try {
      const r = await api.calibReport(app.draft[app.side]);
      if (mine !== attempt) return;
      if (done === 4) {
        report = r;
        step = 5;
        if (source !== 'simulation') void keep();
        return;
      }
    } catch (e) {
      const text = String(e);
      const named = ['repos', 'rotation', 'directions', 'diagonales', 'relâchement'].findIndex((k) => text.includes(`Étape ${k}`));
      const at = named < 0 ? done : named; // sans étape nommée, recommencer du début ne changerait rien
      if (mine !== attempt) return;
      if (at <= done) {
        failure = text;
        step = at;
        return;
      }
    }
    step += 1;
  }
  /** « Commencer » et « Démarrer la capture » disparaissent : le focus va au titre, qui est alors lu. */
  let cols: HTMLElement;
  let phase = -1;
  $effect(() => {
    const now = step < 0 ? -1 : step === 5 ? 5 : 0;
    if (now === phase) return;
    phase = now;
    void tick().then(() => {
      if (document.activeElement === document.body) cols?.querySelector('h2')?.focus({ preventScroll: true });
    });
  });
  const REFUSED = 'Corrigez d’abord le réglage signalé en rouge, en haut : la correction ne serait pas appliquée.';
  async function apply(): Promise<void> {
    if (app.errors.length) return app.toast('warn', REFUSED);
    // Recalculée sur les réglages du moment : le profil a pu changer depuis l'analyse, ou pendant ce calcul.
    let r: CalibReport | undefined;
    for (let base = null; base !== app.draft[app.side]; ) {
      const now = (base = app.draft[app.side]);
      r = await app.run(() => api.calibReport(now));
      if (!r || step !== 5) return;
    }
    const fixed = r?.proposal;
    if (!fixed) return;
    app.editStick('calibration', (s) => Object.assign(s, structuredClone(fixed)));
    if (app.mode === 'analysis' && !before) void app.setMode('preview');
    if (source === 'simulation') app.toast('warn', 'Correction simulée, appliquée pour essayer : elle ne décrit pas votre manette. Ctrl+Z pour l’annuler.');
    else app.toast('ok', 'Correction appliquée, pas encore enregistrée. Cliquez sur Enregistrer pour la garder, ou Ctrl+Z pour l’annuler.');
  }
</script>

{#snippet history()}
  {#if keptError}<div class="note warn"><Icon name="warn" /><span>{keptError}</span></div>{/if}
  {#if past.length}
    <h3>Suivi de ce stick</h3>
    <p>{trendWords(past)}</p>
    <table class="past"><thead><tr><th>Date</th><th>Écart du centre</th><th>Tremblement</th><th>Retour</th></tr></thead>
      <tbody>{#each past.slice(0, 10) as e (e.at)}<tr><td>{date(e.at)}</td><td class="mono">{pct(drift(e))}</td><td class="mono">{pct(e.noise)}</td><td class="mono">{pct(e.release)}</td></tr>{/each}</tbody></table>
    <p class="dim small">« {model} », gardé sur ce PC seulement. Deux manettes du même modèle sont confondues, et un réglage changé dans Synapse fausse la comparaison.</p>
  {/if}
  {#if kept.length || keptError}
    <div class="row wrap" bind:this={eraser}>{#if erasing}<span role="alert">Effacer toutes les mesures, des deux sticks et de toutes les manettes ?</span><button class="btn" onclick={erase}>Effacer</button><button class="btn ghost" data-first onclick={() => void ask(false)}>Garder</button>{:else}<button class="btn ghost" data-first onclick={() => void ask(true)}>Effacer le suivi</button>{/if}</div>
  {/if}
{/snippet}

{#snippet share(c: Vec2)}
  <!-- Au-delà, la calibration elle-même refuse de corriger. -->
  {#if Math.hypot(c.x, c.y) <= 0.3 && uncentered(app.profiles, app.settings.activeProfile, app.side, c).length}<button class="btn" onclick={() => (sharing = c)}>Corriger aussi d’autres profils…</button>{/if}
{/snippet}

{#snippet fake(text: string)}<div class="note warn"><Icon name="warn" /><span>{text}</span></div>{/snippet}

<div class="page">
  <header>
    <div class="grow"><h1>Calibration</h1><p>Cinq captures puis une analyse. La correction est logicielle, facultative et annulable : la manette n’est pas modifiée.</p></div>
    {#if step < 0}<Segmented label="Stick" value={app.side} options={[{ id: 'left', label: 'Gauche' }, { id: 'right', label: 'Droit' }]} onchange={(s) => (app.side = s)} />{/if}
  </header>

  <ol class="steps">
    {#each [...CALIB.map((c) => c.title), 'Analyse'] as t, i (t)}<li class:done={i < step} class:now={i === step} aria-current={i === step ? 'step' : undefined}><span>{#if i < step}<Icon name="ok" size={13} />{:else}{i + 1}{/if}</span>{t}</li>{/each}
  </ol>

  <div class="cols" bind:this={cols}>
    <div class="plot"><StickPlot view="input" plain seconds={cur?.id === 'rest' ? 0.3 : 4} /></div>
    <div class="stack">
      {#if step === -1}
        <h2 tabindex="-1">{SIDE_LABEL[app.side]}</h2>
        {#if app.mode === 'simulation'}{@render fake('Simulation en cours : vous pouvez découvrir les étapes, mais seule une vraie manette peut être calibrée.')}{/if}
        <p class="dim">Comptez environ une minute. Commencez manette posée, sans toucher le stick.</p>
        <Act kind="primary" why={app.errors.length > 0 && REFUSED} onclick={begin}>Commencer</Act>
        {#if past[0]}<p class="game">{gameWords(past[0])} D’après votre calibration du {date(past[0].at)}.</p>
          <div class="row">{@render share(past[0].center)}</div>{/if}
        {@render history()}
      {:else if cur}
        <div class="stack" aria-live="polite"><h2 tabindex="-1">{cur.title}</h2>
          <p class="big">{cur.text}</p></div>
        <div class="count"><div class="fill" style="transform:scaleX({running ? 1 - left / cur.seconds : 0})"></div></div>
        <p class="mono dim">{running ? `${num(left, 1)} s, ${app.view?.recorded ?? 0} lectures` : `${cur.seconds} s de capture`}</p>
        <div class="row"><button class="btn primary" aria-disabled={running} onclick={capture}>{running ? 'Capture en cours' : 'Démarrer la capture'}</button>
          <button class="btn ghost" onclick={() => { stop(); void api.stopRecording(); step = -1; failure = ''; }}>Abandonner</button></div>
      {:else if report}
        {@const r = report}
        <h2 tabindex="-1">Résultats, {SIDE_LABEL[app.side].toLowerCase()}</h2>
        {#if source === 'simulation'}{@render fake('Données simulées : ces résultats et cette correction ne décrivent pas votre manette.')}{/if}
        <ul class="says">{#each calibWords(r) as t (t)}<li>{t}</li>{/each}
          {#if source !== 'simulation'}<li><b>{gameWords(r)}</b></li>{/if}</ul>
        <ul class="notes">{#each r.notes as n (n)}<li>{n}</li>{/each}</ul>
        <div class="row wrap"><button class="btn primary" onclick={apply}>Appliquer la correction</button>{#if source !== 'simulation'}{@render share(r.proposal.center)}{/if}<button class="btn" disabled={!app.canUndo} onclick={() => app.undo()}><Icon name="undo" />Annuler</button><button class="btn ghost" onclick={() => (step = -1)}>Recommencer</button><button class="btn ghost" onclick={() => { app.side = app.side === 'left' ? 'right' : 'left'; step = -1; }}>Calibrer l’autre stick</button></div>
        <table><tbody>
          <tr><td>Centre au repos</td><td class="mono">{signed(r.center.x)} ; {signed(r.center.y)}</td></tr>
          <tr><td>Bruit au repos, P99</td><td class="mono">{pct(r.rest.p99, 2)}</td></tr>
          <tr><td>Erreur de retour</td><td class="mono">{pct(r.releaseError, 2)}</td></tr>
          <tr><td>Dispersion du rayon, depuis le point d’arrêt</td><td class="mono">{num(r.circularityError, 2)} %</td></tr>
          <tr><td>Droite, haut, gauche, bas, depuis le point d’arrêt</td><td class="mono">{r.cardinals.map((v) => num(v, 2)).join('  ')}</td></tr>
          <tr><td>NE, NO, SO, SE, depuis le point d’arrêt</td><td class="mono">{r.diagonals.map((v) => num(v, 2)).join('  ')}</td></tr>
          <tr><td>Échantillons au repos</td><td class="mono">{r.rest.count}</td></tr>
        </tbody></table>
        <div style="height:210px"><Polar sectors={r.sectors} /></div>
        <p class="dim small">Ces valeurs portent sur les données fournies par Windows. Un réglage déjà actif dans Synapse, comme une zone morte, y est inclus.</p>
        {#if source !== 'simulation'}{@render history()}{/if}
      {/if}
      {#if failure}<div class="note error" role="alert"><Icon name="error" /><span>{failure}</span></div>{/if}
    </div>
  </div>
</div>

{#if sharing}<CenterDialog side={app.side} center={sharing} onclose={() => (sharing = null)} />{/if}

<style>
  .steps { display: flex; flex-wrap: wrap; gap: 6px 22px; margin-bottom: 20px; color: var(--text2); }
  .steps li { display: flex; align-items: center; gap: 8px; transition: color var(--t3); }
  .steps span { display: grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; border: 1px solid var(--line2); font: 12px var(--mono); }
  .steps .now { color: var(--text); font-weight: 600; }
  .steps .now span { border-color: var(--accent); color: var(--accent); }
  .steps .done span { background: var(--ok); border-color: var(--ok); color: var(--on-ok); }
  .cols { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(300px, 1fr); gap: 32px; }
  .plot { height: min(62vh, 560px); }
  .big { font-size: 17px; }
  .count { height: 6px; border-radius: 3px; background: var(--line); overflow: hidden; }
  .fill { height: 100%; background: var(--accent); transform-origin: left; }
  .says { display: flex; flex-direction: column; gap: 6px; }
  .notes { display: flex; flex-direction: column; gap: 6px; font-size: 13px; }
  .stack > :global(.btn) { align-self: flex-start; }
  @media (max-width: 860px) { .cols { grid-template-columns: 1fr; } .plot { height: 320px; } }
</style>
