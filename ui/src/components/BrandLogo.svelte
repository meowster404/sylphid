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

{#if !monochrome && id === 'google'}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label="Google"
  >
    <path
      fill="#4285F4"
      d="M23.49 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"
    />
    <path
      fill="#34A853"
      d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"
    />
    <path
      fill="#FBBC05"
      d="M5.27 14.29c-.24-.72-.38-1.49-.38-2.29s.14-1.57.38-2.29V6.62H1.29C.47 8.24 0 10.06 0 12s.47 3.76 1.29 5.38l3.98-3.09z"
    />
    <path
      fill="#EA4335"
      d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"
    />
  </svg>
{:else if !monochrome && id === 'bing'}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label="Microsoft Bing"
  >
    <path
      fill="#1E73E8"
      d="M5 3v15.2l4.2 2.8 9.8-5.6V10.6L9.8 7.4l1.9 4.5 3.4 1.3-5.9 3.4V5.2L5 3z"
    />
  </svg>
{:else if !monochrome && id === 'yahoo'}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label="Yahoo!"
  >
    <rect x="1" y="1" width="22" height="22" rx="6" fill="#6001D2" />
    <path
      fill="#FFFFFF"
      d="M6.2 7.2h2.7l2.2 4.4 2.2-4.4h2.6l-3.6 6.7v3.4H10v-3.4L6.2 7.2zm10.6 0h2.1l-.5 6.3h-1.1l-.5-6.3zm1.1 7.6a1.15 1.15 0 1 1 0 2.3 1.15 1.15 0 0 1 0-2.3z"
    />
  </svg>
{:else if !monochrome && id === 'duckduckgo' && brand}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label={brand.title}
  >
    <circle cx="12" cy="12" r="10.5" fill="#FFFFFF" />
    <path fill={brand.hex} d={brand.path} />
  </svg>
{:else if !monochrome && id === 'brave' && brand}
  <svg
    class="brand-logo"
    width={size}
    height={size}
    viewBox="0 0 24 24"
    role="img"
    aria-label={brand.title}
  >
    <path
      fill="#FFFFFF"
      d="M12 2.4 5.2 4.8 3.8 8.4 5.4 15.6 12 21.6 18.6 15.6 20.2 8.4 18.8 4.8z"
    />
    <path fill={brand.hex} d={brand.path} />
  </svg>
{:else if brand}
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
