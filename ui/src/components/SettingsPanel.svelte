<script lang="ts">
  import { Palette, Search } from 'lucide-svelte';
  import type { BrowserSettings, SearchEngine, TabBarPosition, ThemeMode } from '../lib/types';
  import CustomSelect from './CustomSelect.svelte';

  interface Props {
    settings: BrowserSettings;
    engines: SearchEngine[];
    onUpdate: (patch: Partial<BrowserSettings>) => void;
    onReopenPicker: () => void;
  }

  let { settings, engines, onUpdate, onReopenPicker }: Props = $props();
  let section = $state<'general' | 'appearance'>('general');

  const THEMES: { id: ThemeMode; label: string; desc: string }[] = [
    { id: 'midnight', label: 'Midnight', desc: 'Crisp dark slate & sharp 8px corners' },
    { id: 'daylight', label: 'Daylight', desc: 'High-contrast clean light mode' },
    { id: 'neumorph', label: 'Neumorph', desc: 'Soft extruded tactile surfaces & 14px pills' },
    { id: 'breeze', label: 'Breeze Glass', desc: 'Sylphid teal aurora frosted glass' }
  ];
</script>

<section class="panel-view settings-layout" aria-label="Settings">
  <aside class="settings-nav" aria-label="Settings sections">
    <h2>Settings</h2>
    <button
      type="button"
      class="nav-item"
      class:active={section === 'general'}
      onclick={() => (section = 'general')}
    >
      <Search size={14} strokeWidth={1.75} />
      <span>Search &amp; startup</span>
    </button>
    <button
      type="button"
      class="nav-item"
      class:active={section === 'appearance'}
      onclick={() => (section = 'appearance')}
    >
      <Palette size={14} strokeWidth={1.75} />
      <span>Appearance &amp; themes</span>
    </button>
  </aside>

  <div class="settings-body">
    {#if section === 'general'}
      <div class="panel-header">
        <h3>Search &amp; startup</h3>
        <button type="button" class="secondary-btn" onclick={onReopenPicker}>
          Open search engine picker
        </button>
      </div>

      <div class="settings-grid">
        <label class="setting-field">
          <span>Default search engine</span>
          <CustomSelect
            ariaLabel="Default search engine"
            value={settings.searchEngineId}
            options={engines.map((e) => ({ value: e.id, label: e.name }))}
            onChange={(val) => onUpdate({ searchEngineId: val })}
          />
        </label>

        <div class="setting-field">
          <span>Home page</span>
          <CustomSelect
            ariaLabel="Home page"
            value={settings.homeUrl === 'sylphid://newtab' ? 'newtab' : 'custom'}
            options={[
              { value: 'newtab', label: 'New Tab page' },
              { value: 'custom', label: 'Custom web address' }
            ]}
            onChange={(val) =>
              onUpdate({
                homeUrl:
                  val === 'newtab'
                    ? 'sylphid://newtab'
                    : settings.homeUrl === 'sylphid://newtab'
                      ? 'https://'
                      : settings.homeUrl
              })}
          />
          {#if settings.homeUrl !== 'sylphid://newtab'}
            <input
              type="text"
              placeholder="https://example.com"
              aria-label="Custom home web address"
              value={settings.homeUrl}
              onchange={(e) =>
                onUpdate({ homeUrl: e.currentTarget.value.trim() || 'sylphid://newtab' })}
            />
          {/if}
        </div>
      </div>
    {:else}
      <div class="panel-header">
        <h3>Appearance &amp; themes</h3>
      </div>

      <label class="setting-field">
        <span>Tab bar position</span>
        <CustomSelect
          ariaLabel="Tab bar position"
          value={settings.tabBarPosition}
          options={[
            { value: 'top', label: 'Top' },
            { value: 'left', label: 'Left' },
            { value: 'right', label: 'Right' },
            { value: 'bottom', label: 'Bottom' }
          ]}
          onChange={(val) => onUpdate({ tabBarPosition: val as TabBarPosition })}
        />
      </label>

      <div class="theme-section">
        <h4>Theme (colors &amp; surface style)</h4>
        <div class="theme-cards">
          {#each THEMES as t (t.id)}
            <button
              type="button"
              class="theme-card"
              class:active={settings.theme === t.id}
              onclick={() => onUpdate({ theme: t.id })}
            >
              <strong>{t.label}</strong>
              <span>{t.desc}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</section>

<style>
  .settings-layout {
    display: grid;
    grid-template-columns: 200px 1fr;
    gap: 20px;
    align-items: start;
  }

  @media (max-width: 680px) {
    .settings-layout {
      grid-template-columns: 1fr;
    }
  }

  .settings-nav {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .settings-nav h2 {
    margin: 0 0 8px;
    font-size: 20px;
    font-weight: 600;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 9px 12px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    transition:
      background-color 140ms var(--ease-out),
      color 140ms var(--ease-out);
  }

  .nav-item.active {
    background: var(--bg-surface);
    border-color: var(--border);
    box-shadow: var(--shadow-active);
    color: var(--text);
  }

  .settings-body {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .settings-body h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .theme-section h4 {
    margin: 4px 0 8px;
    font-size: 14px;
    font-weight: 600;
    color: var(--muted);
  }

  .theme-cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
  }

  .theme-card {
    text-align: left;
    padding: 12px;
    border-radius: var(--radius-panel);
    border: 1px solid var(--border);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
    color: var(--text);
    cursor: pointer;
    transition:
      border-color 140ms var(--ease-out),
      transform 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .theme-card:hover {
      border-color: var(--accent);
      transform: translateY(-1px);
    }
  }

  .theme-card.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--bg-surface));
    box-shadow: var(--shadow-active);
  }

  .theme-card strong {
    display: block;
    font-size: 13px;
    font-weight: 600;
  }

  .theme-card span {
    display: block;
    margin-top: 3px;
    font-size: 12px;
    color: var(--muted);
  }
</style>
