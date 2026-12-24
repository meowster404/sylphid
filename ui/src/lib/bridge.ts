import type {
  BookmarkEntry,
  BrowserSettings,
  DownloadItem,
  HistoryEntry,
  VersionInfo
} from './types';
import { DEFAULT_VERSION_INFO } from './constants';

export interface EngineBridge {
  openTab(tabId: string, url: string): void;
  navigate(tabId: string, url: string): void;
  switchTab?(tabId: string): void;
  closeTab(tabId: string): void;
  goBack?(tabId: string): void;
  goForward?(tabId: string): void;
  reload?(tabId: string): void;
  stopLoading(tabId: string): void;
  setMuted(tabId: string, muted: boolean): void;
  setChromeFullScreen?(full: boolean): void;
  getVersionInfo(): VersionInfo;
}

export type EngineEventPayload =
  | { type: 'addressChanged'; tabId: string; url: string }
  | { type: 'titleChanged'; tabId: string; title: string }
  | {
      type: 'loadingStateChanged';
      tabId: string;
      loading: boolean;
      canGoBack: boolean;
      canGoForward: boolean;
    };

export interface BootstrapResponse {
  settings: BrowserSettings;
  history: HistoryEntry[];
  bookmarks: BookmarkEntry[];
  downloads: DownloadItem[];
  versionInfo: VersionInfo & { channel?: string };
}

declare global {
  interface Window {
    __SYLPHID_IPC__?: Partial<EngineBridge>;
  }
}

export function isLiveBackend(): boolean {
  if (typeof window === 'undefined' || typeof fetch !== 'function') return false;
  if ((import.meta as { env?: { VITEST?: string | boolean } }).env?.VITEST) return false;
  return window.location.protocol === 'http:' || window.location.protocol === 'https:';
}

function postIpc(payload: Record<string, unknown>): void {
  if (!isLiveBackend()) return;
  void fetch('/api/ipc', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  }).catch(() => {});
}

export async function fetchBootstrap(): Promise<BootstrapResponse | null> {
  if (!isLiveBackend()) return null;
  try {
    const res = await fetch('/api/bootstrap', { cache: 'no-store' });
    if (!res.ok) return null;
    return (await res.json()) as BootstrapResponse;
  } catch {
    return null;
  }
}

export async function pollEngineEvents(): Promise<EngineEventPayload[]> {
  if (!isLiveBackend()) return [];
  try {
    const res = await fetch('/api/events', { cache: 'no-store' });
    if (!res.ok) return [];
    return (await res.json()) as EngineEventPayload[];
  } catch {
    return [];
  }
}

export function persistSettings(settings: BrowserSettings): void {
  if (!isLiveBackend()) return;
  void fetch('/api/storage/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(settings)
  }).catch(() => {});
}

export function persistHistoryEntry(entry: HistoryEntry): void {
  if (!isLiveBackend()) return;
  void fetch('/api/storage/history', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      id: entry.id,
      title: entry.title,
      url: entry.url,
      visited_at: entry.visitedAt
    })
  }).catch(() => {});
}

export function clearPersistedHistory(): void {
  if (!isLiveBackend()) return;
  void fetch('/api/storage/history', { method: 'DELETE' }).catch(() => {});
}

export function persistBookmark(bookmark: BookmarkEntry): void {
  if (!isLiveBackend()) return;
  void fetch('/api/storage/bookmarks', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      id: bookmark.id,
      title: bookmark.title,
      url: bookmark.url,
      folder: bookmark.folder,
      created_at: bookmark.createdAt
    })
  }).catch(() => {});
}

export function deletePersistedBookmark(url: string): void {
  if (!isLiveBackend()) return;
  void fetch('/api/storage/bookmarks', {
    method: 'DELETE',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ url })
  }).catch(() => {});
}

export function createEngineBridge(): EngineBridge {
  const ipc = typeof window !== 'undefined' ? window.__SYLPHID_IPC__ : undefined;

  return {
    openTab(tabId: string, url: string) {
      ipc?.openTab?.(tabId, url);
      postIpc({ action: 'openTab', tabId, url });
    },
    navigate(tabId: string, url: string) {
      ipc?.navigate?.(tabId, url);
      postIpc({ action: 'navigate', tabId, url });
    },
    switchTab(tabId: string) {
      ipc?.switchTab?.(tabId);
      postIpc({ action: 'switchTab', tabId });
    },
    closeTab(tabId: string) {
      ipc?.closeTab?.(tabId);
      postIpc({ action: 'closeTab', tabId });
    },
    goBack(tabId: string) {
      ipc?.goBack?.(tabId);
      postIpc({ action: 'goBack', tabId });
    },
    goForward(tabId: string) {
      ipc?.goForward?.(tabId);
      postIpc({ action: 'goForward', tabId });
    },
    reload(tabId: string) {
      ipc?.reload?.(tabId);
      postIpc({ action: 'reload', tabId });
    },
    stopLoading(tabId: string) {
      ipc?.stopLoading?.(tabId);
      postIpc({ action: 'stopLoading', tabId });
    },
    setMuted(tabId: string, muted: boolean) {
      ipc?.setMuted?.(tabId, muted);
      postIpc({ action: 'setMuted', tabId, muted });
    },
    setChromeFullScreen(full: boolean) {
      ipc?.setChromeFullScreen?.(full);
      postIpc({ action: 'setChromeFullScreen', full });
    },
    getVersionInfo(): VersionInfo {
      return ipc?.getVersionInfo?.() ?? DEFAULT_VERSION_INFO;
    }
  };
}
