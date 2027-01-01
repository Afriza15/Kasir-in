<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { pushDialog } from './nav';
  import { t } from './state.svelte';
  import Icon from './Icon.svelte';

  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
  onMount(() => pushDialog(() => onclose()));
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="modal" role="dialog" aria-modal="true" aria-label={title}>
    <header>
      <h2>{title}</h2>
      <button class="icon" aria-label={t('close')} onclick={onclose}><Icon name="x" /></button>
    </header>
    {@render children()}
  </div>
</div>
