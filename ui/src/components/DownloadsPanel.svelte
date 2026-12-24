<script lang="ts">
  import type { DownloadItem } from '../lib/types';

  interface Props {
    downloads: DownloadItem[];
    onTogglePause: (id: string) => void;
    onCancel: (id: string) => void;
    onClearCompleted: () => void;
  }

  let { downloads, onTogglePause, onCancel, onClearCompleted }: Props = $props();

  function formatMb(bytes: number): string {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  function progressPct(item: DownloadItem): number {
    if (item.totalBytes <= 0) return 0;
    return Math.min(100, Math.round((item.receivedBytes / item.totalBytes) * 100));
  }
</script>

<section class="panel-view" aria-label="Downloads">
  <div class="panel-header">
    <h2>Downloads</h2>
    <button type="button" class="danger-btn" onclick={onClearCompleted}>Clear completed</button>
  </div>

  {#if downloads.length === 0}
    <p class="empty">No downloads yet.</p>
  {:else}
    <ul class="item-list">
      {#each downloads as dl (dl.id)}
        <li class="item-row">
          <div class="item-link static">
            <strong>{dl.filename}</strong>
            <span>
              {dl.status} · {formatMb(dl.receivedBytes)} / {formatMb(dl.totalBytes)} ({progressPct(
                dl
              )}%)
            </span>
            <div class="dl-track" aria-hidden="true">
              <div class="dl-fill" style="width: {progressPct(dl)}%"></div>
            </div>
          </div>
          {#if dl.status === 'in_progress' || dl.status === 'paused'}
            <button type="button" class="secondary-btn" onclick={() => onTogglePause(dl.id)}>
              {dl.status === 'paused' ? 'Resume' : 'Pause'}
            </button>
            <button type="button" class="remove-btn" onclick={() => onCancel(dl.id)}>Cancel</button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .dl-track {
    margin-top: 6px;
    height: 4px;
    width: 100%;
    border-radius: 999px;
    background: var(--bg-active);
    overflow: hidden;
  }

  .dl-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 999px;
  }
</style>
