<script lang="ts">
  import { Globe, Trash2 } from 'lucide-svelte';
  import type { HistoryEntry } from '../lib/types';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    entries: HistoryEntry[];
    onOpenUrl: (url: string) => void;
    onDeleteEntry: (id: string) => void;
    onClearAll: () => void;
  }

  let { entries, onOpenUrl, onDeleteEntry, onClearAll }: Props = $props();
  let query = $state('');
  let selectedIds = $state<string[]>([]);

  const filtered = $derived(
    entries.filter(
      (e) =>
        e.title.toLowerCase().includes(query.toLowerCase()) ||
        e.url.toLowerCase().includes(query.toLowerCase())
    )
  );

  function dayKey(ts: number): string {
    const d = new Date(Number.isFinite(ts) ? ts : Date.now());
    return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
  }

  function formatDayHeading(ts: number): string {
    const d = new Date(Number.isFinite(ts) ? ts : Date.now());
    const now = new Date();
    const todayKey = dayKey(now.getTime());
    const yestKey = dayKey(now.getTime() - 86_400_000);
    const full = d.toLocaleDateString(undefined, {
      weekday: 'long',
      month: 'long',
      day: 'numeric',
      year: 'numeric'
    });
    const key = dayKey(d.getTime());
    if (key === todayKey) return `Today - ${full}`;
    if (key === yestKey) return `Yesterday - ${full}`;
    return full;
  }

  function formatTime(ts: number): string {
    if (!Number.isFinite(ts)) return '';
    return new Date(ts).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
  }

  function domainFromUrl(url: string): string {
    try {
      return new URL(url).hostname.replace(/^www\./, '');
    } catch {
      return url;
    }
  }

  function brandForDomain(domain: string): string | null {
    if (domain.includes('google.')) return 'google';
    if (domain.includes('github.')) return 'github';
    if (domain.includes('duckduckgo.')) return 'duckduckgo';
    if (domain.includes('brave.')) return 'brave';
    if (domain.includes('bing.')) return 'bing';
    if (domain.includes('yahoo.')) return 'yahoo';
    return null;
  }

  const grouped = $derived.by(() => {
    const groups: { key: string; heading: string; items: HistoryEntry[] }[] = [];
    for (const entry of filtered) {
      const key = dayKey(entry.visitedAt);
      const existing = groups.find((g) => g.key === key);
      if (existing) {
        existing.items.push(entry);
      } else {
        groups.push({ key, heading: formatDayHeading(entry.visitedAt), items: [entry] });
      }
    }
    return groups;
  });

  function toggleSelected(id: string) {
    if (selectedIds.includes(id)) {
      selectedIds = selectedIds.filter((x) => x !== id);
    } else {
      selectedIds = [...selectedIds, id];
    }
  }

  function deleteSelected() {
    for (const id of selectedIds) {
      onDeleteEntry(id);
    }
    selectedIds = [];
  }
</script>

<section class="panel-view" aria-label="History">
  <div class="panel-header">
    <h2>History</h2>
    <div class="panel-actions">
      <input type="search" bind:value={query} placeholder="Search history..." />
      {#if selectedIds.length > 0}
        <button type="button" class="danger-btn" onclick={deleteSelected}>
          Delete selected ({selectedIds.length})
        </button>
      {/if}
      <button type="button" class="danger-btn" onclick={onClearAll} disabled={entries.length === 0}>
        Clear all
      </button>
    </div>
  </div>

  {#if grouped.length === 0}
    <p class="empty">No matching history entries.</p>
  {:else}
    <div class="history-days">
      {#each grouped as group (group.key)}
        <div class="day-card">
          <div class="day-heading">{group.heading}</div>
          <ul class="day-list">
            {#each group.items as entry (entry.id)}
              {@const domain = domainFromUrl(entry.url)}
              {@const brandId = brandForDomain(domain)}
              <li class="history-row">
                <input
                  type="checkbox"
                  class="row-check"
                  checked={selectedIds.includes(entry.id)}
                  onchange={() => toggleSelected(entry.id)}
                  aria-label={`Select ${entry.title}`}
                />
                <span class="row-time">{formatTime(entry.visitedAt)}</span>
                <button type="button" class="row-link" onclick={() => onOpenUrl(entry.url)}>
                  <span class="row-icon" aria-hidden="true">
                    {#if brandId}
                      <BrandLogo id={brandId} size={15} />
                    {:else}
                      <Globe size={15} strokeWidth={1.75} />
                    {/if}
                  </span>
                  <strong class="row-title">{entry.title || domain}</strong>
                  <span class="row-domain">{domain}</span>
                </button>
                <button
                  type="button"
                  class="row-remove"
                  onclick={() => onDeleteEntry(entry.id)}
                  title="Remove from history"
                  aria-label="Remove from history"
                >
                  <Trash2 size={14} strokeWidth={1.75} />
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .history-days {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .day-card {
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    box-shadow: var(--shadow-control);
    overflow: hidden;
  }

  .day-heading {
    padding: 14px 18px;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    border-bottom: 1px solid var(--border);
  }

  .day-list {
    list-style: none;
    margin: 0;
    padding: 6px 0;
  }

  .history-row {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 7px 18px;
    transition: background-color 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .history-row:hover {
      background: var(--bg-hover);
    }
  }

  .row-check {
    width: 15px;
    height: 15px;
    margin: 0;
    accent-color: var(--accent);
    cursor: pointer;
    flex-shrink: 0;
  }

  .row-time {
    width: 68px;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    flex-shrink: 0;
  }

  .row-link {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    padding: 0;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }

  .row-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    flex-shrink: 0;
  }

  .row-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row-domain {
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex-shrink: 0;
    max-width: 180px;
  }

  .row-remove {
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 9999px;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    opacity: 0;
    transition:
      opacity 120ms var(--ease-out),
      background-color 120ms var(--ease-out),
      color 120ms var(--ease-out);
  }

  .history-row:hover .row-remove,
  .history-row:focus-within .row-remove {
    opacity: 1;
  }

  @media (hover: hover) and (pointer: fine) {
    .row-remove:hover {
      background: var(--bg-active);
      color: var(--danger);
    }
  }
</style>
