<script lang="ts">
  import { app } from './app.svelte';
  import Act from './Act.svelte';
  import { num } from './format';
  import Ext from './Ext.svelte';
  import Icon from './Icon.svelte';
  import Modal from './Modal.svelte';
  import { blocks } from './notes';
  import Notes from './Notes.svelte';
  let { onclose }: { onclose: () => void } = $props();
  let u = $derived(app.update);
  let news = $derived(blocks(u?.notes ?? ''));
  /** La mise à jour ferme VECTOR : rien ne doit se perdre, et aucune partie ne doit être coupée. */
  let why = $derived(
    app.mode === 'output' ? 'Arrêtez d’abord la sortie vers les jeux.' : app.dirty ? 'Enregistrez ou annulez d’abord vos réglages en cours.' : '',
  );
  let busy = $derived(app.updateProgress !== null);
  let cancelling = $state(false);
  function shut(): void {
    if (busy) void app.cancelUpdate();
    onclose();
  }
  async function go(): Promise<void> {
    cancelling = false;
    await app.installUpdate();
    if (cancelling || !app.update) onclose();
  }
  function cancel(): void {
    if (!busy) return onclose();
    cancelling = true;
    void app.cancelUpdate();
  }
  let phase = $derived(cancelling ? 'Annulation…' : app.updateProgress === 100 ? 'Vérification et installation…' : 'Téléchargement en cours');
</script>

<Modal title={u ? `VECTOR ${u.version} est disponible` : 'Mise à jour'} onclose={shut}>
  {#if u}
    <p>Vous utilisez la version {app.version}. Le téléchargement fait {num(u.size / 1048576, 1)} Mo et vient de la page officielle. VECTOR vérifie le fichier, se ferme, s’installe, puis se relance. Vos profils et vos réglages sont conservés.</p>
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    {#if news.length}<section aria-label="Nouveautés" tabindex="0"><h3>Nouveautés</h3><Notes blocks={news} /></section>{/if}
    <p><Ext to="releases">Toutes les versions sur GitHub</Ext></p>
    {#if why}<div class="note warn"><Icon name="warn" /><span>{why}</span></div>{/if}
    {#if busy}
      <div class="bar"><span><span role="status">{phase}</span>{#if phase.startsWith('T')}<span aria-hidden="true">{` : ${app.updateProgress} %`}</span>{/if}</span><progress aria-label="Avancement" max="100" value={app.updateProgress}></progress></div>
    {/if}
    <div class="row end"><button class="btn" aria-disabled={cancelling || app.updateProgress === 100 || undefined} onclick={() => !cancelling && app.updateProgress !== 100 && cancel()}>{busy ? 'Annuler' : 'Plus tard'}</button><Act kind="primary" why={why || (busy && 'La mise à jour est en cours.')} onclick={() => void go()}>Mettre à jour</Act></div>
  {/if}
</Modal>

<style>
  section { display: grid; gap: 8px; max-height: 38vh; overflow: auto; padding: 12px 14px; background: var(--bg); border: 1px solid var(--line); border-radius: var(--r); }
  .end { justify-content: flex-end; }
  .bar { display: grid; gap: 6px; }
  progress { width: 100%; height: 8px; accent-color: var(--accent); }
</style>
