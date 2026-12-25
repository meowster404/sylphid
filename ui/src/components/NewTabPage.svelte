<script lang="ts">
  import { ArrowUpRight, Clock, Search } from 'lucide-svelte';
  import type { BookmarkEntry, HistoryEntry, SearchEngine } from '../lib/types';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    activeEngine: SearchEngine;
    bookmarks: BookmarkEntry[];
    history?: HistoryEntry[];
    onNavigate: (input: string) => void;
  }

  let { activeEngine, bookmarks, history = [], onNavigate }: Props = $props();
  let query = $state('');
  let focused = $state(false);

  const suggestions = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const items: { label: string; url: string }[] = [];
    for (const h of history) {
      if (items.some((i) => i.url === h.url)) continue;
      if (!q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)) {
        items.push({ label: h.title || h.url, url: h.url });
      }
      if (items.length >= 4) break;
    }
    if (items.length < 4) {
      for (const b of bookmarks) {
        if (items.some((i) => i.url === b.url)) continue;
        if (!q || b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q)) {
          items.push({ label: b.title || b.url, url: b.url });
        }
        if (items.length >= 4) break;
      }
    }
    return items;
  });

  function handleSearch(e: SubmitEvent) {
    e.preventDefault();
    if (!query.trim()) return;
    onNavigate(query);
    query = '';
  }

  function domainLabel(url: string): string {
    try {
      return new URL(url).hostname;
    } catch {
      return url;
    }
  }
</script>

<div class="newtab-stage">
  <div class="newtab-header">
    <div class="brand-lockup">
      <img src="/favicon.svg" alt="Sylphid" width="48" height="48" />
      <span class="brand-wordmark">Sylphid</span>
    </div>
    <h1 class="brand-headline">Browse like the wind.</h1>
  </div>

  <div class="search-shell" class:expanded={focused && suggestions.length > 0}>
    <form class="newtab-search" onsubmit={handleSearch}>
      <BrandLogo id={activeEngine.id} size={18} />
      <input
        type="text"
        bind:value={query}
        onfocus={() => (focused = true)}
        onblur={() => setTimeout(() => (focused = false), 150)}
        placeholder="Search with {activeEngine.name} or enter URL"
        aria-label="New tab search"
      />
      <button type="submit" class="search-go" aria-label="Search">
        <Search size={16} strokeWidth={1.75} />
      </button>
    </form>

    {#if focused && suggestions.length > 0}
      <div class="search-suggestions" role="listbox" aria-label="Recent searches and sites">
        {#each suggestions as item (item.url)}
          <button
            type="button"
            class="suggestion-row"
            onmousedown={(e) => {
              e.preventDefault();
              onNavigate(item.url);
            }}
          >
            <Clock size={14} strokeWidth={1.75} />
            <span class="suggestion-label">{item.label}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>

  {#if bookmarks.length > 0}
    <div class="pinned-grid" aria-label="Pinned sites">
      {#each bookmarks.slice(0, 4) as bm (bm.id)}
        <button type="button" class="site-tile" onclick={() => onNavigate(bm.url)} title={bm.url}>
          <span class="site-dot">{bm.title.slice(0, 1).toUpperCase()}</span>
          <div class="site-meta">
            <strong>{bm.title}</strong>
            <span>{domainLabel(bm.url)}</span>
          </div>
          <ArrowUpRight size={14} strokeWidth={1.75} />
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .newtab-stage {
    max-width: 640px;
    margin: 76px auto 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 28px;
  }

  .newtab-header {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    text-align: center;
  }

  .newtab-header .brand-headline {
    margin: 4px 0 0;
  }

  .search-shell {
    width: 100%;
    background: var(--bg-surface);
    backdrop-filter: var(--surface-blur);
    border: 1px solid var(--border-control);
    border-radius: 28px;
    box-shadow: var(--shadow-inset);
    overflow: hidden;
    transition: border-color 150ms var(--ease-out);
  }

  .search-shell.expanded {
    border-radius: 20px;
  }

  .search-shell:focus-within {
    border-color: var(--accent);
  }

  .search-shell:has(input:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .newtab-search {
    box-sizing: border-box;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 16px;
  }

  .search-suggestions {
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--border);
    padding: 6px;
  }

  .suggestion-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    transition:
      background-color 120ms var(--ease-out),
      color 120ms var(--ease-out);
  }

  .suggestion-label {
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (hover: hover) and (pointer: fine) {
    .suggestion-row:hover {
      background: var(--bg-hover);
      color: var(--text);
    }
  }

  .newtab-search input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    font-weight: 400;
    outline: none;
  }

  .newtab-search input:focus-visible {
    outline: none;
  }

  .search-go {
    width: 36px;
    height: 36px;
    flex-shrink: 0;
    border-radius: 9999px;
    border: 1px solid transparent;
    background: var(--accent);
    color: var(--accent-text);
    box-shadow: var(--shadow-control);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: transform 120ms var(--ease-out);
  }

  .search-go:active {
    transform: scale(0.96);
  }

  .pinned-grid {
    width: 100%;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 10px;
  }

  .site-tile {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-radius: var(--radius-panel);
    border: 1px solid var(--border);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      border-color 140ms var(--ease-out),
      background-color 140ms var(--ease-out),
      transform 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .site-tile:hover {
      border-color: var(--accent);
      background: var(--bg-hover);
      transform: translateY(-1px);
    }
  }

  .site-dot {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    box-shadow: var(--shadow-inset);
    color: var(--accent-soft);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 600;
    font-size: 13px;
    flex-shrink: 0;
  }

  .site-meta {
    flex: 1;
    min-width: 0;
  }

  .site-meta strong {
    display: block;
    font-size: 13px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .site-meta span {
    display: block;
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
