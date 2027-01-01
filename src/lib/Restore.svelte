<script lang="ts">
  import { api } from './api';
  import { app, t, toast, errText, clearCart, store } from './state.svelte';

  let { ondone }: { ondone: () => void } = $props();
  let path = $state<string | null>(null);
  let password = $state('');
  let confirming = $state(false);
  let busy = $state(false);
  let error = $state('');

  async function restore() {
    busy = true;
    error = '';
    try {
      await api.importBackup(path!, password);
      clearCart();
      app.saved = [];
      store('saved', []);
      app.user = null;
      app.page = 'cashier';
      toast(t('restoreDone'));
      ondone();
    } catch (e) {
      error = errText(e);
      confirming = false;
    }
    busy = false;
  }
</script>

<button class="ghost" onclick={async () => (path = (await api.pickBackup()) ?? path)}>
  {path ? t('fileChosen') + ' ✓' : t('chooseFile')}
</button>
<label>{t('backupPassword')}<input type="password" bind:value={password} /></label>
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if confirming}
  <p class="warn">{t('restoreAsk')}</p>
  <div class="actions">
    <button class="ghost" onclick={() => (confirming = false)}>{t('cancel')}</button>
    <button class="danger" disabled={busy} onclick={restore}>{t('yes')}</button>
  </div>
{:else}
  <button class="primary" disabled={!path || password.length < 6} onclick={() => (confirming = true)}>{t('restore')}</button>
{/if}
