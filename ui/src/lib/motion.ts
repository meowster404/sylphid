import { animate as animeAnimate, stagger } from 'animejs';
import { animate as motionAnimate } from 'motion';

export function prefersReducedMotion(): boolean {
  if (typeof window === 'undefined' || !window.matchMedia) return false;
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function animateModalEntrance(card: HTMLElement): void {
  if (prefersReducedMotion()) {
    motionAnimate(card, { opacity: [0, 1] }, { duration: 0.16 });
    return;
  }
  motionAnimate(
    card,
    { opacity: [0, 1], transform: ['scale(0.96) translateY(8px)', 'scale(1) translateY(0px)'] },
    { duration: 0.24, ease: [0.23, 1, 0.32, 1] }
  );
}

export function animatePopoverEntrance(el: HTMLElement): void {
  if (prefersReducedMotion()) {
    motionAnimate(el, { opacity: [0, 1] }, { duration: 0.12 });
    return;
  }
  motionAnimate(
    el,
    { opacity: [0, 1], transform: ['scale(0.96) translateY(-4px)', 'scale(1) translateY(0px)'] },
    { duration: 0.16, ease: [0.23, 1, 0.32, 1] }
  );
}

export function staggerEngineCards(container: HTMLElement): void {
  const cards = container.querySelectorAll('.engine-option');
  if (cards.length === 0) return;

  if (prefersReducedMotion()) {
    animeAnimate(cards, { opacity: [0, 1], duration: 150 });
    return;
  }

  animeAnimate(cards, {
    opacity: [0, 1],
    translateY: [8, 0],
    delay: stagger(35),
    duration: 240,
    ease: 'out(3)'
  });
}

export type IconMotionKind =
  | 'nudge-left'
  | 'nudge-right'
  | 'download-drop'
  | 'spin-once'
  | 'gear-turn'
  | 'pop'
  | 'wiggle'
  | 'bell-ring';

export function playIconOnce(
  el: HTMLElement | null,
  kind: IconMotionKind,
  onDone?: () => void
): void {
  if (!el || prefersReducedMotion()) {
    onDone?.();
    return;
  }

  const complete = () => onDone?.();

  switch (kind) {
    case 'nudge-left':
      animeAnimate(el, {
        translateX: [0, -3, 0],
        duration: 220,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'nudge-right':
      animeAnimate(el, {
        translateX: [0, 3, 0],
        duration: 220,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'download-drop':
      animeAnimate(el, {
        translateY: [0, 3, -1, 0],
        duration: 320,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'spin-once':
      animeAnimate(el, {
        rotate: [0, 360],
        duration: 380,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'gear-turn':
      animeAnimate(el, {
        rotate: [0, 90],
        duration: 280,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'pop':
      animeAnimate(el, {
        scale: [1, 1.2, 1],
        duration: 240,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'wiggle':
      animeAnimate(el, {
        rotate: [0, -12, 10, 0],
        duration: 280,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
    case 'bell-ring':
      animeAnimate(el, {
        rotate: [0, 14, -12, 8, 0],
        duration: 360,
        ease: 'out(3)',
        onComplete: complete
      });
      break;
  }
}
