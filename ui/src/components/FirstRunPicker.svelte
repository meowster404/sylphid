<script lang="ts">
  import { Check } from 'lucide-svelte';
  import { onMount } from 'svelte';
  import { animateModalEntrance, staggerEngineCards } from '../lib/motion';
  import type { SearchEngine } from '../lib/types';
  import BrandLogo from './BrandLogo.svelte';

  interface Props {
    engines: SearchEngine[];
    selectedId: string;
    onConfirm: (engineId: string) => void;
  }

  let { engines, selectedId, onConfirm }: Props = $props();
  let choice = $derived(selectedId);
  let cardEl = $state<HTMLDivElement | null>(null);

  onMount(() => {
    if (cardEl) {
      animateModalEntrance(cardEl);
      staggerEngineCards(cardEl);
    }
  });
</script>

<div class="picker-backdrop" role="dialog" aria-modal="true" aria-labelledby="picker-title">
  <div bind:this={cardEl} class="picker-card">
    <div class="picker-head">
      <img src="/favicon.svg" alt="Sylphid Logo" width="40" height="40" />
      <div>
        <h2 id="picker-title">Choose your default search engine</h2>
        <p>Private by default. Switch anytime in Settings.</p>
      </div>
    </div>

    <div class="engine-grid">
      {#each engines as engine (engine.id)}
        {@const isSelected = choice === engine.id}
        <label class="engine-option" class:selected={isSelected}>
          <input
            type="radio"
            class="sr-radio"
            name="search-engine"
            value={engine.id}
            bind:group={choice}
          />
          <span class="logo-badge">
            <BrandLogo id={engine.id} size={20} />
          </span>
          <div class="engine-copy">
            <strong>{engine.name}</strong>
            <span>{engine.description}</span>
          </div>
          <span class="check-slot" class:visible={isSelected} aria-hidden="true">
            <Check size={14} strokeWidth={2.25} />
          </span>
        </label>
      {/each}
    </div>

    <div class="picker-actions">
      <button type="button" class="confirm-btn" onclick={() => onConfirm(choice)}>
        Start browsing
      </button>
    </div>
  </div>
</div>

<style>
  .picker-backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--backdrop);
    backdrop-filter: blur(6px);
    padding: 16px;
    overscroll-behavior: contain;
  }

  .picker-card {
    width: 100%;
    max-width: 560px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-panel);
    padding: 22px;
    box-shadow: var(--shadow-elevated);
  }

  .picker-head {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 18px;
  }

  .picker-head h2 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
  }

  .picker-head p {
    margin: 3px 0 0;
    color: var(--muted);
    font-size: 13px;
  }

  .engine-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  @media (max-width: 520px) {
    .engine-grid {
      grid-template-columns: 1fr;
    }
  }

  .engine-option {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
    cursor: pointer;
    transition:
      border-color 160ms var(--ease-out),
      background-color 160ms var(--ease-out),
      transform 140ms var(--ease-out);
  }

  .sr-radio {
    position: absolute;
    opacity: 0;
    width: 1px;
    height: 1px;
    margin: 0;
  }

  .engine-option:has(.sr-radio:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  @media (hover: hover) and (pointer: fine) {
    .engine-option:hover {
      border-color: var(--accent);
      transform: translateY(-1px);
    }
  }

  .engine-option.selected {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, var(--bg-surface));
    box-shadow: var(--shadow-active);
  }

  .logo-badge {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-control);
    background: transparent;
    border: 0;
    box-shadow: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  :global([data-theme='neumorph']) .logo-badge {
    background: var(--bg-chrome);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-inset);
  }

  .engine-copy {
    flex: 1;
    min-width: 0;
  }

  .engine-copy strong {
    display: block;
    font-size: 14px;
    font-weight: 600;
  }

  .engine-copy span {
    display: block;
    font-size: 12px;
    color: var(--muted);
    margin-top: 2px;
    line-height: 1.35;
  }

  .check-slot {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transform: scale(0.85);
    flex-shrink: 0;
    transition:
      opacity 140ms var(--ease-out),
      transform 140ms var(--ease-out);
  }

  .check-slot.visible {
    opacity: 1;
    transform: scale(1);
  }

  .picker-actions {
    margin-top: 18px;
    display: flex;
    justify-content: flex-end;
  }

  .confirm-btn {
    padding: 9px 18px;
    border-radius: var(--radius-control);
    border: 1px solid transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition:
      opacity 140ms var(--ease-out),
      transform 120ms var(--ease-out);
  }

  .confirm-btn:active {
    transform: scale(0.98);
  }

  @media (prefers-reduced-motion: reduce) {
    .engine-option,
    .check-slot,
    .confirm-btn {
      transition: opacity 150ms linear;
    }
  }
</style>
