<script lang="ts">
  import { onMount } from 'svelte';
  import { Bookmark, Download, History, Info, Settings } from 'lucide-svelte';
  import AboutPage from './components/AboutPage.svelte';
  import BookmarksPanel from './components/BookmarksPanel.svelte';
  import DownloadsPanel from './components/DownloadsPanel.svelte';
  import FirstRunPicker from './components/FirstRunPicker.svelte';
  import HistoryPanel from './components/HistoryPanel.svelte';
  import NavBar from './components/NavBar.svelte';
  import NewTabPage from './components/NewTabPage.svelte';
  import SettingsPanel from './components/SettingsPanel.svelte';
  import TabStrip from './components/TabStrip.svelte';
  import {
    clearPersistedHistory,
    createEngineBridge,
    deletePersistedBookmark,
    deletePersistedHistoryEntry,
    fetchBootstrap,
    isLiveBackend,
    persistBookmark,
    persistDownload,
    persistHistoryEntry,
    persistSettings,
    pollEngineEvents
  } from './lib/bridge';
  import {
    assignTabToGroup,
    closeTab,
    createInitialState,
    createTabGroup,
    getActiveEngine,
    getActiveTab,
    goBack,
    goForward,
    navigateActiveTab,
    openTab,
    restoreClosedTab,
    switchTab,
    toggleBookmark,
    toggleGroupCollapsed,
    toggleMuteTab,
    togglePinTab,
    toggleReloadOrStop
  } from './lib/browser';
  import type { BrowserSettings, PanelKind } from './lib/types';

  const bridge = createEngineBridge();
  const isMenuPopup =
    typeof window !== 'undefined' && window.location.search.includes('popup=menu');
  let versionInfo = $state(bridge.getVersionInfo());

  let browser = $state(createInitialState());

  const activeTab = $derived(getActiveTab(browser));
  const activeEngine = $derived(getActiveEngine(browser));
  const isBookmarked = $derived(
    activeTab ? browser.bookmarks.some((b) => b.url === activeTab.url) : false
  );
  const hasActiveDownload = $derived(browser.downloads.some((d) => d.status === 'in_progress'));
  const isWebPageActive = $derived(
    !browser.activePanel &&
      browser.settings.firstRunComplete &&
      activeTab != null &&
      !activeTab.url.startsWith('sylphid://')
  );

  $effect(() => {
    if (isMenuPopup) return;
    bridge.setChromeFullScreen?.(!isWebPageActive);
  });

  onMount(() => {
    if (!isLiveBackend()) return;

    void fetchBootstrap().then((data) => {
      if (!data) return;
      versionInfo = {
        sylphidVersion: data.versionInfo.sylphidVersion,
        chromiumVersion: data.versionInfo.chromiumVersion,
        cefVersion: data.versionInfo.cefVersion,
        engineBackend: data.versionInfo.engineBackend
      };
      browser = {
        ...browser,
        settings: data.settings,
        history: data.history,
        bookmarks: data.bookmarks,
        downloads: data.downloads
      };
    });

    if (isMenuPopup) return;

    const timer = window.setInterval(() => {
      void pollEngineEvents().then((events) => {
        if (events.length === 0) return;
        let nextTabs = browser.tabs;
        let nextHistory = browser.history;
        let nextPanel = browser.activePanel;
        for (const ev of events) {
          if (ev.type === 'openPanel') {
            nextPanel = ev.panel as PanelKind;
            continue;
          }
          nextTabs = nextTabs.map((t) => {
            if (t.id !== ev.tabId) return t;
            if (ev.type === 'addressChanged') {
              if (ev.url && ev.url !== t.url && !ev.url.startsWith('sylphid://')) {
                const entry = {
                  id: `hist-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
                  title: t.title || ev.url,
                  url: ev.url,
                  visitedAt: Date.now()
                };
                nextHistory = [entry, ...nextHistory];
                persistHistoryEntry(entry);
              }
              return { ...t, url: ev.url };
            }
            if (ev.type === 'titleChanged') {
              const title = ev.title || t.title;
              if (nextHistory[0] && nextHistory[0].url === t.url && title) {
                const updated = { ...nextHistory[0], title };
                nextHistory = [updated, ...nextHistory.slice(1)];
                persistHistoryEntry(updated);
              }
              return { ...t, title };
            }
            return {
              ...t,
              loading: ev.loading,
              cefCanGoBack: ev.canGoBack,
              cefCanGoForward: ev.canGoForward,
              canGoBack: ev.canGoBack || t.historyIndex > 0,
              canGoForward: ev.canGoForward || t.historyIndex < t.historyStack.length - 1
            };
          });
        }
        browser = { ...browser, tabs: nextTabs, history: nextHistory, activePanel: nextPanel };
      });
    }, 250);

    return () => window.clearInterval(timer);
  });

  function handleKeydown(e: KeyboardEvent) {
    if (!e.ctrlKey && !e.metaKey) return;
    const key = e.key.toLowerCase();
    if (key === 't' && e.shiftKey) {
      e.preventDefault();
      browser = restoreClosedTab(browser, bridge);
    } else if (key === 't') {
      e.preventDefault();
      browser = openTab(browser, browser.settings.homeUrl, bridge);
    } else if (key === 'w' && activeTab) {
      e.preventDefault();
      browser = closeTab(browser, activeTab.id, bridge);
    }
  }

  function handleOpenPanel(panel: PanelKind) {
    browser = { ...browser, activePanel: panel };
  }

  function handleConfirmPicker(engineId: string) {
    const nextSettings = {
      ...browser.settings,
      searchEngineId: engineId,
      firstRunComplete: true
    };
    browser = {
      ...browser,
      settings: nextSettings
    };
    persistSettings(nextSettings);
  }

  function handleUpdateSettings(patch: Partial<BrowserSettings>) {
    const nextSettings = { ...browser.settings, ...patch };
    browser = {
      ...browser,
      settings: nextSettings
    };
    persistSettings(nextSettings);
  }

  function handleNavigate(input: string) {
    const prevHistLen = browser.history.length;
    browser = navigateActiveTab(browser, input, bridge);
    if (browser.history.length > prevHistLen && browser.history[0]) {
      persistHistoryEntry(browser.history[0]);
    }
  }

  function handleToggleBookmark() {
    if (!activeTab) return;
    const wasBookmarked = browser.bookmarks.some((b) => b.url === activeTab.url);
    browser = toggleBookmark(browser, activeTab.url, activeTab.title);
    if (wasBookmarked) {
      deletePersistedBookmark(activeTab.url);
    } else if (browser.bookmarks[0]) {
      persistBookmark(browser.bookmarks[0]);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if isMenuPopup}
  <div class="browser-shell popup-menu-shell" data-theme={browser.settings.theme}>
    <div class="popup-menu" role="menu" aria-label="Browser menu">
      <button type="button" role="menuitem" onclick={() => bridge.openPanel?.('history')}>
        <History size={15} strokeWidth={1.75} />
        <span>History</span>
      </button>
      <button type="button" role="menuitem" onclick={() => bridge.openPanel?.('bookmarks')}>
        <Bookmark size={15} strokeWidth={1.75} />
        <span>Bookmarks</span>
      </button>
      <button type="button" role="menuitem" onclick={() => bridge.openPanel?.('downloads')}>
        <Download size={15} strokeWidth={1.75} />
        <span>Downloads</span>
      </button>
      <div class="popup-divider" role="separator"></div>
      <button type="button" role="menuitem" onclick={() => bridge.openPanel?.('settings')}>
        <Settings size={15} strokeWidth={1.75} />
        <span>Settings</span>
      </button>
      <button type="button" role="menuitem" onclick={() => bridge.openPanel?.('about')}>
        <Info size={15} strokeWidth={1.75} />
        <span>About Sylphid</span>
      </button>
    </div>
  </div>
{:else}
  <div
    class="browser-shell"
    class:chrome-only={isWebPageActive}
    data-theme={browser.settings.theme}
    data-tab-pos={browser.settings.tabBarPosition}
  >
    {#if browser.settings.tabBarPosition === 'top'}
      <TabStrip
        tabs={browser.tabs}
        activeTabId={browser.activeTabId}
        groups={browser.groups}
        closedTabs={browser.closedTabs}
        position={browser.settings.tabBarPosition}
        onSelect={(id) => (browser = switchTab(browser, id, bridge))}
        onClose={(id) => (browser = closeTab(browser, id, bridge))}
        onNewTab={() => (browser = openTab(browser, browser.settings.homeUrl, bridge))}
        onRestoreClosed={() => (browser = restoreClosedTab(browser, bridge))}
        onTogglePin={(id) => (browser = togglePinTab(browser, id))}
        onToggleMute={(id) => (browser = toggleMuteTab(browser, id, bridge))}
        onCreateGroup={(name, tabId) => (browser = createTabGroup(browser, name, tabId))}
        onAssignGroup={(tabId, groupId) => (browser = assignTabToGroup(browser, tabId, groupId))}
        onToggleGroup={(groupId) => (browser = toggleGroupCollapsed(browser, groupId))}
        onMinimizeWindow={() => bridge.minimizeWindow?.()}
        onMaximizeWindow={() => bridge.maximizeOrRestoreWindow?.()}
        onCloseWindow={() => bridge.closeWindow?.()}
      />
    {/if}

    <NavBar
      {activeTab}
      {activeEngine}
      {isBookmarked}
      {hasActiveDownload}
      activePanel={browser.activePanel}
      useNativeMenu={isWebPageActive && isLiveBackend()}
      onBack={() => (browser = goBack(browser, bridge))}
      onForward={() => (browser = goForward(browser, bridge))}
      onReloadOrStop={() => (browser = toggleReloadOrStop(browser, bridge))}
      onGoHome={() => handleNavigate(browser.settings.homeUrl)}
      onNavigate={handleNavigate}
      onToggleBookmark={handleToggleBookmark}
      onOpenPanel={handleOpenPanel}
      onOpenNativeMenu={(x, y) => bridge.showAppMenu?.(x, y)}
    />

    {#if !isWebPageActive}
      <div class="workspace-body" class:reverse={browser.settings.tabBarPosition === 'right'}>
        {#if browser.settings.tabBarPosition === 'left' || browser.settings.tabBarPosition === 'right'}
          <TabStrip
            tabs={browser.tabs}
            activeTabId={browser.activeTabId}
            groups={browser.groups}
            closedTabs={browser.closedTabs}
            position={browser.settings.tabBarPosition}
            onSelect={(id) => (browser = switchTab(browser, id, bridge))}
            onClose={(id) => (browser = closeTab(browser, id, bridge))}
            onNewTab={() => (browser = openTab(browser, browser.settings.homeUrl, bridge))}
            onRestoreClosed={() => (browser = restoreClosedTab(browser, bridge))}
            onTogglePin={(id) => (browser = togglePinTab(browser, id))}
            onToggleMute={(id) => (browser = toggleMuteTab(browser, id, bridge))}
            onCreateGroup={(name, tabId) => (browser = createTabGroup(browser, name, tabId))}
            onAssignGroup={(tabId, groupId) =>
              (browser = assignTabToGroup(browser, tabId, groupId))}
            onToggleGroup={(groupId) => (browser = toggleGroupCollapsed(browser, groupId))}
          />
        {/if}

        <main class="content-area">
          {#if browser.activePanel === 'history'}
            <HistoryPanel
              entries={browser.history}
              onOpenUrl={handleNavigate}
              onDeleteEntry={(id) => {
                browser = { ...browser, history: browser.history.filter((h) => h.id !== id) };
                deletePersistedHistoryEntry(id);
              }}
              onClearAll={() => {
                browser = { ...browser, history: [] };
                clearPersistedHistory();
              }}
            />
          {:else if browser.activePanel === 'bookmarks'}
            <BookmarksPanel
              bookmarks={browser.bookmarks}
              onOpenUrl={handleNavigate}
              onAddBookmark={(title, url, folder) => {
                const entry = {
                  id: `bm-${Date.now()}`,
                  title,
                  url,
                  folder,
                  createdAt: Date.now()
                };
                browser = {
                  ...browser,
                  bookmarks: [entry, ...browser.bookmarks]
                };
                persistBookmark(entry);
              }}
              onRemoveBookmark={(id) => {
                const removed = browser.bookmarks.find((b) => b.id === id);
                browser = { ...browser, bookmarks: browser.bookmarks.filter((b) => b.id !== id) };
                if (removed) {
                  deletePersistedBookmark(removed.url);
                }
              }}
            />
          {:else if browser.activePanel === 'downloads'}
            <DownloadsPanel
              downloads={browser.downloads}
              onTogglePause={(id) => {
                browser = {
                  ...browser,
                  downloads: browser.downloads.map((d) =>
                    d.id === id
                      ? { ...d, status: d.status === 'paused' ? 'in_progress' : 'paused' }
                      : d
                  )
                };
                const updated = browser.downloads.find((d) => d.id === id);
                if (updated) persistDownload(updated);
              }}
              onCancel={(id) => {
                browser = {
                  ...browser,
                  downloads: browser.downloads.map((d) =>
                    d.id === id ? { ...d, status: 'canceled' } : d
                  )
                };
                const updated = browser.downloads.find((d) => d.id === id);
                if (updated) persistDownload(updated);
              }}
              onClearCompleted={() =>
                (browser = {
                  ...browser,
                  downloads: browser.downloads.filter((d) => d.status !== 'completed')
                })}
            />
          {:else if browser.activePanel === 'settings'}
            <SettingsPanel
              settings={browser.settings}
              engines={browser.searchEngines}
              onUpdate={handleUpdateSettings}
              onReopenPicker={() => handleUpdateSettings({ firstRunComplete: false })}
            />
          {:else if browser.activePanel === 'about'}
            <AboutPage {versionInfo} />
          {:else}
            <NewTabPage
              {activeEngine}
              bookmarks={browser.bookmarks}
              history={browser.history}
              onNavigate={handleNavigate}
            />
          {/if}
        </main>
      </div>
    {/if}

    {#if browser.settings.tabBarPosition === 'bottom'}
      <TabStrip
        tabs={browser.tabs}
        activeTabId={browser.activeTabId}
        groups={browser.groups}
        closedTabs={browser.closedTabs}
        position={browser.settings.tabBarPosition}
        onSelect={(id) => (browser = switchTab(browser, id, bridge))}
        onClose={(id) => (browser = closeTab(browser, id, bridge))}
        onNewTab={() => (browser = openTab(browser, browser.settings.homeUrl, bridge))}
        onRestoreClosed={() => (browser = restoreClosedTab(browser, bridge))}
        onTogglePin={(id) => (browser = togglePinTab(browser, id))}
        onToggleMute={(id) => (browser = toggleMuteTab(browser, id, bridge))}
        onCreateGroup={(name, tabId) => (browser = createTabGroup(browser, name, tabId))}
        onAssignGroup={(tabId, groupId) => (browser = assignTabToGroup(browser, tabId, groupId))}
        onToggleGroup={(groupId) => (browser = toggleGroupCollapsed(browser, groupId))}
        onMinimizeWindow={() => bridge.minimizeWindow?.()}
        onMaximizeWindow={() => bridge.maximizeOrRestoreWindow?.()}
        onCloseWindow={() => bridge.closeWindow?.()}
      />
    {/if}

    {#if !browser.settings.firstRunComplete}
      <FirstRunPicker
        engines={browser.searchEngines}
        selectedId={browser.settings.searchEngineId}
        onConfirm={handleConfirmPicker}
      />
    {/if}
  </div>
{/if}

<style>
  :global(html, body, #app) {
    margin: 0;
    padding: 0;
    height: 100%;
  }

  .browser-shell {
    --ease-out: cubic-bezier(0.23, 1, 0.32, 1);

    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg);
    color: var(--text);
  }

  .browser-shell.chrome-only {
    height: 100%;
    background: var(--bg-surface);
    overflow: visible;
  }

  :global(body:has(.browser-shell.chrome-only)) {
    overflow: hidden;
  }

  .popup-menu-shell {
    height: 100%;
    background: var(--bg-elevated);
    overflow: hidden;
  }

  .popup-menu {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    height: 100%;
    box-sizing: border-box;
    border-radius: var(--radius-panel);
    border: 1px solid var(--border);
  }

  .popup-menu button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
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
    .popup-menu button:hover {
      background: var(--bg-hover);
    }
  }

  .popup-divider {
    height: 1px;
    background: var(--border);
    margin: 4px 6px;
  }

  .workspace-body {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .workspace-body.reverse {
    flex-direction: row-reverse;
  }

  .content-area {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 24px 20px;
    background-image: var(--canvas-glow);
  }

  :global(.panel-view) {
    max-width: 840px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  :global(.panel-header) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  :global(.panel-header h2) {
    margin: 0;
    font-size: 20px;
  }

  :global(.panel-actions) {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  :global(.browser-shell button:focus-visible),
  :global(.browser-shell input:focus-visible),
  :global(.browser-shell select:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  :global(.panel-view input),
  :global(.panel-view select) {
    padding: 7px 10px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-control);
    background: var(--bg-surface);
    box-shadow: var(--shadow-inset);
    color: var(--text);
    font-size: 13px;
  }

  :global(.inline-form) {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }

  :global(.inline-form input) {
    flex: 1;
    min-width: 140px;
  }

  :global(.item-list) {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-panel);
    border: 1px solid var(--border);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
    overflow: hidden;
  }

  :global(.item-row) {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
  }

  :global(.item-row:last-child) {
    border-bottom: 0;
  }

  :global(.item-link) {
    flex: 1;
    min-width: 0;
    text-align: left;
    background: transparent;
    border: 0;
    color: var(--text);
    cursor: pointer;
    padding: 0;
  }

  :global(.item-link.static) {
    cursor: default;
  }

  :global(.item-link strong) {
    display: block;
    font-size: 13px;
  }

  :global(.item-link span),
  :global(.meta) {
    display: block;
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  :global(.tag) {
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-active);
    color: var(--muted);
  }

  :global(.primary-btn),
  :global(.secondary-btn),
  :global(.danger-btn),
  :global(.remove-btn) {
    padding: 7px 12px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    cursor: pointer;
    font-size: 12px;
  }

  :global(.primary-btn) {
    background: var(--accent);
    color: var(--accent-text);
    box-shadow: var(--shadow-control);
    align-self: flex-start;
    transition: transform 120ms var(--ease-out);
  }

  :global(.primary-btn:active) {
    box-shadow: var(--shadow-active);
    transform: scale(0.98);
  }

  :global(.secondary-btn) {
    background: var(--bg-surface);
    border-color: var(--border-control);
    box-shadow: var(--shadow-control);
    color: var(--text);
  }

  :global(.danger-btn),
  :global(.remove-btn) {
    background: transparent;
    border-color: var(--border-control);
    color: var(--danger);
  }

  :global(.settings-grid) {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 14px;
  }

  :global(.setting-field) {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
  }

  :global(.about-hero) {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  :global(.about-hero h2) {
    margin: 0;
  }

  :global(.version-line) {
    margin: 4px 0 0;
    color: var(--accent-soft);
    font-family: monospace;
    font-size: 13px;
  }

  :global(.about-meta) {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
    margin: 0;
  }

  :global(.about-meta div) {
    padding: 10px 12px;
    border-radius: var(--radius-control);
    background: var(--bg-surface);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-control);
  }

  :global(.about-meta dt) {
    font-size: 12px;
    color: var(--muted);
  }

  :global(.about-meta dd) {
    margin: 4px 0 0;
    font-size: 14px;
    font-weight: 600;
  }

  :global(.empty) {
    color: var(--muted);
    font-size: 13px;
  }
</style>
