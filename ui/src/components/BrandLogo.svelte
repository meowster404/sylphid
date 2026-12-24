<script lang="ts">
  import { Search } from 'lucide-svelte';
  import { getBrandIcon } from '../lib/brands';

  interface Props {
    id: string;
    size?: number;
    monochrome?: boolean;
  }

  let { id, size = 16, monochrome = false }: Props = $props();
  const brand = $derived(getBrandIcon(id));
</script>

{#if brand}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label={brand.title}
    style="color: {monochrome ? 'currentColor' : brand.hex}"
  >
    <path fill="currentColor" d={brand.path} />
  </svg>
{:else}
  <Search {size} strokeWidth={1.75} aria-hidden="true" />
{/if}

<style>
  .brand-logo {
    display: inline-block;
    flex-shrink: 0;
  }
</style>
