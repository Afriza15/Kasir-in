<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type Kind, type Named, type Product } from '../lib/api';
  import { app, t, rupiah, toast, errText } from '../lib/state.svelte';
  import Icon from '../lib/Icon.svelte';
  import Thumb from '../lib/Thumb.svelte';
  import Modal from '../lib/Modal.svelte';
  import CategoryTabs from '../lib/CategoryTabs.svelte';
  import SearchBox from '../lib/SearchBox.svelte';

  let query = $state('');
  let category = $state<number | null>(null);
  let categories = $state<Named[]>([]);
  let units = $state<Named[]>([]);
  let items = $state<Product[]>([]);
  let total = $state(0);
  let limit = $state(60);
  let version = $state(0);
  let ticket = 0;

  type Form = { id: number | null; name: string; barcode: string; price: string; unit_id: number; category_ids: number[] };
  let form = $state<Form | null>(null);
  let formError = $state('');
  let removing = $state<Product | null>(null);
  let managing = $state(false);
  let names = $state({ category: '', unit: '' });
  let nameInput = $state<HTMLInputElement>();
  const groups = $derived<{ kind: Kind; list: Named[] }[]>([
    { kind: 'category', list: categories },
    { kind: 'unit', list: units },
  ]);

  async function load(q: string, c: number | null, n: number, _v: number) {
    const mine = ++ticket;
    const page = await api.search(q, c, n);
    if (mine !== ticket) return;
    items = page.items;
    total = page.total;
  }
  $effect(() => { load(query, category, limit, version).catch((e) => toast(errText(e))); });

  async function loadLists() {
    [categories, units] = await Promise.all([api.list('category'), api.list('unit')]);
  }

  const blank = (barcode = ''): Form => ({
    id: null, name: '', barcode, price: '', unit_id: units[0]?.id ?? 0, category_ids: [],
  });

  onMount(async () => {
    await loadLists();
    if (app.newBarcode) {
      form = blank(app.newBarcode);
      app.newBarcode = null;
    }
  });
  // Barcode tidak dikenal yang di-scan saat halaman ini sudah terbuka.
  $effect(() => {
    if (app.newBarcode && units.length) {
      form = blank(app.newBarcode);
      app.newBarcode = null;
    }
  });

  function edit(p: Product) {
    formError = '';
    form = { id: p.id, name: p.name, barcode: p.barcode ?? '', price: String(p.price), unit_id: p.unit_id, category_ids: [...p.category_ids] };
  }

  async function save(again: boolean) {
    if (!form) return;
    formError = '';
    if (form.price === '') return void (formError = t('err_price_invalid'));
    try {
      await api.saveProduct({ ...$state.snapshot(form), price: Number(form.price) });
      version++;
      toast(t('saved'));
      if (again) {
        // Jenis dan kategori terakhir dipertahankan.
        form = { ...blank(), unit_id: form.unit_id, category_ids: [...form.category_ids] };
        nameInput?.focus();
      } else form = null;
    } catch (e) {
      formError = errText(e);
    }
  }

  async function lists(fn: () => Promise<unknown>) {
    try {
      await fn();
      await loadLists();
      if (category && !categories.some((c) => c.id === category)) category = null;
    } catch (e) {
      toast(errText(e));
    }
  }
</script>

<section class="panel">
  <div class="row between wrap">
    <h2>{t('products')} <small class="muted">{t('nItems', { n: total })}</small></h2>
    <div class="row">
      {#if app.user?.role === 'admin'}
        <button class="ghost" onclick={() => (managing = true)}>{t('manageLists')}</button>
      {/if}
      <button class="primary" onclick={() => { formError = ''; form = blank(); }}>+ {t('addProduct')}</button>
    </div>
  </div>
  <SearchBox bind:value={query} placeholder={t('search')} />
  <CategoryTabs {categories} bind:value={category} />
  {#if !items.length}<p class="muted empty">{query || category ? t('noMatch') : t('noProducts')}</p>{/if}
  {#each items as p (p.id)}
    <div class="record">
      <Thumb name={p.name} category={p.category_ids[0] ?? 0} small />
      <span class="grow">
        <b>{p.name}</b>
        <small class="muted">{p.unit} · {categories.filter((c) => p.category_ids.includes(c.id)).map((c) => c.name).join(', ')}{p.barcode ? ` · ${p.barcode}` : ''}</small>
      </span>
      <b class="amount">{rupiah(p.price)}</b>
      <button class="ghost" onclick={() => edit(p)}>{t('edit')}</button>
      <button class="icon" aria-label={`${t('remove')} ${p.name}`} onclick={() => (removing = p)}><Icon name="trash" /></button>
    </div>
  {/each}
  {#if items.length < total && limit < 200}
    <button class="ghost" onclick={() => (limit += 60)}>{t('loadMore')}</button>
  {/if}
</section>

{#if form}
  <Modal title={form.id ? t('editProduct') : t('addProduct')} onclose={() => (form = null)}>
    <form onsubmit={(e) => { e.preventDefault(); save(false); }}>
      <label>{t('name')}<input bind:value={form.name} bind:this={nameInput} maxlength="100" required /></label>
      <label>{t('barcode')}<input data-barcode bind:value={form.barcode} autocomplete="off" /></label>
      <label>{t('price')}
        <input inputmode="numeric" value={form.price}
          oninput={(e) => { const v = e.currentTarget.value.replace(/\D/g, '').slice(0, 12); form!.price = v; e.currentTarget.value = v; }} />
      </label>
      <label>{t('unit')}
        <select bind:value={form.unit_id}>{#each units as u}<option value={u.id}>{u.name}</option>{/each}</select>
      </label>
      <fieldset>
        <legend>{t('categories')}</legend>
        <div class="tabs">
          {#each categories as c}
            <label class="chip">
              <input type="checkbox" value={c.id} bind:group={form.category_ids}
                disabled={form.category_ids.length >= 3 && !form.category_ids.includes(c.id)} />{c.name}
            </label>
          {/each}
        </div>
      </fieldset>
      {#if formError}<p class="error" role="alert">{formError}</p>{/if}
      <div class="actions">
        {#if !form.id}<button type="button" class="ghost" onclick={() => save(true)}>{t('saveMore')}</button>{/if}
        <button class="primary">{t('save')}</button>
      </div>
    </form>
  </Modal>
{/if}

{#if removing}
  <Modal title={t('remove')} onclose={() => (removing = null)}>
    <p>{t('deleteAsk', { name: removing.name })}</p>
    <div class="actions">
      <button class="ghost" onclick={() => (removing = null)}>{t('cancel')}</button>
      <button class="danger" onclick={async () => { await api.deleteProduct(removing!.id); removing = null; version++; }}>{t('yes')}</button>
    </div>
  </Modal>
{/if}

{#if managing}
  <Modal title={t('manageLists')} onclose={() => (managing = false)}>
    {#each groups as { kind, list } (kind)}
      <h3>{t(kind === 'category' ? 'category' : 'unit')}</h3>
      {#each list as n (n.id)}
        <div class="row between">
          <span>{n.name}</span>
          <button class="icon" aria-label={`${t('remove')} ${n.name}`} onclick={() => lists(() => api.deleteNamed(kind, n.id))}><Icon name="trash" /></button>
        </div>
      {/each}
      <form class="row" onsubmit={(e) => { e.preventDefault(); lists(async () => { await api.addNamed(kind, names[kind]); names[kind] = ''; }); }}>
        <input class="grow" bind:value={names[kind]} placeholder={t('newName')} maxlength="30" required />
        <button class="primary">{t('add')}</button>
      </form>
    {/each}
  </Modal>
{/if}
