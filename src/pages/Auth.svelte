<script lang="ts">
  import { api, type User } from '../lib/api';
  import { app, t, errText, rememberAccount, forgetAccount, type Saved } from '../lib/state.svelte';
  import Modal from '../lib/Modal.svelte';
  import Icon from '../lib/Icon.svelte';
  import Restore from '../lib/Restore.svelte';

  let { onrestored }: { onrestored: () => void } = $props();
  let username = $state('');
  let password = $state('');
  let pin = $state('');
  let save = $state(false);
  let error = $state('');
  let busy = $state(false);
  let asking = $state<Saved | null>(null);
  let restoring = $state(false);

  const enter = (user: User) => {
    app.needsSetup = false;
    app.user = user;
  };

  async function run(fn: () => Promise<void>) {
    busy = true;
    error = '';
    try {
      await fn();
    } catch (e) {
      error = errText(e);
      if (String(e) === 'session_expired' && asking) {
        await forgetAccount(asking.token);
        asking = null;
      }
    }
    busy = false;
  }

  function submit(e: SubmitEvent) {
    e.preventDefault();
    run(async () => {
      if (app.needsSetup) return enter(await api.createAdmin(username, password));
      const r = await api.login(username, password, save, save && pin ? pin : null);
      if (r.token) rememberAccount({ token: r.token, username: r.user.username, role: r.user.role });
      enter(r.user);
    });
  }

  function pick(s: Saved) {
    error = '';
    pin = '';
    asking = s;
    if (s.role === 'seller') run(async () => enter(await api.loginSaved(s.token, null)));
  }
</script>

<div class="auth">
  <div class="card">
    <div class="row between">
      <div class="brand"><span class="logo"></span><b>Kasir in</b></div>
      <div class="segment" aria-label={t('language')}>
        <button class={{ active: app.lang === 'id' }} onclick={() => (app.lang = 'id')}>ID</button>
        <button class={{ active: app.lang === 'en' }} onclick={() => (app.lang = 'en')}>EN</button>
      </div>
    </div>
    <h1>{app.needsSetup ? t('setupTitle') : t('loginTitle')}</h1>

    {#if !app.needsSetup && app.saved.length}
      <p class="muted">{t('savedAccounts')}</p>
      {#each app.saved as s}
        <div class="row">
          <button class="ghost grow" disabled={busy} onclick={() => pick(s)}>{s.username} · {t(s.role)}</button>
          <button class="icon" aria-label={t('removeSaved')} title={t('removeSaved')} onclick={() => forgetAccount(s.token)}>
            <Icon name="trash" />
          </button>
        </div>
      {/each}
      <hr />
    {/if}

    <form onsubmit={submit}>
      <label>{t('username')}<input bind:value={username} autocomplete="off" required /></label>
      <label>{t('password')}<input type="password" bind:value={password} required /></label>
      {#if !app.needsSetup}
        <label class="check"><input type="checkbox" bind:checked={save} />{t('saveAccount')}</label>
        {#if save}
          <label>{t('pin')} · {t('admin')}<input type="password" inputmode="numeric" bind:value={pin} maxlength="8" /></label>
        {/if}
      {/if}
      {#if error && !asking}<p class="error" role="alert">{error}</p>{/if}
      <button class="primary wide" disabled={busy}>{app.needsSetup ? t('create') : t('login')}</button>
    </form>

    {#if app.needsSetup}
      <button class="ghost wide" onclick={() => (restoring = true)}>{t('restore')}</button>
    {/if}
  </div>
</div>

{#if asking?.role === 'admin'}
  <Modal title={t('enterPin')} onclose={() => (asking = null)}>
    <form onsubmit={(e) => { e.preventDefault(); run(async () => enter(await api.loginSaved(asking!.token, pin))); }}>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="password" inputmode="numeric" bind:value={pin} maxlength="8" autofocus aria-label={t('pin')} />
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <button class="primary wide" disabled={busy}>{t('login')}</button>
    </form>
  </Modal>
{/if}

{#if restoring}
  <Modal title={t('restore')} onclose={() => (restoring = false)}>
    <Restore ondone={() => { restoring = false; onrestored(); }} />
  </Modal>
{/if}
