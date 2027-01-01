<script lang="ts">
  import type { Named } from './api';
  import { t } from './state.svelte';

  let { categories, value = $bindable() }: { categories: Named[]; value: number | null } = $props();
</script>

<div class="tabs">
  <button class={{ active: value === null }} onclick={() => (value = null)}>{t('all')}</button>
  {#each categories as c (c.id)}
    <button class={{ active: value === c.id }} onclick={() => (value = c.id)}>{c.name}</button>
  {/each}
</div>
