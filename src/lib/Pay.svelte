<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from './api';
  import { app, t, rupiah, errText, toast, cartTotal, clearCart, refreshCart } from './state.svelte';
  import Modal from './Modal.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let method = $state<'cash' | 'qris'>('cash');
  let digits = $state('');
  let qris = $state<string | null>(null);
  let loaded = $state(false);
  let busy = $state(false);
  let done = $state<{ id: number; total: number; change: number } | null>(null);

  const total = $derived(cartTotal());
  const received = $derived(Number(digits) || 0);
  const quick = [5000, 10000, 20000, 50000, 100000];

  onMount(async () => {
    qris = await api.qris().catch(() => null);
    loaded = true;
  });

  async function finish() {
    if (busy) return;
    busy = true;
    try {
      const lines = app.cart.map(({ product_id, qty }) => ({ product_id, qty }));
      done = await api.checkout(lines, method, method === 'cash' ? received : total, total);
      clearCart();
    } catch (e) {
      toast(errText(e));
      if (String(e) === 'cart_changed') {
        await refreshCart();
        onclose();
      }
    }
    busy = false;
  }
</script>

<Modal title={done ? t('success') : t('payment')} {onclose}>
  {#if done}
    <div class="done">
      <div class="tick">✓</div>
      <p class="muted">{t('trxNo', { n: done.id })}</p>
      <div class="row between"><span>{t('total')}</span><b>{rupiah(done.total)}</b></div>
      <div class="row between big-text"><span>{t('change')}</span><b>{rupiah(done.change)}</b></div>
      <button class="primary wide" onclick={onclose}>{t('newSale')}</button>
    </div>
  {:else}
    <div class="row between total"><span>{t('total')}</span><b>{rupiah(total)}</b></div>
    <div class="segment wide">
      <button class={{ active: method === 'cash' }} onclick={() => (method = 'cash')}>{t('cash')}</button>
      <button class={{ active: method === 'qris' }} onclick={() => (method = 'qris')}>{t('qris')}</button>
    </div>
    {#if method === 'cash'}
      <form onsubmit={(e) => { e.preventDefault(); if (received >= total) finish(); }}>
        <label>{t('received')}
          <input class="money" inputmode="numeric" value={digits ? Number(digits).toLocaleString('id-ID') : ''}
            oninput={(e) => { digits = e.currentTarget.value.replace(/\D/g, '').slice(0, 13); e.currentTarget.value = digits ? Number(digits).toLocaleString('id-ID') : ''; }} />
        </label>
        <div class="tabs quick">
          <button type="button" onclick={() => (digits = String(total))}>{t('exact')}</button>
          {#each quick as q}
            <button type="button" disabled={q < total} onclick={() => (digits = String(q))}>{q.toLocaleString('id-ID')}</button>
          {/each}
        </div>
        <div class="row between big-text">
          {#if digits && received < total}<span class="error">{t('short', { amount: rupiah(total - received) })}</span>
          {:else}<span>{t('change')}</span><b>{rupiah(Math.max(0, received - total))}</b>{/if}
        </div>
        <button class="primary wide big" disabled={busy || received < total}>{t('finish')}</button>
      </form>
    {:else if qris}
      <img class="qr-image" src={qris} alt={t('qrisImage')} />
      <p class="muted">{t('qrisHint')}</p>
      <button class="primary wide big" disabled={busy} onclick={finish}>{t('qrisConfirm')}</button>
    {:else if loaded}
      <p class="warn">{t('qrisEmpty')}</p>
    {/if}
  {/if}
</Modal>
