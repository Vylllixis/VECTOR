<script lang="ts">
  import { untrack } from 'svelte';
  import { api } from './api';
  import { app, errorText } from './app.svelte';
  import { signed } from './format';
  import { SIDE_LABEL } from './labels';
  import Modal from './Modal.svelte';
  import { centered, uncentered } from './parts';
  import type { Side, Vec2 } from './types';

  let { side, center, onclose }: { side: Side; center: Vec2; onclose: () => void } = $props();
  let list = $derived(uncentered(app.profiles, app.settings.activeProfile, side, center));
  let picked = $state<string[]>(untrack(() => list.filter((p) => p.id === app.settings.compareProfile).map((p) => p.id)));
  let chosen = $derived(list.filter((p) => picked.includes(p.id)));
  let stick = $derived(SIDE_LABEL[side].toLowerCase());
  const names = (l: string[]): string => l.map((n) => `« ${n} »`).join(', ');

  async function fix(): Promise<void> {
    const ids = chosen.map((p) => p.id);
    const done: string[] = [];
    const failed: string[] = [];
    let why = '';
    for (const id of ids) {
      // Relu à chaque fois : un jeu lancé entre-temps a pu rendre ce profil actif, avec des réglages en cours.
      const p = app.profiles.find((q) => q.id === id);
      if (!p) continue;
      if (id === app.settings.activeProfile) {
        failed.push(p.name);
        why = 'Il vient de devenir le profil actif.';
        continue;
      }
      try {
        await api.saveProfile(centered(p, side, center));
        done.push(p.name);
      } catch (e) {
        failed.push(p.name);
        why = errorText(e);
      }
    }
    const fresh = await app.run(api.profiles);
    if (fresh) app.profiles = fresh;
    await app.refreshCompare();
    if (done.length) app.toast('ok', `Centre du ${stick} enregistré dans ${names(done)}. L’état précédent est dans l’historique de chaque profil.`);
    if (failed.length) app.toast('error', `Centre non enregistré dans ${names(failed)}. ${why}`);
    else onclose();
  }
</script>

<Modal title="Corriger aussi d’autres profils" {onclose}>
  <p>Le point de repos de votre {stick} est le même quel que soit le profil. Choisissez ceux qui servent avec cette manette : leur centre deviendra <span class="mono">{signed(center.x)} ; {signed(center.y)}</span>. Leurs zones mortes et leurs autres réglages ne changent pas.</p>
  <div class="stack list" role="group" aria-label="Profils à corriger">
    {#each list as p (p.id)}<label class="row"><input type="checkbox" value={p.id} bind:group={picked} />{p.name}{#if p.id === app.settings.compareProfile}<span class="tag">Profil B</span>{/if}</label>{/each}
  </div>
  <div class="row wrap" style="justify-content:flex-end"><button class="btn" onclick={onclose}>Annuler</button><button class="btn primary" disabled={!chosen.length} onclick={() => void app.once(fix)}>{chosen.length > 1 ? `Corriger ${chosen.length} profils` : 'Corriger ce profil'}</button></div>
</Modal>

<style>
  .list { gap: 8px; max-height: 40vh; overflow-y: auto; }
  .mono { white-space: nowrap; }
  label { overflow-wrap: anywhere; }
</style>
