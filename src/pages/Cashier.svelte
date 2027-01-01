<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type Named, type Product } from '../lib/api';
  import {
    app, t, toast, errText, rupiah, addToCart, changeQty, clearCart, refreshCart,
    cartTotal, cartCount, store,
  } from '../lib/state.svelte';
  import { go, pushDialog } from '../lib/nav';
  import Icon from '../lib/Icon.svelte';
  import Thumb from '../lib/Thumb.svelte';
  import Modal from '../lib/Modal.svelte';
  import CategoryTabs from '../lib/CategoryTabs.svelte';
  import SearchBox from '../lib/SearchBox.svelte';
  import Pay from '../lib/Pay.svelte';

  let query = $state('');
  let category = $state<number | null>(null);
  let categories = $state<Named[]>([]);
  let items = $state<Product[]>([]);
  let total = $state(0);
  let limit = $state(60);
  let listView = $state(localStorage.getItem('view') === '"list"');
  let sheet = $state(false);
  let paying = $state(false);
  let clearing = $state(false);
  let ticket = 0;

  async function load(q: string, c: number | null, n: number) {
    const mine = ++ticket;
    try {
      const page = await api.search(q, c, n);
      if (mine !== ticket) return; // hasil lama diabaikan
      items = page.items;
      total = page.total;
    } catch (e) {
      toast(errText(e));
    }
  }
  $effect(() => { load(query, category, limit); });

  onMount(() => {
    api.list('category').then((c) => (categories = c));
    refreshCart();
  });

  // Di HP, keranjang adalah lembar penuh yang ditutup oleh tombol Back.
  $effect(() => {
    if (sheet) return pushDialog(() => (sheet = false), false);
  });

  async function enter() {
    const found = await api.byBarcode(query);
    const p = found ?? (items.length === 1 ? items[0] : null);
    if (p) {
      addToCart(p);
      toast(t('added', { name: p.name }));
      query = '';
    }
  }
  const inCart = (id: number) => app.cart.find((l) => l.product_id === id)?.qty;
  function setView(list: boolean) {
    listView = list;
    store('view', list ? 'list' : 'grid');
  }
</script>

<div class="cashier">
  <section class="catalog">
    <SearchBox bind:value={query} placeholder={t('search')} onenter={enter} />
    <CategoryTabs {categories} bind:value={category} />
    <div class="row between">
      <h2>{t('menuTitle')} <small class="muted">{t('nItems', { n: total })}</small></h2>
      <div class="segment">
        <button class={{ active: !listView }} aria-label={t('gridView')} onclick={() => setView(false)}><Icon name="cashier" /></button>
        <button class={{ active: listView }} aria-label={t('listView')} onclick={() => setView(true)}><Icon name="list" /></button>
      </div>
    </div>

    {#if !items.length}
      <div class="empty">
        <p>{query || category ? t('noMatch') : t('noProducts')}</p>
        {#if !query && !category}<button class="primary" onclick={() => go('products')}>{t('addProduct')}</button>{/if}
      </div>
    {/if}
    <div class={[`grid`, { list: listView }]}>
      {#each items as p (p.id)}
        <button class={[`product`, { picked: inCart(p.id) }]} onclick={() => addToCart(p)}>
          <Thumb name={p.name} category={p.category_ids[0] ?? 0} />
          <span class="info"><b>{p.name}</b><small class="muted">{p.unit}{inCart(p.id) ? ` · x${inCart(p.id)}` : ''}</small></span>
          <span class="price">{rupiah(p.price)}</span>
        </button>
      {/each}
    </div>
    {#if items.length < total && limit < 200}
      <button class="ghost" onclick={() => (limit += 60)}>{t('loadMore')}</button>
    {/if}
  </section>

  <aside class={[`cart`, { open: sheet }]}>
    <div class="row between">
      <div><h2>{t('myOrder')}</h2><small class="muted">{t('nPcs', { n: cartCount() })}</small></div>
      <div class="row">
        {#if app.cart.length}
          <button class="clear" aria-label={t('clearCart')} title={t('clearCart')} onclick={() => (clearing = true)}>
            <Icon name="trash" />
          </button>
        {/if}
        <button class="clear sheet-only" aria-label={t('close')} onclick={() => (sheet = false)}><Icon name="x" /></button>
      </div>
    </div>

    <div class="lines">
      {#if !app.cart.length}<p class="muted empty">{t('cartEmpty')}</p>{/if}
      {#each app.cart as l (l.product_id)}
        <div class="line">
          <Thumb name={l.name} category={l.category} small />
          <div class="grow">
            <div class="row between">
              <b>{l.name}</b>
              <button class="icon muted" aria-label={`${t('remove')} ${l.name}`} onclick={() => changeQty(l.product_id, 0)}>
                <Icon name="x" />
              </button>
            </div>
            <div class="row between">
              <div class="qty tone{l.category % 3}">
                <button aria-label={t('decrease')} disabled={l.qty <= 1} onclick={() => changeQty(l.product_id, l.qty - 1)}><Icon name="minus" /></button>
                <input type="number" min="1" value={l.qty} aria-label={l.name}
                  onchange={(e) => { changeQty(l.product_id, Math.max(1, Number(e.currentTarget.value) || 1)); e.currentTarget.value = String(l.qty); }} />
                <button aria-label={t('increase')} onclick={() => changeQty(l.product_id, l.qty + 1)}><Icon name="plus" /></button>
              </div>
              <span class="amount">{rupiah(l.price * l.qty)}</span>
            </div>
          </div>
        </div>
      {/each}
    </div>

    <div class="summary">
      <div class="row between muted"><span>{t('subtotal')}</span><span>{rupiah(cartTotal())}</span></div>
      <div class="row between total"><span>{t('total')}</span><b>{rupiah(cartTotal())}</b></div>
      <button class="primary wide big" disabled={!app.cart.length} onclick={() => (paying = true)}>{t('pay')}</button>
    </div>
  </aside>

  {#if app.cart.length && !sheet}
    <button class="cartbar primary" onclick={() => (sheet = true)}>
      <span>{t('viewOrder')} · {t('nPcs', { n: cartCount() })}</span><b>{rupiah(cartTotal())}</b>
    </button>
  {/if}
</div>

{#if paying}<Pay onclose={() => { paying = false; if (!app.cart.length) sheet = false; }} />{/if}
{#if clearing}
  <Modal title={t('clearCart')} onclose={() => (clearing = false)}>
    <p>{t('clearCartAsk')}</p>
    <div class="actions">
      <button class="ghost" onclick={() => (clearing = false)}>{t('cancel')}</button>
      <button class="danger" onclick={() => { clearCart(); clearing = false; sheet = false; }}>{t('yes')}</button>
    </div>
  </Modal>
{/if}
