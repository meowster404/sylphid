<script lang="ts">
  import { ArrowUpRight, Search } from 'lucide-svelte';
  import type { BookmarkEntry, SearchEngine } from '../lib/types';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    activeEngine: SearchEngine;
    bookmarks: BookmarkEntry[];
    onNavigate: (input: string) => void;
  }

  let { activeEngine, bookmarks, onNavigate }: Props = $props();
  let query = $state('');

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
    <h1 class="brand-headline">Private browsing, uncluttered.</h1>
    <p class="newtab-sub">Fast Chromium core with zero default telemetry.</p>
  </div>

  <form class="newtab-search" onsubmit={handleSearch}>
    <BrandLogo id={activeEngine.id} size={18} />
    <input
      type="text"
      bind:value={query}
      placeholder="Search with {activeEngine.name} or enter URL"
      aria-label="New tab search"
    />
    <button type="submit" class="search-go" aria-label="Search">
      <Search size={16} strokeWidth={1.75} />
    </button>
  </form>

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

  .newtab-sub {
    margin: 0;
    color: var(--muted);
    font-size: 14px;
    font-weight: 400;
  }

  .newtab-search {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 16px;
    background: var(--bg-surface);
    backdrop-filter: var(--surface-blur);
    border: 1px solid var(--border-control);
    border-radius: var(--radius-panel);
    box-shadow: var(--shadow-inset);
    transition: border-color 150ms var(--ease-out);
  }

  .newtab-search:focus-within {
    border-color: var(--accent);
  }

  .newtab-search:has(input:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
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
    border-radius: var(--radius-control);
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
