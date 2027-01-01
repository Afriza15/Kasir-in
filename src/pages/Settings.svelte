<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type User } from '../lib/api';
  import { app, t, toast, errText, signOut } from '../lib/state.svelte';
  import Modal from '../lib/Modal.svelte';
  import Restore from '../lib/Restore.svelte';

  let { onrestored }: { onrestored: () => void } = $props();
  const admin = $derived(app.user?.role === 'admin');
  let storeName = $state(app.storeName);
  let qris = $state<string | null>(null);
  let sellers = $state<User[]>([]);
  let username = $state('');
  let password = $state('');
  let target = $state<User | null>(null);
  let removing = $state<User | null>(null);
  let newPassword = $state('');
  let backupPassword = $state('');
  let restoring = $state(false);
  let busy = $state(false);

  async function run(fn: () => Promise<unknown>, ok: string | null = t('saved')) {
    busy = true;
    try {
      await fn();
      if (ok) toast(ok);
    } catch (e) {
      toast(errText(e));
    }
    busy = false;
  }

  onMount(async () => {
    if (app.user?.role !== 'admin') return;
    [qris, sellers] = await Promise.all([api.qris(), api.sellers()]);
  });

  // Gambar diperkecil di perangkat agar database tetap ringan.
  async function upload(file: File) {
    const bitmap = await createImageBitmap(file).catch(() => null);
    if (!bitmap) throw 'image_invalid';
    const scale = Math.min(1, 1000 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    const ctx = canvas.getContext('2d')!;
    ctx.fillStyle = '#fff';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    const data = canvas.toDataURL('image/png');
    await api.setQris(data);
    qris = data;
  }
</script>

<section class="panel settings">
  <h2>{t('settings')}</h2>

  <div class="block">
    <h3>{t('language')} / {app.lang === 'id' ? 'Language' : 'Bahasa'}</h3>
    <div class="segment">
      <button class={{ active: app.lang === 'id' }} onclick={() => (app.lang = 'id')}>Indonesia</button>
      <button class={{ active: app.lang === 'en' }} onclick={() => (app.lang = 'en')}>English</button>
    </div>
    <h3>{t('theme')}</h3>
    <div class="segment">
      <button class={{ active: app.theme === 'light' }} onclick={() => (app.theme = 'light')}>{t('light')}</button>
      <button class={{ active: app.theme === 'dark' }} onclick={() => (app.theme = 'dark')}>{t('dark')}</button>
    </div>
  </div>

  {#if admin}
    <form class="block" onsubmit={(e) => { e.preventDefault(); run(async () => { await api.setStoreName(storeName); app.storeName = storeName.trim(); }); }}>
      <h3>{t('storeName')}</h3>
      <div class="row"><input class="grow" bind:value={storeName} maxlength="60" aria-label={t('storeName')} /><button class="primary">{t('save')}</button></div>
    </form>

    <div class="block">
      <h3>{t('qrisImage')}</h3>
      {#if qris}<img class="qr-image small" src={qris} alt={t('qrisImage')} />{/if}
      <label class="file">{t('upload')}
        <input type="file" accept="image/png,image/jpeg,image/webp"
          onchange={(e) => { const f = e.currentTarget.files?.[0]; if (f) run(() => upload(f)); e.currentTarget.value = ''; }} />
      </label>
    </div>

    <div class="block">
      <h3>{t('sellers')}</h3>
      {#if !sellers.length}<p class="muted">{t('noSellers')}</p>{/if}
      {#each sellers as s (s.id)}
        <div class="row between wrap">
          <span>{s.username}</span>
          <div class="row">
            <button class="ghost" onclick={() => { target = s; newPassword = ''; }}>{t('resetPassword')}</button>
            <button class="ghost" onclick={() => (removing = s)}>{t('remove')}</button>
          </div>
        </div>
      {/each}
      <form onsubmit={(e) => { e.preventDefault(); run(async () => { await api.createSeller(username, password); username = password = ''; sellers = await api.sellers(); }); }}>
        <div class="row wrap">
          <input class="grow" bind:value={username} placeholder={t('username')} aria-label={t('username')} autocomplete="off" required />
          <input class="grow" type="password" bind:value={password} placeholder={t('password')} aria-label={t('password')} required />
          <button class="primary" disabled={busy}>{t('add')}</button>
        </div>
      </form>
    </div>

    <div class="block">
      <h3>{t('backup')}</h3>
      <p class="muted">{t('backupHint')}</p>
      <div class="row wrap">
        <input class="grow" type="password" bind:value={backupPassword} placeholder={t('backupPassword')} aria-label={t('backupPassword')} />
        <button class="primary" disabled={busy || backupPassword.length < 6}
          onclick={() => run(async () => { if (await api.exportBackup(backupPassword)) { backupPassword = ''; toast(t('backupDone')); } }, null)}>
          {t('makeBackup')}
        </button>
      </div>
      <button class="ghost" onclick={() => (restoring = true)}>{t('restore')}</button>
    </div>
  {/if}

  <div class="block row between">
    <span>{t('signedAs')} <b>{app.user?.username}</b> ({app.user ? t(app.user.role) : ''})</span>
    <button class="danger" onclick={signOut}>{t('logout')}</button>
  </div>
</section>

{#if target}
  <Modal title={`${t('resetPassword')} · ${target.username}`} onclose={() => (target = null)}>
    <form onsubmit={(e) => { e.preventDefault(); run(async () => { await api.resetSellerPassword(target!.id, newPassword); target = null; }); }}>
      <label>{t('newPassword')}<input type="password" bind:value={newPassword} required /></label>
      <button class="primary wide" disabled={busy}>{t('save')}</button>
    </form>
  </Modal>
{/if}
{#if removing}
  <Modal title={t('remove')} onclose={() => (removing = null)}>
    <p>{t('deleteSellerAsk', { name: removing.username })}</p>
    <div class="actions">
      <button class="ghost" onclick={() => (removing = null)}>{t('cancel')}</button>
      <button class="danger" onclick={() => run(async () => { await api.deleteSeller(removing!.id); removing = null; sellers = await api.sellers(); })}>{t('yes')}</button>
    </div>
  </Modal>
{/if}
{#if restoring}
  <Modal title={t('restore')} onclose={() => (restoring = false)}>
    <Restore ondone={() => { restoring = false; onrestored(); }} />
  </Modal>
{/if}
