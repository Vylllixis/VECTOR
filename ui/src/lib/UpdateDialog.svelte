<script lang="ts">
  import { app } from './app.svelte';
  import { num } from './format';
  import Ext from './Ext.svelte';
  import Icon from './Icon.svelte';
  import Modal from './Modal.svelte';
  let { onclose }: { onclose: () => void } = $props();
  let u = $derived(app.update);
  /** La mise à jour ferme VECTOR : rien ne doit se perdre, et aucune partie ne doit être coupée. */
  let why = $derived(
    app.mode === 'output' ? 'Arrêtez d’abord la sortie vers les jeux.' : app.dirty ? 'Enregistrez ou annulez d’abord vos réglages en cours.' : '',
  );
  let busy = $derived(app.updateProgress !== null);
  function shut(): void {
    if (busy) void app.cancelUpdate();
    onclose();
  }
</script>

<Modal title={u ? `VECTOR ${u.version} est disponible` : 'Mise à jour'} onclose={shut}>
  {#if u}
    <p>Vous utilisez la version {app.version}. Le téléchargement fait {num(u.size / 1048576, 1)} Mo et vient de la page officielle. VECTOR vérifie le fichier, se ferme, s’installe, puis se relance. Vos profils et vos réglages sont conservés.</p>
    <p><Ext to="releases">Voir les nouveautés</Ext></p>
    {#if why}<div class="note warn"><Icon name="warn" /><span>{why}</span></div>{/if}
    {#if busy}
      <label class="bar"><span>{app.updateProgress === 100 ? 'Vérification et installation…' : `Téléchargement : ${app.updateProgress} %`}</span><progress max="100" value={app.updateProgress}></progress></label>
    {/if}
    <div class="row end"><button class="btn" onclick={shut}>{busy ? 'Annuler' : 'Plus tard'}</button><button class="btn primary" disabled={busy || !!why} onclick={() => void app.installUpdate()}>Mettre à jour</button></div>
  {/if}
</Modal>

<style>
  .bar { display: grid; gap: 6px; }
  progress { width: 100%; height: 8px; accent-color: var(--accent); }
</style>
