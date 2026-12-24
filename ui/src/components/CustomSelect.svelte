<script lang="ts">
  import { Check, ChevronDown } from 'lucide-svelte';
  import { animatePopoverEntrance } from '../lib/motion';

  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    value: string;
    options: Option[];
    ariaLabel: string;
    onChange: (value: string) => void;
  }

  let { value, options, ariaLabel, onChange }: Props = $props();
  let open = $state(false);
  let menuEl = $state<HTMLDivElement | null>(null);

  const selectedLabel = $derived(
    options.find((o) => o.value === value)?.label ?? options[0]?.label ?? ''
  );

  $effect(() => {
    if (open && menuEl) {
      animatePopoverEntrance(menuEl);
    }
  });

  function choose(val: string) {
    open = false;
    if (val !== value) {
      onChange(val);
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && open) {
      open = false;
    }
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="select-wrap">
  <button
    type="button"
    class="select-trigger"
    class:open
    aria-label={ariaLabel}
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <span>{selectedLabel}</span>
    <ChevronDown size={15} strokeWidth={1.75} />
  </button>

  {#if open}
    <div bind:this={menuEl} class="select-menu" role="listbox" aria-label={ariaLabel}>
      {#each options as opt (opt.value)}
        <button
          type="button"
          class="select-option"
          class:selected={opt.value === value}
          role="option"
          aria-selected={opt.value === value}
          onclick={() => choose(opt.value)}
        >
          <span>{opt.label}</span>
          {#if opt.value === value}
            <Check size={14} strokeWidth={2} />
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .select-wrap {
    position: relative;
    width: 100%;
  }

  .select-trigger {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 12px;
    border-radius: var(--radius-control);
    border: 1px solid var(--border-control);
    background: var(--bg-surface);
    box-shadow: var(--shadow-control);
    color: var(--text);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    text-align: left;
    transition:
      border-color 140ms var(--ease-out),
      background-color 140ms var(--ease-out);
  }

  .select-trigger.open {
    border-color: var(--accent);
    box-shadow: var(--shadow-active);
  }

  .select-menu {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    right: 0;
    z-index: 45;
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
    transform-origin: top center;
  }

  .select-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition: background-color 120ms var(--ease-out);
  }

  @media (hover: hover) and (pointer: fine) {
    .select-option:hover {
      background: var(--bg-hover);
    }
  }

  .select-option.selected {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent-soft);
  }
</style>
