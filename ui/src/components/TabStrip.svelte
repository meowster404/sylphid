<script lang="ts">
  import {
    Globe,
    Minus,
    MoreHorizontal,
    Pin,
    Plus,
    RotateCcw,
    Square,
    Volume2,
    VolumeX,
    X
  } from 'lucide-svelte';
  import type { ClosedTabRecord, Tab, TabBarPosition, TabGroup } from '../lib/types';
  import ActionIcon from './ActionIcon.svelte';

  interface Props {
    tabs: Tab[];
    activeTabId: string;
    groups: TabGroup[];
    closedTabs: ClosedTabRecord[];
    position: TabBarPosition;
    onSelect: (id: string) => void;
    onClose: (id: string) => void;
    onNewTab: () => void;
    onRestoreClosed: () => void;
    onTogglePin: (id: string) => void;
    onToggleMute: (id: string) => void;
    onCreateGroup: (name: string, tabId: string) => void;
    onAssignGroup: (tabId: string, groupId: string | null) => void;
    onToggleGroup: (groupId: string) => void;
    onMinimizeWindow?: () => void;
    onMaximizeWindow?: () => void;
    onCloseWindow?: () => void;
  }

  let {
    tabs,
    activeTabId,
    groups,
    closedTabs,
    position,
    onSelect,
    onClose,
    onNewTab,
    onRestoreClosed,
    onTogglePin,
    onToggleMute,
    onCreateGroup,
    onAssignGroup,
    onToggleGroup,
    onMinimizeWindow,
    onMaximizeWindow,
    onCloseWindow
  }: Props = $props();

  let menuTabId = $state<string | null>(null);
  let newGroupName = $state('');
  let isMaximized = $state(false);

  const isVertical = $derived(position === 'left' || position === 'right');

  function groupFor(tab: Tab): TabGroup | undefined {
    return tab.groupId ? groups.find((g) => g.id === tab.groupId) : undefined;
  }

  function handleGroupCreate(tabId: string) {
    const name = newGroupName.trim() || `Group ${groups.length + 1}`;
    onCreateGroup(name, tabId);
    newGroupName = '';
    menuTabId = null;
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && menuTabId) {
      menuTabId = null;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="tab-strip" class:vertical={isVertical} role="tablist" aria-label="Browser tabs">
  {#if groups.length > 0}
    <div class="group-pills">
      {#each groups as grp (grp.id)}
        <button
          type="button"
          class="group-pill"
          style="--grp-color: {grp.color}"
          onclick={() => onToggleGroup(grp.id)}
          title={grp.collapsed ? 'Expand group' : 'Collapse group'}
        >
          <span class="dot"></span>
          <span>{grp.name}</span>
          <span class="chevron">{grp.collapsed ? '▸' : '▾'}</span>
        </button>
      {/each}
    </div>
  {/if}

  <div class="tabs-list">
    {#each tabs as tab (tab.id)}
      {@const grp = groupFor(tab)}
      {#if !grp || !grp.collapsed || tab.id === activeTabId}
        <div
          class="tab-item"
          class:active={tab.id === activeTabId}
          class:pinned={tab.pinned}
          style={grp ? `--grp-color: ${grp.color}` : ''}
        >
          <button
            type="button"
            class="tab-main"
            role="tab"
            aria-selected={tab.id === activeTabId}
            onclick={() => onSelect(tab.id)}
            title={tab.url}
          >
            {#if grp}
              <span class="tab-group-bar" title={grp.name}></span>
            {/if}
            {#if tab.pinned}
              <span class="pin-badge" aria-label="Pinned">
                <Pin size={12} strokeWidth={2} />
              </span>
            {/if}
            {#if tab.loading}
              <span class="spinner" aria-label="Loading"></span>
            {:else if !tab.pinned}
              <span class="tab-favicon" aria-hidden="true">
                <Globe size={13} strokeWidth={1.75} />
              </span>
            {/if}
            <span class="tab-title">{tab.title}</span>
          </button>

          <div class="tab-actions">
            <button
              type="button"
              class="icon-btn hover-only"
              class:force-show={tab.muted}
              onclick={() => onToggleMute(tab.id)}
              title={tab.muted ? 'Unmute tab' : 'Mute tab'}
              aria-label={tab.muted ? 'Unmute tab' : 'Mute tab'}
            >
              <ActionIcon motion="pop" triggerKey={tab.muted}>
                {#if tab.muted}
                  <VolumeX size={13} strokeWidth={1.75} />
                {:else}
                  <Volume2 size={13} strokeWidth={1.75} />
                {/if}
              </ActionIcon>
            </button>
            <button
              type="button"
              class="icon-btn hover-only"
              onclick={() => (menuTabId = menuTabId === tab.id ? null : tab.id)}
              title="Tab options (pin / group)"
              aria-label="Tab options"
            >
              <MoreHorizontal size={13} strokeWidth={1.75} />
            </button>
            <button
              type="button"
              class="icon-btn close"
              onclick={() => onClose(tab.id)}
              title="Close tab"
              aria-label="Close tab"
            >
              <X size={13} strokeWidth={1.75} />
            </button>
          </div>

          {#if menuTabId === tab.id}
            <div class="tab-menu" role="menu">
              <button
                type="button"
                onclick={() => {
                  onTogglePin(tab.id);
                  menuTabId = null;
                }}
              >
                {tab.pinned ? 'Unpin tab' : 'Pin tab'}
              </button>
              {#if tab.groupId}
                <button
                  type="button"
                  onclick={() => {
                    onAssignGroup(tab.id, null);
                    menuTabId = null;
                  }}
                >
                  Remove from group
                </button>
              {/if}
              {#each groups as g (g.id)}
                {#if g.id !== tab.groupId}
                  <button
                    type="button"
                    onclick={() => {
                      onAssignGroup(tab.id, g.id);
                      menuTabId = null;
                    }}
                  >
                    Move to “{g.name}”
                  </button>
                {/if}
              {/each}
              <form
                class="new-group-form"
                onsubmit={(e) => {
                  e.preventDefault();
                  handleGroupCreate(tab.id);
                }}
              >
                <input
                  type="text"
                  bind:value={newGroupName}
                  placeholder="New group..."
                  aria-label="New group name"
                />
                <button type="submit">Add</button>
              </form>
            </div>
          {/if}
        </div>
      {/if}
    {/each}
  </div>

  <div class="strip-controls">
    <button type="button" class="strip-btn" onclick={onNewTab} title="New tab (Ctrl+T)">
      <ActionIcon motion="pop"><Plus size={14} strokeWidth={1.75} /></ActionIcon>
    </button>
    <button
      type="button"
      class="strip-btn"
      onclick={onRestoreClosed}
      disabled={closedTabs.length === 0}
      title="Restore closed tab (Ctrl+Shift+T)"
    >
      <ActionIcon motion="spin-once" disabled={closedTabs.length === 0}>
        <RotateCcw size={13} strokeWidth={1.75} />
      </ActionIcon>
    </button>
  </div>

  {#if position === 'top' && (onMinimizeWindow || onMaximizeWindow || onCloseWindow)}
    <div class="window-controls" aria-label="Window controls">
      <button
        type="button"
        class="win-btn"
        onclick={onMinimizeWindow}
        title="Minimize"
        aria-label="Minimize window"
      >
        <Minus size={14} strokeWidth={1.75} />
      </button>
      <button
        type="button"
        class="win-btn"
        onclick={() => {
          isMaximized = !isMaximized;
          onMaximizeWindow?.();
        }}
        title={isMaximized ? 'Restore' : 'Maximize'}
        aria-label={isMaximized ? 'Restore window' : 'Maximize window'}
      >
        {#if isMaximized}
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none" aria-hidden="true">
            <path
              d="M3.5 3.5V1.5H10.5V8.5H8.5M1.5 3.5H8.5V10.5H1.5V3.5Z"
              stroke="currentColor"
              stroke-width="1.25"
              stroke-linejoin="round"
            />
          </svg>
        {:else}
          <Square size={12} strokeWidth={1.75} />
        {/if}
      </button>
      <button
        type="button"
        class="win-btn close"
        onclick={onCloseWindow}
        title="Close"
        aria-label="Close window"
      >
        <X size={14} strokeWidth={1.75} />
      </button>
    </div>
  {/if}
</div>

<style>
  .tab-strip {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    padding: 3px 8px 0;
    background: var(--bg-chrome);
    backdrop-filter: var(--surface-blur);
    border-bottom: 0;
    min-height: 34px;
    user-select: none;
  }

  .tab-strip:not(.vertical) {
    -webkit-app-region: drag;
  }

  .tab-strip:not(.vertical) :is(.tab-item, .strip-btn, .win-btn, .group-pill, .tab-menu) {
    -webkit-app-region: no-drag;
  }

  .tab-strip.vertical {
    flex-direction: column;
    align-items: stretch;
    width: 230px;
    border-bottom: 0;
    border-right: 1px solid var(--border);
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .group-pills {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }

  .group-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    border-radius: 999px;
    border: 1px solid var(--grp-color, var(--accent));
    background: color-mix(in srgb, var(--grp-color, var(--accent)) 16%, transparent);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .group-pill .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--grp-color, var(--accent));
  }

  .tabs-list {
    display: flex;
    flex: 0 1 auto;
    gap: 4px;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    min-width: 0;
  }

  .strip-controls {
    display: flex;
    align-items: center;
    align-self: center;
    flex-shrink: 0;
    gap: 2px;
    padding-bottom: 4px;
  }

  .tabs-list::-webkit-scrollbar {
    display: none;
  }

  .tab-strip.vertical .tabs-list {
    flex-direction: column;
    overflow-x: visible;
  }

  .tab-item {
    position: relative;
    display: flex;
    align-items: center;
    flex: 1 1 160px;
    max-width: 220px;
    min-width: 56px;
    background: transparent;
    border: 1px solid transparent;
    border-bottom: 0;
    border-radius: 10px 10px 0 0;
    padding: 2px 6px;
    transition:
      background-color 140ms var(--ease-out),
      border-color 140ms var(--ease-out);
  }

  .tab-item:not(.active)::after {
    content: '';
    position: absolute;
    right: -3px;
    top: 24%;
    bottom: 24%;
    width: 1px;
    background: var(--border);
  }

  .tab-strip.vertical .tab-item {
    max-width: none;
    width: 100%;
    border-radius: var(--radius-tab);
  }

  .tab-item.pinned {
    min-width: 84px;
    max-width: 132px;
  }

  .tab-item.active {
    background: var(--bg-surface);
    border-color: transparent;
    padding-bottom: 3px;
    z-index: 2;
  }

  .tab-strip:not(.vertical) .tab-item.active::before,
  .tab-strip:not(.vertical) .tab-item.active::after {
    content: '';
    position: absolute;
    bottom: 0;
    width: 10px;
    height: 10px;
    pointer-events: none;
  }

  .tab-strip:not(.vertical) .tab-item.active::before {
    left: -10px;
    background: radial-gradient(circle at 0 0, transparent 10px, var(--bg-surface) 10.5px);
  }

  .tab-strip:not(.vertical) .tab-item.active::after {
    right: -10px;
    background: radial-gradient(circle at 100% 0, transparent 10px, var(--bg-surface) 10.5px);
  }

  .tab-favicon {
    display: inline-flex;
    color: var(--muted);
    flex-shrink: 0;
  }

  .icon-btn.hover-only:not(.force-show) {
    display: none;
  }

  .tab-item:hover .icon-btn.hover-only,
  .tab-item:focus-within .icon-btn.hover-only {
    display: inline-flex;
  }

  .window-controls {
    display: flex;
    align-items: center;
    align-self: center;
    flex-shrink: 0;
    gap: 2px;
    margin-left: auto;
    padding-left: 28px;
    padding-bottom: 4px;
  }

  .win-btn {
    width: 30px;
    height: 26px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition:
      background-color 120ms var(--ease-out),
      color 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .win-btn:hover {
      background: var(--bg-hover);
      color: var(--text);
    }

    .win-btn.close:hover {
      background: var(--danger);
      color: var(--text-on-accent);
    }
  }

  .tab-main {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
    background: transparent;
    border: 0;
    color: var(--text);
    padding: 5px 6px;
    cursor: pointer;
    text-align: left;
    font-size: 13px;
    font-weight: 500;
  }

  .pin-badge {
    display: inline-flex;
    color: var(--accent-soft);
    flex-shrink: 0;
  }

  .tab-group-bar {
    width: 3px;
    height: 14px;
    border-radius: 2px;
    background: var(--grp-color, var(--accent));
    flex-shrink: 0;
  }

  .tab-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .spinner {
    width: 10px;
    height: 10px;
    border: 2px solid var(--muted);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
    flex-shrink: 0;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
      opacity: 0.7;
    }
  }

  .tab-actions {
    display: flex;
    align-items: center;
    gap: 1px;
  }

  .icon-btn,
  .strip-btn {
    background: transparent;
    border: 0;
    color: var(--muted);
    border-radius: 6px;
    width: 24px;
    height: 24px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    font-size: 13px;
    transition:
      background-color 120ms var(--ease-out),
      color 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .icon-btn:hover,
    .strip-btn:hover:not(:disabled) {
      background: var(--bg-hover);
      color: var(--text);
    }
  }

  .strip-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .strip-controls {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .tab-menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 30;
    min-width: 190px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    box-shadow: var(--shadow-elevated);
    overscroll-behavior: contain;
  }

  .tab-menu button {
    text-align: left;
    background: transparent;
    border: 0;
    color: var(--text);
    padding: 6px 8px;
    border-radius: 6px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
  }

  @media (hover: hover) and (pointer: fine) {
    .tab-menu button:hover {
      background: var(--bg-hover);
    }
  }

  .new-group-form {
    display: flex;
    gap: 4px;
    margin-top: 2px;
  }

  .new-group-form input {
    flex: 1;
    min-width: 0;
    padding: 4px 6px;
    border-radius: 6px;
    border: 1px solid var(--border-control);
    background: var(--bg-surface);
    color: var(--text);
    font-size: 12px;
  }

  .new-group-form button {
    background: var(--accent);
    color: var(--accent-text);
    padding: 4px 8px;
  }
</style>
