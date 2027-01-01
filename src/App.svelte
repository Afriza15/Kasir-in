<script lang="ts">
  import { onMount } from 'svelte';
  import { onBackButtonPress, exit } from '@tauri-apps/api/app';
  import { api } from './lib/api';
  import { app, t, toast, errText, refreshCart, store, addToCart, type Page } from './lib/state.svelte';
  import { go, back, scanBlocked } from './lib/nav';
  import { listenScanner } from './lib/scanner';
  import Icon from './lib/Icon.svelte';
  import Modal from './lib/Modal.svelte';
  import Auth from './pages/Auth.svelte';
  import Cashier from './pages/Cashier.svelte';
  import History from './pages/History.svelte';
  import Products from './pages/Products.svelte';
  import Settings from './pages/Settings.svelte';

  let unknown = $state<string | null>(null);
  const pages: Page[] = ['cashier', 'history', 'products', 'settings'];

  $effect(() => {
    document.documentElement.dataset.theme = app.theme;
    document.documentElement.lang = app.lang;
    store('theme', app.theme);
    store('lang', app.lang);
  });

  async function boot() {
    try {
      const b = await api.boot();
      app.needsSetup = b.needs_setup;
      app.storeName = b.store_name;
      app.user = b.user;
    } catch (e) {
      toast(errText(e));
    }
    app.ready = true;
  }

  async function onScan(code: string) {
    if (!app.user) return;
    // Formulir barang terbuka: isi kolom barcode walau kursor ada di tempat lain.
    const field = document.querySelector<HTMLInputElement>('input[data-barcode]');
    if (field) {
      field.value = code;
      field.dispatchEvent(new Event('input', { bubbles: true }));
      return;
    }
    // Dialog lain terbuka: abaikan agar pembayaran tidak terganggu.
    if (scanBlocked()) return;
    try {
      const p = await api.byBarcode(code);
      if (p) {
        go('cashier');
        await refreshCart();
        addToCart(p);
        toast(t('added', { name: p.name }));
      } else unknown = code;
    } catch (e) {
      toast(errText(e));
    }
  }

  onMount(() => {
    boot();
    const stopScanner = listenScanner(onScan);
    const onEsc = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        back();
      }
    };
    window.addEventListener('keydown', onEsc);
    const android = /Android/i.test(navigator.userAgent)
      ? onBackButtonPress(() => back(() => void exit(0)))
      : null;
    return () => {
      stopScanner();
      window.removeEventListener('keydown', onEsc);
      android?.then((l) => l.unregister());
    };
  });
</script>

{#if !app.ready}
  <div class="center">Kasir in…</div>
{:else if !app.user}
  <Auth onrestored={boot} />
{:else}
  <div class="shell">
    <nav aria-label="menu">
      <div class="brand"><span class="logo"></span><b>{app.storeName || 'Kasir in'}</b></div>
      {#each pages as p}
        <button class={{ active: app.page === p }} onclick={() => go(p)}><Icon name={p} /><span>{t(p)}</span></button>
      {/each}
      <button class="lang" onclick={() => (app.lang = app.lang === 'id' ? 'en' : 'id')} aria-label={t('language')}>
        {app.lang.toUpperCase()}
      </button>
    </nav>
    <main>
      {#if app.page === 'cashier'}<Cashier />
      {:else if app.page === 'history'}<History />
      {:else if app.page === 'products'}<Products />
      {:else}<Settings onrestored={boot} />{/if}
    </main>
  </div>
{/if}

{#if unknown}
  <Modal title={t('unknownTitle')} onclose={() => (unknown = null)}>
    <p>{t('unknownBody', { code: unknown })}</p>
    <div class="actions">
      <button class="ghost" onclick={() => (unknown = null)}>{t('cancel')}</button>
      <button class="primary" onclick={() => { app.newBarcode = unknown; unknown = null; go('products'); }}>
        {t('addProduct')}
      </button>
    </div>
  </Modal>
{/if}

{#if app.toast}<div class="toast" role="status">{app.toast}</div>{/if}
