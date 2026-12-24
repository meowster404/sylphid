<script lang="ts">
  import type { BookmarkEntry } from '../lib/types';

  interface Props {
    bookmarks: BookmarkEntry[];
    onOpenUrl: (url: string) => void;
    onAddBookmark: (title: string, url: string, folder: string) => void;
    onRemoveBookmark: (id: string) => void;
  }

  let { bookmarks, onOpenUrl, onAddBookmark, onRemoveBookmark }: Props = $props();
  let query = $state('');
  let title = $state('');
  let url = $state('');
  let folder = $state('General');

  const filtered = $derived(
    bookmarks.filter(
      (b) =>
        b.title.toLowerCase().includes(query.toLowerCase()) ||
        b.url.toLowerCase().includes(query.toLowerCase()) ||
        b.folder.toLowerCase().includes(query.toLowerCase())
    )
  );

  function handleAdd(e: SubmitEvent) {
    e.preventDefault();
    if (!url.trim()) return;
    onAddBookmark(title.trim() || url.trim(), url.trim(), folder.trim() || 'General');
    title = '';
    url = '';
  }
</script>

<section class="panel-view" aria-label="Bookmarks">
  <div class="panel-header">
    <h2>Bookmarks</h2>
    <input type="search" bind:value={query} placeholder="Filter bookmarks..." />
  </div>

  <form class="inline-form" onsubmit={handleAdd}>
    <input type="text" bind:value={title} placeholder="Title" />
    <input type="text" bind:value={url} placeholder="https://..." required />
    <input type="text" bind:value={folder} placeholder="Folder" />
    <button type="submit" class="primary-btn">Add</button>
  </form>

  {#if filtered.length === 0}
    <p class="empty">No bookmarks found.</p>
  {:else}
    <ul class="item-list">
      {#each filtered as bm (bm.id)}
        <li class="item-row">
          <button type="button" class="item-link" onclick={() => onOpenUrl(bm.url)}>
            <strong>{bm.title}</strong>
            <span>{bm.url}</span>
          </button>
          <span class="tag">{bm.folder}</span>
          <button type="button" class="remove-btn" onclick={() => onRemoveBookmark(bm.id)}>
            Delete
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>
