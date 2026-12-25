export type TabBarPosition = 'top' | 'left' | 'right' | 'bottom';
export type ThemeMode = 'midnight' | 'daylight' | 'neumorph' | 'breeze';

export interface TabGroup {
  id: string;
  name: string;
  color: string;
  collapsed: boolean;
}

export interface Tab {
  id: string;
  title: string;
  url: string;
  pinned: boolean;
  muted: boolean;
  loading: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
  cefCanGoBack?: boolean;
  cefCanGoForward?: boolean;
  groupId: string | null;
  historyStack: string[];
  historyIndex: number;
}

export interface ClosedTabRecord {
  title: string;
  url: string;
  pinned: boolean;
  groupId: string | null;
  closedAt: number;
}

export interface SearchEngine {
  id: string;
  name: string;
  queryUrl: string;
  description: string;
}

export interface HistoryEntry {
  id: string;
  title: string;
  url: string;
  visitedAt: number;
}

export interface BookmarkEntry {
  id: string;
  title: string;
  url: string;
  folder: string;
  createdAt: number;
}

export type DownloadStatus = 'in_progress' | 'paused' | 'completed' | 'canceled';

export interface DownloadItem {
  id: string;
  filename: string;
  url: string;
  receivedBytes: number;
  totalBytes: number;
  status: DownloadStatus;
  startedAt: number;
}

export type PanelKind = 'history' | 'bookmarks' | 'downloads' | 'settings' | 'about' | null;

export interface BrowserSettings {
  searchEngineId: string;
  firstRunComplete: boolean;
  homeUrl: string;
  tabBarPosition: TabBarPosition;
  theme: ThemeMode;
}

export interface VersionInfo {
  sylphidVersion: string;
  chromiumVersion: string;
  cefVersion: string;
  engineBackend: string;
}
