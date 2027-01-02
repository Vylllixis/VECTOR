<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { picker } from '../lib/picker';
  import Act from '../lib/Act.svelte';
  import { app } from '../lib/app.svelte';
  import { api } from '../lib/api';
  import { decode, encode, MESSAGE } from '../lib/code';
  import { diff } from '../lib/diff';
  import Ext from '../lib/Ext.svelte';
  import { date, pct } from '../lib/format';
  import Icon from '../lib/Icon.svelte';
  import { differing, PARTS, take, type Part } from '../lib/parts';
  import Modal from '../lib/Modal.svelte';
  import Shapes from '../lib/Shapes.svelte';
  import Toggle from '../lib/Toggle.svelte';
  import type { Deleted, Profile, Rule } from '../lib/types';

  let dialog = $state<{ kind: 'new' | 'rename' | 'delete' | 'history' | 'compare' | 'center' | 'share'; p: Profile } | null>(null);
  let name = $state('');
  let note = $state('');
  let revs = $state.raw<{ rev: string; savedAt: number }[]>([]);
  /** Version de l'historique dont les différences sont affichées. */
  let seen = $state.raw<{ rev: string; p: Profile } | null>(null);
  const see = async (p: Profile, rev: string): Promise<void> => {
    const v = seen?.rev === rev ? null : await app.run(() => api.revision(p.id, rev));
    seen = v ? { rev, p: v } : null;
  };
  /** Le profil actif se compare avec ses modifications en cours. */
  const now = (p: Profile): Profile => (p.id === app.settings.activeProfile ? app.draft : p);
  /** Profil actif dont des réglages ne sont pas enregistrés. */
  const pending = (p: Profile): boolean => p.id === app.settings.activeProfile && app.dirty;
  const linked = (p: Profile): string[] => app.settings.rules.filter((r) => r.profile === p.id).map((r) => r.exe);
  /** Profils supprimés que l'historique garde encore. */
  let gone = $state.raw<Deleted[]>([]);
  let bin = $state<HTMLDetailsElement>();
  let title: HTMLElement;
  const lookGone = async (): Promise<void> => {
    gone = await api.deletedProfiles().catch(() => []);
  };
  onMount(() => void lookGone());
  const undelete = (g: Deleted): Promise<void> =>
    app.once(async () => {
      const p = await app.run(() => api.undeleteProfile(g.id));
      if (!p) return;
      app.profiles = await api.profiles();
      await lookGone();
      app.toast('ok', `Profil « ${p.name} » remis dans la liste, avec son historique. Si un jeu lui était associé, associez-le de nouveau plus bas.`);
      // Le bouton a disparu : le focus reste à côté.
      await tick();
      (bin?.querySelector('summary') ?? title).focus({ preventScroll: true });
    });
  let exe = $state('');
  /** Programmes ouverts sans règle, proposés dans le champ. */
  let programs = $state.raw<string[]>([]);
  const look = async (): Promise<void> => {
    programs = await api.programs().catch(() => []);
  };
  let free = $derived(programs.filter((x) => !app.settings.rules.some((r) => r.exe.toLowerCase() === x.toLowerCase())));
  let target = $state('native');
  /** Le profil choisi pour une règle a pu être supprimé entre-temps. */
  $effect(() => {
    if (!app.profiles.some((p) => p.id === target)) target = 'native';
  });
  let file = $state<HTMLInputElement>();
  /** Code du profil partagé, et texte collé à l'import. */
  let code = $state('');
  /** Ce qui vient d'être fait, dit dans la fenêtre de partage. */
  let shared = $state('');
  let importing = $state(false);
  let pasted = $state('');
  const open = async (kind: NonNullable<typeof dialog>['kind'], p: Profile): Promise<void> => {
    name = kind === 'new' ? `${[...p.name].slice(0, 52).join('')} (copie)` : p.name;
    note = p.description;
    seen = null;
    if (kind === 'history') revs = (await app.run(() => api.history(p.id))) ?? [];
    if (kind === 'share') {
      shared = '';
      code = (await app.run(() => encode(p))) ?? '';
      if (!code) return;
    }
    dialog = { kind, p };
  };
  const copy = async (): Promise<void> => {
    shared = '';
    if (await navigator.clipboard.writeText(code).then(() => true, () => false)) shared = 'Code copié.';
    else app.toast('error', 'Copie refusée par Windows. Cliquez dans le code, puis Ctrl+A et Ctrl+C.');
  };
  /** Un changement de profil abandonne le brouillon : l'utilisateur choisit d'abord. */
  const guard = (): boolean => {
    if (app.dirty) app.toast('warn', 'Enregistrez ou annulez d’abord les modifications en cours.');
    return !app.dirty;
  };
  /** Reprend une partie du profil comparé, dans les réglages en cours : rien n'est enregistré. */
  const grab = (from: Profile, part: Part, label: string): void => {
    app.edit(`reprise.${part}`, (p) => take(p, from, part));
    app.toast('ok', `${label} : réglages de « ${from.name} » repris, pas encore enregistrés. Ctrl+Z pour annuler.`);
  };
  const submit = (): Promise<void> => app.once(apply);
  /** Fermer sans choisir garde le centre : cela se dit, avec l'endroit où le changer. */
  const keepCenter = (): void => {
    dialog = null;
    app.toast('ok', 'Centre conservé. Il se modifie dans le Stick Lab, section Centre et filtres.');
  };
  async function apply(): Promise<void> {
    const d = dialog;
    if (!d) return;
    // Rien de changé : une version de plus chasserait un vrai réglage de l'historique.
    if (d.kind === 'rename' && name.trim() === d.p.name && note.trim() === d.p.description) return void (dialog = null);
    await app.leaveB();
    const mine = d.kind === 'new' && pending(d.p);
    let got = name.trim();
    const done = await app.run(async () => {
      if (mine) {
        const p = await app.saveAs(name);
        if (!p) return false; // l'erreur est déjà affichée
        got = p.name;
      } else if (d.kind === 'new') got = (await api.createProfile(d.p.id, name)).name;
      else if (d.kind === 'rename') got = (await api.saveProfile({ ...d.p, name, description: note.trim() })).name;
      else if (d.kind === 'center') await api.saveProfile({ ...d.p, left: { ...d.p.left, center: { x: 0, y: 0 } }, right: { ...d.p.right, center: { x: 0, y: 0 } } });
      else await api.deleteProfile(d.p.id);
      return true;
    });
    if (!done) return;
    const other = got === name.trim() ? '' : ` Ce nom existe déjà : il s’appelle « ${got} ».`;
    const said = { new: `${mine ? 'Profil créé avec vos réglages en cours. Il est maintenant actif.' : 'Profil créé.'}${other}`, rename: `Nom et note enregistrés.${other}`, center: 'Centre remis à zéro. Vérifiez les zones mortes, ou calibrez votre manette avec ce profil.', delete: 'Profil supprimé. Il reste dans « Profils supprimés », sous la liste.' };
    app.toast('ok', said[d.kind as keyof typeof said]);
    // Profil actif supprimé : la fenêtre reste jusqu'à ce que Native soit en place, rien ne se change entre-temps.
    const wasActive = d.kind === 'delete' && d.p.id === app.settings.activeProfile;
    if (wasActive) await app.run(() => app.reloadAll());
    dialog = null;
    if (mine) return void (await app.refreshCompare());
    if (d.kind === 'delete') {
      await lookGone();
      // La suppression retire aussi les règles et le profil B associés.
      if (wasActive) return void (await app.refreshCompare());
      await app.syncSettings();
    }
    await refresh(d.p.id);
  }
  /** Relit la liste sans toucher au brouillon, sauf si le profil actif a changé. */
  async function refresh(id: string): Promise<void> {
    if (id === app.settings.activeProfile) await app.reload();
    else {
      app.profiles = await api.profiles();
      await app.refreshCompare();
    }
  }
  /** Restaure une version de l'historique, ou la version fournie. */
  const restore = (p: Profile, rev: string | null): Promise<void> => app.once(() => bringBack(p, rev));
  async function bringBack(p: Profile, rev: string | null): Promise<void> {
    if (p.id === app.settings.activeProfile && !guard()) return;
    await app.leaveB();
    if (!(await app.run(() => (rev ? api.restore(p.id, rev) : api.resetBuiltin(p.id))))) return;
    dialog = null;
    await refresh(p.id);
    app.toast('ok', 'Version restaurée. L’état précédent est conservé dans l’historique.');
  }
  async function importFile(): Promise<void> {
    const f = file?.files?.[0];
    if (file) file.value = '';
    if (!f) return;
    // Une clé USB retirée ou un fichier en ligne seulement : l'échec de lecture se dit.
    const text = f.size <= 16 << 20 ? await app.run(() => f.text()) : '';
    if (text === undefined) return;
    if (/"format":\s*"vector-sauvegarde"/.test(text.slice(0, 200))) return app.once(() => bringAll(text));
    if (f.size > 262144) return app.toast('error', 'Fichier trop volumineux pour un profil.');
    await bringIn(async () => text);
  }
  const count = (n: number, word: string): string => `${n} ${word}${n > 1 ? 's' : ''}`;
  async function bringAll(text: string): Promise<void> {
    const r = await app.run(() => api.restoreBackup(text));
    // Même après un échec en cours de route, la liste dit ce qui est vraiment là.
    app.profiles = await api.profiles();
    await app.syncSettings();
    if (!r) return;
    importing = false;
    const rules = r.rules ? `, ${count(r.rules, 'programme')} associé${r.rules > 1 ? 's' : ''}` : '';
    const said = [r.added || r.rules ? `Sauvegarde reprise : ${count(r.added, 'profil')} ajouté${r.added > 1 ? 's' : ''}${rules}.` : 'Tous les profils de cette sauvegarde sont déjà là.'];
    if (r.rules && !app.settings.autoProfiles) said.push('Activez « Suivre les programmes lancés » pour vous en servir.');
    if (r.skipped) said.push(`Programmes non repris : ${r.skipped}. Ils ont déjà un autre profil ici, ne sont pas valides, ou dépassent la limite de 50.`);
    app.toast(r.skipped ? 'warn' : 'ok', said.join(' '));
  }
  const saveAll = (): Promise<unknown> =>
    app.run(async () => {
      const [at, missing] = await api.backup();
      if (missing) app.toast('warn', `Sauvegarde incomplète : ${at}. Profils non chargés à ce lancement, donc absents : ${missing}. Relancez VECTOR ou mettez-le à jour, puis recommencez.`);
      else if (app.dirty) app.toast('warn', `Sauvegarde créée sans vos modifications en cours : ${at}. Enregistrez, puis recommencez pour les inclure.`);
      else app.toast('ok', `Tous vos profils sont dans ${at}. Copiez ce fichier ailleurs : une clé USB, un autre disque.`);
    });
  async function bringIn(text: () => Promise<string>): Promise<void> {
    const p = await app.run(async () => api.importProfile(await text()));
    if (p) {
      importing = false;
      pasted = '';
      app.profiles = await api.profiles();
      app.toast('ok', `Profil « ${p.name} » importé.`);
      if ([p.left, p.right].some((s) => s.center.x || s.center.y)) void open('center', p);
    }
  }
  /** L'export lit la version enregistrée : des réglages en cours n'y sont pas, et cela se dit. */
  const exportFile = (p: Profile): Promise<unknown> => {
    const partial = p.id === app.settings.activeProfile && app.dirty;
    return app.run(async () => {
      const at = await api.exportProfile(p.id);
      if (partial) app.toast('warn', `Exporté sans vos modifications en cours : ${at}. ${p.id === 'native' ? 'Enregistrez-les sous un nouveau nom, puis exportez ce nouveau profil.' : 'Enregistrez puis exportez de nouveau pour les inclure.'}`);
      shared = `Fichier créé : ${at}`;
    });
  };
  let removed = 0;
  /** La règle suivante remonte sous le curseur : un double clic ne doit pas la supprimer aussi. */
  const removeRule = (r: Rule): void => {
    if (performance.now() - removed < 600) return;
    removed = performance.now();
    void app.saveSettings((s) => ({ rules: s.rules.filter((x) => x.exe !== r.exe) }));
  };
  const relink = async (r: Rule, list: HTMLSelectElement): Promise<void> => {
    const id = list.value;
    const name = app.profiles.find((p) => p.id === id)?.name ?? id;
    if (await app.saveSettings((s) => ({ rules: s.rules.map((x) => (x.exe === r.exe ? { ...x, profile: id } : x)) }))) app.toast('ok', `${r.exe} activera « ${name} ».${app.settings.autoProfiles ? '' : ' Activez « Suivre les programmes lancés » pour vous en servir.'}`);
    else list.value = r.profile; // refusé : la liste montre la règle enregistrée
  };
  const LOCKED = 'Native est verrouillé pour rester une référence. Dupliquez-le pour obtenir un profil modifiable.';
</script>

<div class="page">
  <header><div class="grow"><h1 bind:this={title} tabindex="-1">Profils</h1><p>Enregistrés sur ce PC uniquement. Les profils fournis sont des points de départ expérimentaux, sans avantage mesuré.</p>
      <p class="small"><Ext to="exports">Ouvrir le dossier des exports</Ext></p></div>
    <button class="btn" onclick={() => void app.once(saveAll)}>Tout sauvegarder</button>
    <button class="btn" onclick={() => (importing = true)}>Importer un profil</button></header>
  <ul class="list">
    {#each app.profiles as p (p.id)}
      {@const on = p.id === app.settings.activeProfile}
      <li class:on>
        <button class="pick" aria-pressed={on} aria-label="Activer {p.name}" onclick={() => { if (!on) void app.choose(p.id); }}><span class="dot"></span></button>
        <div class="grow">
          <b>{p.name}</b>{#if on}<span class="tag act">Actif{app.dirty ? ', modifié' : ''}</span>{/if}{#if p.id === app.settings.compareProfile}<span class="tag">Profil B</span>{/if}{#if p.id === 'native'}<span class="tag">Verrouillé</span>{/if}
          <p class="dim small note-text">{p.description || `Modifié le ${date(p.updatedAt)}`}</p>
        </div>
        <div class="row acts">
          <button class="btn ghost" onclick={() => open('new', p)}>Dupliquer</button>
          <Act kind="ghost" why={on && 'C’est le profil actif : choisissez-en un autre à lui comparer.'} onclick={() => void open('compare', p)}>Comparer</Act>
          <Act kind="ghost" why={on && p.id !== app.settings.compareProfile && 'Ce profil est déjà actif. Après un réglage, le bouton « Après » du Stick Lab fait réécouter sa version enregistrée.'} hint="Pour passer du profil actif à celui-ci : bouton du Stick Lab, ou Ctrl+Alt+F11 même en jeu" pressed={p.id === app.settings.compareProfile} onclick={() => void app.saveSettings({ compareProfile: p.id === app.settings.compareProfile ? null : p.id })}>Essayer en B</Act>
          <Act kind="ghost" why={p.id === 'native' && LOCKED} onclick={() => { if (!on || guard()) void open('rename', p); }}>Nom et note</Act>
          <Act kind="ghost" why={p.id === 'native' && 'Native ne change jamais : il n’a pas d’historique.'} onclick={() => void open('history', p)}>Historique</Act>
          <button class="btn ghost" onclick={() => void open('share', p)}>Partager</button>
          <Act kind="ghost icon danger" label="Supprimer {p.name}" why={p.builtin && 'Profil fourni avec VECTOR : il ne peut pas être supprimé.'} onclick={() => { if (!on || guard()) void open('delete', p); }}><Icon name="trash" /></Act>
        </div>
      </li>
    {/each}
  </ul>
  {#if gone.length}<details class="gone" bind:this={bin}><summary>Profils supprimés ({gone.length})</summary>
    <ul class="revs">{#each gone as g (g.id)}<li class="row"><span class="grow"><b>{g.name}</b> <span class="dim small">version du {date(g.savedAt)}</span></span><button class="btn" aria-label="Restaurer {g.name}, version du {date(g.savedAt)}" onclick={() => void undelete(g)}>Restaurer</button></li>{/each}</ul></details>{/if}

  <section class="section">
    <h2>Activation automatique</h2>
    <p>Active un profil au lancement d’un programme. VECTOR lit seulement la liste des noms d’exécutables, toutes les deux secondes, sans ouvrir ces programmes. La sortie n’est jamais activée automatiquement.</p>
    <div style="max-width:560px">
      <Toggle label="Suivre les programmes lancés" checked={app.settings.autoProfiles} onchange={(v) => void app.saveSettings({ autoProfiles: v })} />
      {#each app.settings.rules as r}<div class="row rule"><span class="mono grow">{r.exe}</span><Icon name="right" size={14} /><select class="select grow" use:picker aria-label="Profil pour {r.exe}" value={r.profile} onchange={(e) => void relink(r, e.currentTarget)}>{#each app.profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select><button class="btn ghost icon" aria-label="Supprimer la règle {r.exe}" onclick={() => removeRule(r)}><Icon name="trash" size={16} /></button></div>{/each}
      <form class="row wrap" onsubmit={async (e) => { e.preventDefault(); const x = exe.trim(); if (app.settings.rules.some((r) => r.exe.toLowerCase() === x.toLowerCase())) return app.toast('warn', 'Une règle existe déjà pour ce programme.'); if (await app.saveSettings((s) => (s.rules.some((r) => r.exe.toLowerCase() === x.toLowerCase()) ? {} : { rules: [...s.rules, { exe: x, profile: target }] }))) exe = ''; }}>
        <input class="input grow" placeholder="RocketLeague.exe" aria-label="Nom de l’exécutable" list="programmes" autocomplete="off" onfocus={look} onpointerenter={look} bind:value={exe} required />
        <datalist id="programmes">{#each free as x (x)}<option value={x}></option>{/each}</datalist>
        <select class="select" aria-label="Profil associé" bind:value={target}>{#each app.profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}</select>
        <button class="btn"><Icon name="plus" />Ajouter</button></form>
      <p class="dim small">Ouvrez votre jeu, puis cliquez dans le champ : VECTOR propose les programmes ouverts.</p>
    </div>
  </section>
</div>

{#snippet table(a: Profile, b: Profile, title: string)}
  {@const rows = diff(a, b)}
  {#if rows.length}<Shapes {a} {b} {title} /><table><thead><tr><th>Réglage</th><th>Actuel</th><th>{title}</th></tr></thead><tbody>{#each rows as r (r.path)}<tr><td>{r.path}</td><td class="mono">{r.a}</td><td class="mono">{r.b}</td></tr>{/each}</tbody></table>
  {:else}<p class="dim">Les réglages sont identiques.</p>{/if}
{/snippet}

{#if dialog}
  {@const d = dialog}
  {#key d.kind}
  <Modal title={{ new: 'Dupliquer le profil', rename: 'Nom et note du profil', center: 'Ce profil contient un centre corrigé', delete: 'Supprimer le profil ?', history: `Historique de « ${d.p.name} »`, compare: `« ${app.draft.name} » et « ${d.p.name} »`, share: `Partager « ${d.p.name} »` }[d.kind]} onclose={d.kind === 'center' ? keepCenter : () => (dialog = null)}>
    {#if d.kind === 'history'}
      {#if revs.length}<ul class="revs">{#each revs as r (r.rev)}<li class="row"><span class="grow">{date(r.savedAt)}</span><button class="btn ghost" aria-expanded={seen?.rev === r.rev} aria-label="Voir les différences avec la version du {date(r.savedAt)}" onclick={() => see(d.p, r.rev)}>Différences</button><button class="btn" onclick={() => restore(d.p, r.rev)}>Restaurer</button></li>
        {#if seen?.rev === r.rev}<li>{#if seen.p.name !== d.p.name || seen.p.description !== d.p.description}<p>Restaurer ramène aussi son nom, « {seen.p.name} », et sa note{seen.p.description ? ` : ${seen.p.description}` : ', vide'}.</p>{/if}{@render table(now(d.p), seen.p, 'Cette version')}</li>{/if}{/each}</ul>
      {:else}<p class="dim">Aucune version antérieure. L’historique garde les 20 derniers enregistrements.</p>{/if}
      {#if d.p.builtin}<button class="btn" onclick={() => restore(d.p, null)}><Icon name="reset" />Revenir à la version fournie</button>{/if}
    {:else if d.kind === 'compare'}
      {@const parts = differing(app.draft, d.p)}
      {#if parts.length}<div class="stack grab"><p>Reprendre dans vos réglages en cours :</p><div class="row wrap">{#each PARTS.filter((x) => parts.includes(x.id)) as x (x.id)}<button class="btn" onclick={() => grab(d.p, x.id, x.label)}>{x.label}</button>{/each}</div>
        <p class="dim small">Le centre de vos sticks est gardé : il est propre à votre manette.</p></div>{/if}
      {@render table(app.draft, d.p, d.p.name)}
    {:else if d.kind === 'share'}
      <p>Envoyez ce code à un ami. Il le colle dans VECTOR, page Profils, <b>Importer un profil</b>.</p>
      {#if d.p.id === app.settings.activeProfile && app.dirty}<div class="note warn"><Icon name="warn" /><span>Vos réglages en cours n’y sont pas : enregistrez-les d’abord pour les partager.</span></div>{/if}
      <textarea class="input mono code" rows="6" readonly aria-label="Code du profil" value={code} onfocus={(e) => e.currentTarget.select()}></textarea>
      <p class="dim small">Il contient les réglages, le nom et la note du profil, rien d’autre.{code.length > MESSAGE ? ' Il est trop long pour un seul message Discord : envoyez plutôt le fichier.' : ''}</p>
      <div class="row wrap end"><span class="grow small" role="status">{shared}</span><button class="btn" onclick={() => exportFile(d.p)}>Créer un fichier</button><button class="btn primary" onclick={() => void copy()}>Copier le code</button></div>
    {:else if d.kind === 'center'}
      <div class="stack">
        <p>« {d.p.name} » décale le centre : {#each [['gauche', d.p.left.center], ['droit', d.p.right.center]] as const as [side, c] (side)}{#if c.x || c.y}<span class="mono"> {pct(Math.hypot(c.x, c.y))}</span> sur le stick {side}.{/if}{/each}</p>
        <p><b>Vient-il de votre propre manette ?</b> Cette correction ne vaut que pour la manette qui l’a mesurée. Sur une autre, elle fausse le repos du stick.</p>
        <p class="dim small">Les zones mortes peuvent aussi venir de l’autre manette. VECTOR les garde : vérifiez-les dans le Stick Lab.</p>
        <div class="row wrap"><button class="btn primary" onclick={() => void submit()}>Non, remettre à zéro</button><button class="btn" onclick={keepCenter}>Oui, garder ce centre</button></div>
      </div>
    {:else}
      <form class="stack" onsubmit={(e) => { e.preventDefault(); void submit(); }}>
        {#if d.kind === 'delete'}<p>« {d.p.name} » sera retiré de la liste. Vous pourrez le reprendre dans « Profils supprimés ».</p>
          {#if d.p.id === app.settings.activeProfile}<p>C’est votre profil actif : <b>Native</b>, sans aucun réglage, prendra sa place.</p>{/if}
          {#if linked(d.p).length}<p>Il ne s’activera plus avec {linked(d.p).join(', ')}, même si vous le reprenez ensuite.</p>{/if}
        {:else}<label class="stack" style="gap:6px">Nom<input class="input" maxlength="60" required bind:value={name} /></label>{/if}
        {#if d.kind === 'new' && pending(d.p)}<p class="dim small">Vos réglages en cours vont dans la copie, qui devient active. « {d.p.name} » garde sa version enregistrée.</p>{/if}
        {#if d.kind === 'rename'}<label class="stack" style="gap:6px">Note, facultative<textarea class="input" rows="3" maxlength="500" style="height:auto;padding-block:8px;resize:vertical" bind:value={note}></textarea></label><p class="dim small">Elle s’affiche dans la liste et part avec le profil partagé.</p>{/if}
        <div class="row" style="justify-content:flex-end"><button class="btn" type="button" onclick={() => (dialog = null)}>Annuler</button><button class="btn" class:primary={d.kind !== 'delete'} class:danger={d.kind === 'delete'}>{d.kind === 'delete' ? 'Supprimer' : d.kind === 'new' ? 'Créer' : 'Enregistrer'}</button></div>
      </form>
    {/if}
  </Modal>
  {/key}
{/if}

{#if importing}<Modal title="Importer un profil" onclose={() => (importing = false)}>
  <form class="stack" onsubmit={(e) => { e.preventDefault(); void app.once(() => bringIn(() => decode(pasted))); }}>
    <label class="stack" style="gap:6px">Collez le code reçu, ou tout le message<textarea class="input mono code" rows="6" required spellcheck="false" bind:value={pasted}></textarea></label>
    <p class="dim small">Le profil s’ajoute à votre liste sans rien remplacer, et ne devient pas actif. Une sauvegarde complète se reprend avec <b>Choisir un fichier…</b>.</p>
    <div class="row wrap end"><button class="btn" type="button" onclick={() => file?.click()}>Choisir un fichier…</button><button class="btn primary">Importer</button></div>
  </form>
  <input type="file" accept=".json,application/json" bind:this={file} onchange={importFile} hidden />
</Modal>{/if}

<style>
  .code { width: 100%; height: auto; padding-block: 8px; resize: vertical; font-size: 12px; overflow-wrap: anywhere; -webkit-user-select: text; user-select: text; }
  .grab { gap: 8px; margin-bottom: 14px; }
  .end { justify-content: flex-end; }
  .list li { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 10px 6px; border-bottom: 1px solid var(--line); transition: background var(--t1); }
  .list li:hover { background: var(--bg2); }
  .list .grow { min-width: 240px; }
  .pick { width: 28px; height: 28px; display: grid; place-items: center; padding: 0; border: 0; background: none; cursor: pointer; }
  .dot { width: 16px; height: 16px; border-radius: 50%; border: 2px solid var(--ctl); transition: border var(--t2) var(--ease); }
  .pick:hover .dot { border-color: var(--text2); }
  .on .dot { border: 5px solid var(--accent); }
  .note-text { white-space: pre-line; overflow-wrap: anywhere; }
  .tag { margin-left: 9px; font-size: 12px; color: var(--text2); }
  .tag.act { color: var(--accent); }
  .acts { gap: 0; flex-wrap: wrap; }
  .acts :global(.btn) { padding: 0 9px; font-size: 13px; }
  .acts :global(.btn.icon) { width: 32px; padding: 0; }
  .rule { padding: 6px 0; border-bottom: 1px solid var(--line); }
  form.row { padding-top: 10px; }
  .gone { margin-top: 12px; max-width: 560px; }
  .gone summary { cursor: pointer; padding: 6px; }
  .revs li { padding: 6px 0; border-bottom: 1px solid var(--line); }
</style>
