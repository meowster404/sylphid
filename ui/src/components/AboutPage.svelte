<script lang="ts">
  import { Check, Copy } from 'lucide-svelte';
  import { formatVersionBanner } from '../lib/constants';
  import type { VersionInfo } from '../lib/types';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    versionInfo: VersionInfo;
  }

  let { versionInfo }: Props = $props();
  let copied = $state(false);

  const banner = $derived(formatVersionBanner(versionInfo));

  async function copyVersion() {
    try {
      await navigator.clipboard?.writeText(banner);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch {
      copied = false;
    }
  }
</script>

<section class="panel-view about-view" aria-label="About Sylphid">
  <div class="about-hero">
    <div class="brand-lockup">
      <img src="/favicon.svg" alt="Sylphid browser icon" width="48" height="48" />
      <span class="brand-wordmark">Sylphid</span>
    </div>
    <p class="version-line">{banner}</p>
  </div>

  <div class="stack-pills">
    <span class="stack-pill"><BrandLogo id="rust" size={14} /> Rust core</span>
    <span class="stack-pill"><BrandLogo id="chromium" size={14} /> Chromium / CEF</span>
    <span class="stack-pill"><BrandLogo id="svelte" size={14} /> Svelte 5 UI</span>
    <span class="stack-pill"
      ><BrandLogo id="github" size={14} monochrome /> Open source (MPL-2.0)</span
    >
  </div>

  <dl class="about-meta">
    <div>
      <dt>Sylphid version</dt>
      <dd>{versionInfo.sylphidVersion}</dd>
    </div>
    <div>
      <dt>Chromium version</dt>
      <dd>{versionInfo.chromiumVersion}</dd>
    </div>
    <div>
      <dt>CEF build</dt>
      <dd>{versionInfo.cefVersion}</dd>
    </div>
    <div>
      <dt>Engine backend</dt>
      <dd>{versionInfo.engineBackend}</dd>
    </div>
  </dl>

  <button type="button" class="primary-btn copy-btn" onclick={copyVersion}>
    {#if copied}
      <Check size={14} strokeWidth={1.75} />
      <span>Copied</span>
    {:else}
      <Copy size={14} strokeWidth={1.75} />
      <span>Copy version string</span>
    {/if}
  </button>
</section>

<style>
  .about-hero {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }

  .stack-pills {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .stack-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 999px;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-control);
    font-size: 13px;
    font-weight: 500;
  }

  .copy-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
</style>
