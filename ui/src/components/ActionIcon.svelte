<script lang="ts">
  import type { Snippet } from 'svelte';
  import { playIconOnce, type IconMotionKind } from '../lib/motion';

  interface Props {
    motion?: IconMotionKind;
    disabled?: boolean;
    animateOnHover?: boolean;
    triggerKey?: string | number | boolean;
    children: Snippet;
  }

  let {
    motion = 'pop',
    disabled = false,
    animateOnHover = true,
    triggerKey,
    children
  }: Props = $props();

  let wrapEl = $state<HTMLSpanElement | null>(null);
  let isPlaying = false;
  let lastTrigger: string | number | boolean | undefined = undefined;

  function canHover(): boolean {
    if (typeof window === 'undefined' || !window.matchMedia) return false;
    return window.matchMedia('(hover: hover) and (pointer: fine)').matches;
  }

  function runOnce() {
    if (disabled || isPlaying || !wrapEl) return;
    isPlaying = true;
    playIconOnce(wrapEl, motion, () => {
      isPlaying = false;
    });
  }

  function handleHover() {
    if (animateOnHover && canHover()) {
      runOnce();
    }
  }

  $effect(() => {
    if (triggerKey !== undefined && triggerKey !== lastTrigger) {
      const hadPrevious = lastTrigger !== undefined;
      lastTrigger = triggerKey;
      if (hadPrevious && triggerKey) {
        runOnce();
      }
    }
  });
</script>

<span
  bind:this={wrapEl}
  class="action-icon"
  role="presentation"
  onmouseenter={handleHover}
  onclick={runOnce}
>
  {@render children()}
</span>

<style>
  .action-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    will-change: transform;
  }
</style>
