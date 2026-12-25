import { describe, expect, it } from 'vitest';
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
} from './browser';
import { BUILTIN_SEARCH_ENGINES, formatVersionBanner, resolveAddressInput } from './constants';
import { getBrandIcon } from './brands';

describe('Phase 1 UI Shell browser state', () => {
  it('opens, switches, closes, and restores closed tabs', () => {
    let state = createInitialState();
    const firstId = state.activeTabId;

    state = openTab(state, 'https://example.com');
    const secondId = state.activeTabId;
    expect(state.tabs).toHaveLength(2);
    expect(secondId).not.toBe(firstId);

    state = switchTab(state, firstId);
    expect(state.activeTabId).toBe(firstId);

    state = closeTab(state, secondId);
    expect(state.tabs).toHaveLength(1);
    expect(state.closedTabs).toHaveLength(1);
    expect(state.closedTabs[0].url).toBe('https://example.com');

    state = restoreClosedTab(state);
    expect(state.tabs).toHaveLength(2);
    expect(state.closedTabs).toHaveLength(0);
    expect(getActiveTab(state)?.url).toBe('https://example.com');
  });

  it('pins, mutes, and groups tabs', () => {
    let state = createInitialState();
    state = openTab(state, 'https://rust-lang.org');
    const secondId = state.activeTabId;

    state = togglePinTab(state, secondId);
    expect(state.tabs[0].id).toBe(secondId);
    expect(state.tabs[0].pinned).toBe(true);

    state = toggleMuteTab(state, secondId);
    expect(state.tabs[0].muted).toBe(true);

    state = createTabGroup(state, 'Work', secondId);
    expect(state.groups).toHaveLength(1);
    const groupId = state.groups[0].id;
    expect(state.tabs[0].groupId).toBe(groupId);

    state = toggleGroupCollapsed(state, groupId);
    expect(state.groups[0].collapsed).toBe(true);

    state = assignTabToGroup(state, secondId, null);
    expect(state.tabs[0].groupId).toBeNull();
  });

  it('navigates, records history, and supports back/forward/stop', () => {
    let state = createInitialState();
    state = navigateActiveTab(state, 'example.org');
    expect(getActiveTab(state)?.url).toBe('https://example.org');
    expect(state.history).toHaveLength(1);

    state = navigateActiveTab(state, 'sylphid://about');
    expect(state.activePanel).toBe('about');
    expect(getActiveTab(state)?.canGoBack).toBe(true);

    state = goBack(state);
    expect(getActiveTab(state)?.url).toBe('https://example.org');
    expect(getActiveTab(state)?.canGoForward).toBe(true);

    state = goForward(state);
    expect(getActiveTab(state)?.url).toBe('sylphid://about');

    state = navigateActiveTab(state, 'https://duckduckgo.com');
    expect(getActiveTab(state)?.loading).toBe(true);
    state = toggleReloadOrStop(state);
    expect(getActiveTab(state)?.loading).toBe(false);
  });

  it('resolves search queries and formats About version banner', () => {
    const ddg = BUILTIN_SEARCH_ENGINES.find((e) => e.id === 'duckduckgo')!;
    expect(resolveAddressInput('rust cef browser', ddg)).toBe(
      'https://duckduckgo.com/?q=rust%20cef%20browser'
    );
    expect(resolveAddressInput('localhost:3000', ddg)).toBe('http://localhost:3000');

    const state = createInitialState();
    expect(state.settings.firstRunComplete).toBe(false);
    expect(getActiveEngine(state).id).toBe('duckduckgo');

    expect(
      formatVersionBanner({
        sylphidVersion: '0.1.0',
        chromiumVersion: '158.0.7',
        cefVersion: '158.1.0+158.0.7',
        engineBackend: 'cef'
      })
    ).toBe('Sylphid 0.1.0 (Chromium 158.0.7) [0.1.0+cef.158.0.7]');
  });

  it('toggles bookmarks cleanly', () => {
    let state = createInitialState();
    const initialCount = state.bookmarks.length;
    state = toggleBookmark(state, 'https://svelte.dev', 'Svelte');
    expect(state.bookmarks).toHaveLength(initialCount + 1);
    state = toggleBookmark(state, 'https://svelte.dev', 'Svelte');
    expect(state.bookmarks).toHaveLength(initialCount);
  });

  it('resolves real company logos from simple-icons', () => {
    expect(getBrandIcon('duckduckgo')?.title).toBe('DuckDuckGo');
    expect(getBrandIcon('brave')?.title).toBe('Brave');
    expect(getBrandIcon('rust')?.title).toBe('Rust');
    expect(getBrandIcon('chromium')?.title).toBe('Google Chrome');
    expect(getBrandIcon('svelte')?.title).toBe('Svelte');
  });
});
