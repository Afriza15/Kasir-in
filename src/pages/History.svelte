<script lang="ts">
  import { api, type Filter, type TrxDetail, type TrxRow } from '../lib/api';
  import { t, rupiah, dateText, toast, errText } from '../lib/state.svelte';
  import SearchBox from '../lib/SearchBox.svelte';
  import Modal from '../lib/Modal.svelte';
  import type { Key } from '../lib/i18n';

  type Range = 'today' | 'days7' | 'days30' | 'allTime' | 'custom';
  const ranges: Range[] = ['today', 'days7', 'days30', 'allTime', 'custom'];
  let range = $state<Range>('today');
  let fromDate = $state('');
  let toDate = $state('');
  let method = $state('');
  let query = $state('');
  let limit = $state(50);
  let rows = $state<TrxRow[]>([]);
  let total = $state(0);
  let detail = $state<TrxDetail | null>(null);
  let ticket = 0;

  // Batas hari mengikuti zona waktu perangkat.
  function dayStart(value: string, addDays = 0): number | null {
    const d = value ? new Date(`${value}T00:00:00`) : null;
    if (!d || Number.isNaN(d.getTime())) return null;
    d.setDate(d.getDate() + addDays);
    return Math.floor(d.getTime() / 1000);
  }
  function filter(): Filter {
    const f: Filter = { from: null, to: null, method: method || null, query };
    if (range === 'custom') {
      f.from = dayStart(fromDate);
      f.to = dayStart(toDate, 1);
    } else if (range !== 'allTime') {
      const d = new Date();
      d.setHours(0, 0, 0, 0);
      d.setDate(d.getDate() - (range === 'today' ? 0 : range === 'days7' ? 6 : 29));
      f.from = Math.floor(d.getTime() / 1000);
    }
    return f;
  }

  async function load(f: Filter, n: number) {
    const mine = ++ticket;
    try {
      const page = await api.history(f, n, 0);
      if (mine !== ticket) return;
      rows = page.items;
      total = page.total;
    } catch (e) {
      toast(errText(e));
    }
  }
  $effect(() => { load(filter(), limit); });

  const methodKey = (m: string) => (m === 'cash' ? 'cash' : 'qris') as Key;
</script>

<section class="panel">
  <div class="row between"><h2>{t('history')}</h2><small class="muted">{t('nTrx', { n: total })}</small></div>
  <div class="tabs">
    {#each ranges as r}
      <button class={{ active: range === r }} onclick={() => { range = r; limit = 50; }}>{t(r)}</button>
    {/each}
  </div>
  {#if range === 'custom'}
    <div class="row">
      <label class="grow">{t('from')}<input type="date" bind:value={fromDate} /></label>
      <label class="grow">{t('to')}<input type="date" bind:value={toDate} /></label>
    </div>
  {/if}
  <div class="row wrap">
    <div class="grow"><SearchBox bind:value={query} placeholder={t('searchHistory')} /></div>
    <select bind:value={method} aria-label={t('method')}>
      <option value="">{t('method')}: {t('all')}</option>
      <option value="cash">{t('cash')}</option>
      <option value="qris">{t('qris')}</option>
    </select>
  </div>

  {#if !rows.length}<p class="muted empty">{t('noHistory')}</p>{/if}
  {#each rows as r (r.id)}
    <button class="record" onclick={async () => (detail = await api.detail(r.id))}>
      <span class="grow">
        <b>{t('trxNo', { n: r.id })}</b>
        <small class="muted">{dateText(r.created_at)} · {r.cashier} · {t('nPcs', { n: r.item_count })}</small>
      </span>
      <span class="badge {r.method}">{t(methodKey(r.method))}</span>
      <b class="amount">{rupiah(r.total)}</b>
    </button>
  {/each}
  {#if rows.length < total && limit < 200}
    <button class="ghost" onclick={() => (limit += 50)}>{t('loadMore')}</button>
  {/if}
</section>

{#if detail}
  <Modal title={t('trxNo', { n: detail.head.id })} onclose={() => (detail = null)}>
    <p class="muted">{t('date')}: {dateText(detail.head.created_at)}<br />{t('cashierName')}: {detail.head.cashier}<br />{t('method')}: {t(methodKey(detail.head.method))}</p>
    {#each detail.lines as l}
      <div class="row between"><span>{l.name}<br /><small class="muted">{l.qty} × {rupiah(l.price)}</small></span><span>{rupiah(l.qty * l.price)}</span></div>
    {/each}
    <hr />
    <div class="row between total"><span>{t('total')}</span><b>{rupiah(detail.head.total)}</b></div>
    <div class="row between"><span>{t('received')}</span><span>{rupiah(detail.head.received)}</span></div>
    <div class="row between"><span>{t('change')}</span><span>{rupiah(detail.head.change)}</span></div>
  </Modal>
{/if}
