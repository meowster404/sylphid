import {
  BUILTIN_SEARCH_ENGINES,
  GROUP_COLORS,
  resolveAddressInput,
  titleFromUrl
} from './constants';
import type { EngineBridge } from './bridge';
import type {
  BookmarkEntry,
  BrowserSettings,
  ClosedTabRecord,
  DownloadItem,
  HistoryEntry,
  PanelKind,
  SearchEngine,
  Tab,
  TabGroup
} from './types';

export interface BrowserState {
  tabs: Tab[];
  activeTabId: string;
  groups: TabGroup[];
  closedTabs: ClosedTabRecord[];
  history: HistoryEntry[];
  bookmarks: BookmarkEntry[];
  downloads: DownloadItem[];
  settings: BrowserSettings;
  activePanel: PanelKind;
  searchEngines: SearchEngine[];
}

let idCounter = 1;
function nextId(prefix: string): string {
  idCounter += 1;
  return `${prefix}-${idCounter}`;
}

export function createInitialState(): BrowserState {
  const initialTab: Tab = {
    id: 'tab-1',
    title: 'New Tab',
    url: 'sylphid://newtab',
    pinned: false,
    muted: false,
    loading: false,
    canGoBack: false,
    canGoForward: false,
    groupId: null,
    historyStack: ['sylphid://newtab'],
    historyIndex: 0
  };

  return {
    tabs: [initialTab],
    activeTabId: initialTab.id,
    groups: [],
    closedTabs: [],
    history: [],
    bookmarks: [
      {
        id: 'bm-1',
        title: 'Example Domain',
        url: 'https://example.com',
        folder: 'General',
        createdAt: Date.now()
      }
    ],
    downloads: [
      {
        id: 'dl-1',
        filename: 'sylphid-filter-bundle.json',
        url: 'https://example.com/sylphid-filter-bundle.json',
        receivedBytes: 245760,
        totalBytes: 245760,
        status: 'completed',
        startedAt: Date.now() - 60_000
      }
    ],
    settings: {
      searchEngineId: 'duckduckgo',
      firstRunComplete: false,
      homeUrl: 'sylphid://newtab',
      tabBarPosition: 'top',
      theme: 'midnight'
    },
    activePanel: null,
    searchEngines: [...BUILTIN_SEARCH_ENGINES]
  };
}

export function getActiveEngine(state: BrowserState): SearchEngine {
  return (
    state.searchEngines.find((e) => e.id === state.settings.searchEngineId) ??
    state.searchEngines[0]
  );
}

export function getActiveTab(state: BrowserState): Tab | undefined {
  return state.tabs.find((t) => t.id === state.activeTabId) ?? state.tabs[0];
}

function sortTabsPinnedFirst(tabs: Tab[]): Tab[] {
  const pinned = tabs.filter((t) => t.pinned);
  const unpinned = tabs.filter((t) => !t.pinned);
  return [...pinned, ...unpinned];
}

export function openTab(
  state: BrowserState,
  url = state.settings.homeUrl,
  bridge?: EngineBridge
): BrowserState {
  const id = nextId('tab');
  const tab: Tab = {
    id,
    title: titleFromUrl(url),
    url,
    pinned: false,
    muted: false,
    loading: !url.startsWith('sylphid://'),
    canGoBack: false,
    canGoForward: false,
    groupId: null,
    historyStack: [url],
    historyIndex: 0
  };
  bridge?.openTab(id, url);
  return {
    ...state,
    tabs: sortTabsPinnedFirst([...state.tabs, tab]),
    activeTabId: id,
    activePanel: panelFromInternalUrl(url)
  };
}

export function panelFromInternalUrl(url: string): PanelKind {
  switch (url) {
    case 'sylphid://history':
      return 'history';
    case 'sylphid://bookmarks':
      return 'bookmarks';
    case 'sylphid://downloads':
      return 'downloads';
    case 'sylphid://settings':
      return 'settings';
    case 'sylphid://about':
      return 'about';
    default:
      return null;
  }
}

export function switchTab(state: BrowserState, tabId: string, bridge?: EngineBridge): BrowserState {
  const target = state.tabs.find((t) => t.id === tabId);
  if (!target) return state;
  bridge?.switchTab?.(tabId);
  return {
    ...state,
    activeTabId: tabId,
    activePanel: panelFromInternalUrl(target.url)
  };
}

export function closeTab(state: BrowserState, tabId: string, bridge?: EngineBridge): BrowserState {
  const idx = state.tabs.findIndex((t) => t.id === tabId);
  if (idx === -1) return state;

  const closing = state.tabs[idx];
  bridge?.closeTab(tabId);

  const closedTabs: ClosedTabRecord[] = [
    {
      title: closing.title,
      url: closing.url,
      pinned: closing.pinned,
      groupId: closing.groupId,
      closedAt: Date.now()
    },
    ...state.closedTabs
  ].slice(0, 25);

  const remaining = state.tabs.filter((t) => t.id !== tabId);
  if (remaining.length === 0) {
    const fresh = openTab({ ...state, tabs: [], closedTabs }, state.settings.homeUrl, bridge);
    return fresh;
  }

  let nextActive = state.activeTabId;
  if (state.activeTabId === tabId) {
    const fallback = remaining[Math.min(idx, remaining.length - 1)];
    nextActive = fallback.id;
  }

  const nextTab = remaining.find((t) => t.id === nextActive);
  return {
    ...state,
    tabs: remaining,
    activeTabId: nextActive,
    closedTabs,
    activePanel: nextTab ? panelFromInternalUrl(nextTab.url) : null
  };
}

export function restoreClosedTab(state: BrowserState, bridge?: EngineBridge): BrowserState {
  if (state.closedTabs.length === 0) return state;
  const [latest, ...rest] = state.closedTabs;
  const id = nextId('tab');
  const restored: Tab = {
    id,
    title: latest.title,
    url: latest.url,
    pinned: latest.pinned,
    muted: false,
    loading: !latest.url.startsWith('sylphid://'),
    canGoBack: false,
    canGoForward: false,
    groupId: state.groups.some((g) => g.id === latest.groupId) ? latest.groupId : null,
    historyStack: [latest.url],
    historyIndex: 0
  };
  bridge?.openTab(id, restored.url);
  return {
    ...state,
    tabs: sortTabsPinnedFirst([...state.tabs, restored]),
    activeTabId: id,
    closedTabs: rest,
    activePanel: panelFromInternalUrl(restored.url)
  };
}

export function togglePinTab(state: BrowserState, tabId: string): BrowserState {
  const updated = state.tabs.map((t) => (t.id === tabId ? { ...t, pinned: !t.pinned } : t));
  return { ...state, tabs: sortTabsPinnedFirst(updated) };
}

export function toggleMuteTab(
  state: BrowserState,
  tabId: string,
  bridge?: EngineBridge
): BrowserState {
  const updated = state.tabs.map((t) => {
    if (t.id !== tabId) return t;
    const muted = !t.muted;
    bridge?.setMuted(tabId, muted);
    return { ...t, muted };
  });
  return { ...state, tabs: updated };
}

export function createTabGroup(state: BrowserState, name: string, tabId?: string): BrowserState {
  const id = nextId('grp');
  const color = GROUP_COLORS[state.groups.length % GROUP_COLORS.length];
  const group: TabGroup = { id, name: name.trim() || 'Group', color, collapsed: false };
  const tabs = tabId
    ? state.tabs.map((t) => (t.id === tabId ? { ...t, groupId: id } : t))
    : state.tabs;
  return {
    ...state,
    groups: [...state.groups, group],
    tabs
  };
}

export function assignTabToGroup(
  state: BrowserState,
  tabId: string,
  groupId: string | null
): BrowserState {
  return {
    ...state,
    tabs: state.tabs.map((t) => (t.id === tabId ? { ...t, groupId } : t))
  };
}

export function toggleGroupCollapsed(state: BrowserState, groupId: string): BrowserState {
  return {
    ...state,
    groups: state.groups.map((g) => (g.id === groupId ? { ...g, collapsed: !g.collapsed } : g))
  };
}

export function navigateActiveTab(
  state: BrowserState,
  rawInput: string,
  bridge?: EngineBridge
): BrowserState {
  const active = getActiveTab(state);
  if (!active) return state;

  const url = resolveAddressInput(rawInput, getActiveEngine(state));
  const title = titleFromUrl(url);
  const stack = [...active.historyStack.slice(0, active.historyIndex + 1), url];
  const index = stack.length - 1;

  bridge?.navigate(active.id, url);

  const tabs = state.tabs.map((t) =>
    t.id === active.id
      ? {
          ...t,
          url,
          title,
          loading: !url.startsWith('sylphid://'),
          historyStack: stack,
          historyIndex: index,
          canGoBack: index > 0,
          canGoForward: false
        }
      : t
  );

  const history: HistoryEntry[] =
    url.startsWith('sylphid://') || url === 'about:blank'
      ? state.history
      : [{ id: nextId('hist'), title, url, visitedAt: Date.now() }, ...state.history];

  return {
    ...state,
    tabs,
    history,
    activePanel: panelFromInternalUrl(url)
  };
}

export function goBack(state: BrowserState, bridge?: EngineBridge): BrowserState {
  const active = getActiveTab(state);
  if (!active || active.historyIndex <= 0) return state;

  const nextIndex = active.historyIndex - 1;
  const url = active.historyStack[nextIndex];
  bridge?.navigate(active.id, url);

  return {
    ...state,
    tabs: state.tabs.map((t) =>
      t.id === active.id
        ? {
            ...t,
            url,
            title: titleFromUrl(url),
            historyIndex: nextIndex,
            canGoBack: nextIndex > 0,
            canGoForward: true
          }
        : t
    ),
    activePanel: panelFromInternalUrl(url)
  };
}

export function goForward(state: BrowserState, bridge?: EngineBridge): BrowserState {
  const active = getActiveTab(state);
  if (!active || active.historyIndex >= active.historyStack.length - 1) return state;

  const nextIndex = active.historyIndex + 1;
  const url = active.historyStack[nextIndex];
  bridge?.navigate(active.id, url);

  return {
    ...state,
    tabs: state.tabs.map((t) =>
      t.id === active.id
        ? {
            ...t,
            url,
            title: titleFromUrl(url),
            historyIndex: nextIndex,
            canGoBack: true,
            canGoForward: nextIndex < t.historyStack.length - 1
          }
        : t
    ),
    activePanel: panelFromInternalUrl(url)
  };
}

export function toggleReloadOrStop(state: BrowserState, bridge?: EngineBridge): BrowserState {
  const active = getActiveTab(state);
  if (!active) return state;

  if (active.loading) {
    bridge?.stopLoading(active.id);
    return {
      ...state,
      tabs: state.tabs.map((t) => (t.id === active.id ? { ...t, loading: false } : t))
    };
  }

  bridge?.navigate(active.id, active.url);
  return {
    ...state,
    tabs: state.tabs.map((t) =>
      t.id === active.id ? { ...t, loading: !active.url.startsWith('sylphid://') } : t
    )
  };
}

export function toggleBookmark(state: BrowserState, url: string, title: string): BrowserState {
  const exists = state.bookmarks.some((b) => b.url === url);
  if (exists) {
    return {
      ...state,
      bookmarks: state.bookmarks.filter((b) => b.url !== url)
    };
  }
  return {
    ...state,
    bookmarks: [
      {
        id: nextId('bm'),
        title: title || titleFromUrl(url),
        url,
        folder: 'General',
        createdAt: Date.now()
      },
      ...state.bookmarks
    ]
  };
}
