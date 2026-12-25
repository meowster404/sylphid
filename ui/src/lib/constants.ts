import type { SearchEngine, VersionInfo } from './types';

export const DEFAULT_VERSION_INFO: VersionInfo = {
  sylphidVersion: '0.1.0',
  chromiumVersion: '158.0.7',
  cefVersion: '158.1.0+158.0.7',
  engineBackend: 'cef'
};

export const BUILTIN_SEARCH_ENGINES: SearchEngine[] = [
  {
    id: 'google',
    name: 'Google',
    queryUrl: 'https://www.google.com/search?q=%s',
    description: 'Standard Google web search'
  },
  {
    id: 'bing',
    name: 'Microsoft Bing',
    queryUrl: 'https://www.bing.com/search?q=%s',
    description: 'Microsoft web search'
  },
  {
    id: 'yahoo',
    name: 'Yahoo!',
    queryUrl: 'https://search.yahoo.com/search?p=%s',
    description: 'Yahoo web search'
  },
  {
    id: 'duckduckgo',
    name: 'DuckDuckGo',
    queryUrl: 'https://duckduckgo.com/?q=%s',
    description: 'Private search without tracking'
  },
  {
    id: 'brave',
    name: 'Brave',
    queryUrl: 'https://search.brave.com/search?q=%s',
    description: 'Independent, ad-light search index'
  }
];

export const GROUP_COLORS = [
  'var(--group-1)',
  'var(--group-2)',
  'var(--group-3)',
  'var(--group-4)',
  'var(--group-5)'
] as const;

export function formatVersionBanner(info: VersionInfo): string {
  return `Sylphid ${info.sylphidVersion} (Chromium ${info.chromiumVersion}) [${info.sylphidVersion}+cef.${info.chromiumVersion}]`;
}

export function resolveAddressInput(raw: string, engine: SearchEngine): string {
  const trimmed = raw.trim();
  if (!trimmed) {
    return 'sylphid://newtab';
  }
  if (trimmed.startsWith('sylphid://') || trimmed === 'about:blank') {
    return trimmed;
  }
  if (/^[a-zA-Z][a-zA-Z0-9+.-]*:\/\//.test(trimmed)) {
    return trimmed;
  }
  if (!trimmed.includes(' ') && (trimmed.includes('.') || trimmed.startsWith('localhost'))) {
    return trimmed.startsWith('localhost') ? `http://${trimmed}` : `https://${trimmed}`;
  }
  return engine.queryUrl.replace('%s', encodeURIComponent(trimmed));
}

export function titleFromUrl(url: string): string {
  if (url === 'sylphid://newtab') return 'New Tab';
  if (url === 'sylphid://about') return 'About Sylphid';
  if (url === 'sylphid://settings') return 'Settings';
  if (url === 'sylphid://history') return 'History';
  if (url === 'sylphid://bookmarks') return 'Bookmarks';
  if (url === 'sylphid://downloads') return 'Downloads';
  try {
    const parsed = new URL(url);
    return parsed.hostname || url;
  } catch {
    return url;
  }
}
