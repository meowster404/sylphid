<script lang="ts">
  import {
    ArrowLeft,
    ArrowRight,
    Bookmark,
    Download,
    History,
    Home,
    Info,
    Menu,
    RotateCw,
    Settings,
    Star,
    X
  } from 'lucide-svelte';
  import { animatePopoverEntrance } from '../lib/motion';
  import type { PanelKind, SearchEngine, Tab } from '../lib/types';
  import ActionIcon from './ActionIcon.svelte';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    activeTab: Tab | undefined;
    activeEngine: SearchEngine;
    isBookmarked: boolean;
    hasActiveDownload: boolean;
    activePanel: PanelKind;
    useNativeMenu?: boolean;
    onBack: () => void;
    onForward: () => void;
    onReloadOrStop: () => void;
    onGoHome: () => void;
    onNavigate: (input: string) => void;
    onToggleBookmark: () => void;
    onOpenPanel: (panel: PanelKind) => void;
    onOpenNativeMenu?: (x: number, y: number) => void;
  }

  let {
    activeTab,
    activeEngine,
    isBookmarked,
    hasActiveDownload,
    activePanel,
    useNativeMenu = false,
    onBack,
    onForward,
    onReloadOrStop,
    onGoHome,
    onNavigate,
    onToggleBookmark,
    onOpenPanel,
    onOpenNativeMenu
  }: Props = $props();

  let addressInput = $derived(
    activeTab?.url && activeTab.url !== 'sylphid://newtab' ? activeTab.url : ''
  );
  let menuOpen = $state(false);
  let menuEl = $state<HTMLDivElement | null>(null);

  $effect(() => {
    if (menuOpen && menuEl) {
      animatePopoverEntrance(menuEl);
    }
  });

  function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    onNavigate(addressInput);
  }

  function selectPanel(panel: PanelKind) {
    menuOpen = false;
    onOpenPanel(activePanel === panel ? null : panel);
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && menuOpen) {
      menuOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<header class="nav-bar">
  <div class="nav-controls">
    <button
      type="button"
      class="nav-btn"
      disabled={!activeTab?.canGoBack}
      onclick={onBack}
      title="Back"
      aria-label="Back"
    >
      <ActionIcon motion="nudge-left" disabled={!activeTab?.canGoBack}>
        <ArrowLeft size={16} strokeWidth={1.75} />
      </ActionIcon>
    </button>
    <button
      type="button"
      class="nav-btn"
      disabled={!activeTab?.canGoForward}
      onclick={onForward}
      title="Forward"
      aria-label="Forward"
    >
      <ActionIcon motion="nudge-right" disabled={!activeTab?.canGoForward}>
        <ArrowRight size={16} strokeWidth={1.75} />
      </ActionIcon>
    </button>
    <button
      type="button"
      class="nav-btn"
      onclick={onReloadOrStop}
      title={activeTab?.loading ? 'Stop loading' : 'Reload'}
      aria-label={activeTab?.loading ? 'Stop loading' : 'Reload'}
    >
      {#if activeTab?.loading}
        <ActionIcon motion="pop"><X size={16} strokeWidth={1.75} /></ActionIcon>
      {:else}
        <ActionIcon motion="spin-once"><RotateCw size={15} strokeWidth={1.75} /></ActionIcon>
      {/if}
    </button>
    <button type="button" class="nav-btn" onclick={onGoHome} title="Home" aria-label="Home">
      <ActionIcon motion="pop"><Home size={15} strokeWidth={1.75} /></ActionIcon>
    </button>
  </div>

  <form class="address-form" onsubmit={handleSubmit}>
    <span class="engine-badge" title="Active search engine: {activeEngine.name}">
      <BrandLogo id={activeEngine.id} size={14} />
    </span>
    <input
      type="text"
      class="address-input"
      bind:value={addressInput}
      placeholder="Search with {activeEngine.name} or enter URL"
      aria-label="Address bar"
    />
    <kbd class="kbd-hint" aria-hidden="true">Ctrl L</kbd>
    <button
      type="button"
      class="star-btn"
      class:bookmarked={isBookmarked}
      onclick={onToggleBookmark}
      title={isBookmarked ? 'Remove bookmark' : 'Bookmark this page'}
      aria-label={isBookmarked ? 'Remove bookmark' : 'Bookmark this page'}
    >
      <ActionIcon motion="pop" triggerKey={isBookmarked}>
        <Star size={15} strokeWidth={1.75} fill={isBookmarked ? 'currentColor' : 'none'} />
      </ActionIcon>
    </button>
  </form>

  <div class="nav-trailing">
    <button
      type="button"
      class="nav-btn download-btn"
      class:selected={activePanel === 'downloads'}
      onclick={() => selectPanel('downloads')}
      title={hasActiveDownload ? 'Downloads (in progress)' : 'Downloads'}
      aria-label={hasActiveDownload ? 'Downloads (in progress)' : 'Downloads'}
    >
      <ActionIcon motion="download-drop" triggerKey={hasActiveDownload}>
        <Download size={15} strokeWidth={1.75} />
      </ActionIcon>
      {#if hasActiveDownload}
        <span class="active-dot" aria-hidden="true"></span>
      {/if}
    </button>

    <div class="menu-anchor">
      <button
        type="button"
        class="nav-btn"
        class:selected={menuOpen}
        onclick={(e) => {
          if (useNativeMenu && onOpenNativeMenu) {
            const rect = e.currentTarget.getBoundingClientRect();
            onOpenNativeMenu(Math.round(rect.right), Math.round(rect.bottom + 4));
          } else {
            menuOpen = !menuOpen;
          }
        }}
        title="Sylphid menu"
        aria-label="Sylphid menu"
        aria-expanded={menuOpen}
      >
        <ActionIcon motion="pop"><Menu size={16} strokeWidth={1.75} /></ActionIcon>
      </button>

      {#if menuOpen}
        <div bind:this={menuEl} class="browser-menu" role="menu" aria-label="Browser menu">
          <button type="button" role="menuitem" onclick={() => selectPanel('history')}>
            <ActionIcon motion="wiggle"><History size={15} strokeWidth={1.75} /></ActionIcon>
            <span>History</span>
          </button>
          <button type="button" role="menuitem" onclick={() => selectPanel('bookmarks')}>
            <ActionIcon motion="pop"><Bookmark size={15} strokeWidth={1.75} /></ActionIcon>
            <span>Bookmarks</span>
          </button>
          <button type="button" role="menuitem" onclick={() => selectPanel('downloads')}>
            <ActionIcon motion="download-drop">
              <Download size={15} strokeWidth={1.75} />
            </ActionIcon>
            <span>Downloads</span>
          </button>
          <div class="menu-divider" role="separator"></div>
          <button type="button" role="menuitem" onclick={() => selectPanel('settings')}>
            <ActionIcon motion="gear-turn"><Settings size={15} strokeWidth={1.75} /></ActionIcon>
            <span>Settings</span>
          </button>
          <button type="button" role="menuitem" onclick={() => selectPanel('about')}>
            <ActionIcon motion="pop"><Info size={15} strokeWidth={1.75} /></ActionIcon>
            <span>About Sylphid</span>
          </button>
        </div>
      {/if}
    </div>
  </div>
</header>

<style>
  .nav-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 5px 12px;
    background: var(--bg-surface);
    backdrop-filter: var(--surface-blur);
    border-bottom: 1px solid var(--border);
  }

  .nav-controls,
  .nav-trailing {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .nav-btn {
    position: relative;
    width: 34px;
    height: 34px;
    border-radius: 9999px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text);
    box-shadow: none;
    cursor: pointer;
    font-size: 13px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    -webkit-tap-highlight-color: transparent;
    transition:
      background-color 140ms var(--ease-out),
      border-color 140ms var(--ease-out),
      transform 120ms var(--ease-out);
  }

  :global([data-theme='neumorph']) .nav-btn {
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
  }

  @media (hover: hover) and (pointer: fine) {
    .nav-btn:hover:not(:disabled) {
      background: var(--bg-hover);
    }
  }

  .nav-btn.selected {
    border-color: var(--accent);
    background: var(--bg-active);
    box-shadow: var(--shadow-active);
  }

  .nav-btn:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 0;
  }

  .nav-btn:active:not(:disabled) {
    box-shadow: var(--shadow-active);
    transform: scale(0.95);
  }

  .nav-btn:disabled {
    opacity: 0.38;
    cursor: not-allowed;
  }

  .active-dot {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent-soft);
  }

  .address-form {
    display: flex;
    align-items: center;
    flex: 1;
    min-width: 180px;
    gap: 8px;
    background: var(--bg-chrome);
    border: 1px solid var(--border-control);
    box-shadow: var(--shadow-inset);
    border-radius: 9999px;
    padding: 5px 14px;
    transition: border-color 150ms var(--ease-out);
  }

  .kbd-hint {
    font-family: var(--font-ui);
    font-size: 12px;
    color: var(--muted);
    padding: 1px 6px;
    border-radius: 5px;
    border: 1px solid var(--border);
    background: var(--bg-chrome);
    white-space: nowrap;
  }

  @media (max-width: 720px) {
    .kbd-hint {
      display: none;
    }
  }

  .address-form:focus-within {
    border-color: var(--accent);
  }

  .address-form:has(input:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .engine-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 2px;
    flex-shrink: 0;
  }

  .address-input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    font-weight: 400;
    outline: none;
  }

  .address-input:focus-visible {
    outline: none;
  }

  .star-btn {
    border: 0;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    padding: 2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: color 140ms var(--ease-out);
  }

  .star-btn.bookmarked {
    color: var(--star-active);
  }

  .menu-anchor {
    position: relative;
  }

  .browser-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 40;
    min-width: 210px;
    background: var(--bg-elevated);
    backdrop-filter: var(--surface-blur);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    box-shadow: var(--shadow-elevated);
    overscroll-behavior: contain;
    transform-origin: top right;
  }

  .browser-menu button {
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    background: transparent;
    border: 0;
    color: var(--text);
    padding: 8px 10px;
    border-radius: var(--radius-control);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background-color 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .browser-menu button:hover {
      background: var(--bg-hover);
    }
  }

  .menu-divider {
    height: 1px;
    background: var(--border);
    margin: 4px 6px;
  }
</style>
