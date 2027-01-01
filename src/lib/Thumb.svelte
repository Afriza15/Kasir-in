<script lang="ts">
  // PRD tidak menyimpan foto barang, jadi dipakai inisial berwarna.
  let { name, category, small = false }: { name: string; category: number; small?: boolean } = $props();
  const initials = $derived(name.split(/\s+/).slice(0, 2).map((w) => w[0]).join('').toUpperCase());
</script>

<div class={[`thumb tone${category % 3}`, { small }]} aria-hidden="true">{initials}</div>
