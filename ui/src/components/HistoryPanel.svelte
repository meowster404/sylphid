<script lang="ts">
  import type { HistoryEntry } from '../lib/types';

  interface Props {
    entries: HistoryEntry[];
    onOpenUrl: (url: string) => void;
    onDeleteEntry: (id: string) => void;
    onClearAll: () => void;
  }

  let { entries, onOpenUrl, onDeleteEntry, onClearAll }: Props = $props();
  let query = $state('');

  const filtered = $derived(
    entries.filter(
      (e) =>
        e.title.toLowerCase().includes(query.toLowerCase()) ||
        e.url.toLowerCase().includes(query.toLowerCase())
    )
  );
</script>

<section class="panel-view" aria-label="History">
  <div class="panel-header">
    <h2>History</h2>
    <div class="panel-actions">
      <input type="search" bind:value={query} placeholder="Filter history..." />
      <button type="button" class="danger-btn" onclick={onClearAll} disabled={entries.length === 0}>
        Clear all
      </button>
    </div>
  </div>

  {#if filtered.length === 0}
    <p class="empty">No matching history entries.</p>
  {:else}
    <ul class="item-list">
      {#each filtered as entry (entry.id)}
        <li class="item-row">
          <button type="button" class="item-link" onclick={() => onOpenUrl(entry.url)}>
            <strong>{entry.title}</strong>
            <span>{entry.url}</span>
          </button>
          <span class="meta">{new Date(entry.visitedAt).toLocaleTimeString()}</span>
          <button type="button" class="remove-btn" onclick={() => onDeleteEntry(entry.id)}>
            Remove
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
