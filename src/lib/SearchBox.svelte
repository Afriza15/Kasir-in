<script lang="ts">
  import Icon from './Icon.svelte';
  let { value = $bindable(), placeholder, onenter }:
    { value: string; placeholder: string; onenter?: () => void } = $props();
</script>

<form class="search" onsubmit={(e) => { e.preventDefault(); onenter?.(); }}>
  <Icon name="search" />
  <input bind:value {placeholder} aria-label={placeholder} />
</form>
