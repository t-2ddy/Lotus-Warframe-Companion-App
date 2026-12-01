<script lang="ts">
  // The shared item popup frame (Foundry, Inventory): dimmed backdrop, card, header with the
  // item's picture, name, a subtitle line, an optional Wiki link and a close button.
  import type { Snippet } from "svelte";

  let {
    title,
    art,
    subtitle,
    onwiki,
    wikiTitle,
    onclose,
    children,
  }: {
    title: string;
    /** The picture left of the name, about 64×52. */
    art?: Snippet;
    subtitle?: Snippet;
    /** Shows the Wiki button. */
    onwiki?: () => void;
    wikiTitle?: string;
    onclose: () => void;
    children: Snippet;
  } = $props();

  const titleId = `dialog-title-${Math.random().toString(36).slice(2, 8)}`;

  let dialogEl = $state<HTMLElement>();

  /** Escape closes; Tab stays inside the popup (wrapping at either end) instead of reaching the
   *  page behind it. */
  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") return onclose();
    if (e.key !== "Tab" || !dialogEl) return;
    const items = [...dialogEl.querySelectorAll<HTMLElement>(
      'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea, [tabindex]:not([tabindex="-1"])',
    )].filter((el) => el.offsetParent !== null);
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    const inside = dialogEl.contains(document.activeElement);
    if (e.shiftKey && (document.activeElement === first || !inside)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && (document.activeElement === last || !inside)) {
      e.preventDefault();
      first.focus();
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="backdrop" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby={titleId} bind:this={dialogEl}>
    <header class="dialog-head">
      {#if art}<span class="dialog-art">{@render art()}</span>{/if}
      <div class="head-text">
        <h2 id={titleId}>{title}</h2>
        {#if subtitle}<p class="muted">{@render subtitle()}</p>{/if}
      </div>
      {#if onwiki}
        <button class="wiki" onclick={onwiki} title={wikiTitle}>
          Wiki
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M4.5 2.5h5v5M9.5 2.5 3 9" /></svg>
        </button>
      {/if}
      <!-- svelte-ignore a11y_autofocus -->
      <button class="close" onclick={onclose} aria-label="Close" autofocus>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
      </button>
    </header>

    {@render children()}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgba(0, 0, 0, 0.6);
  }

  /* Everything in the popup is drawn 15% larger for easier reading. The size caps divide by the
     same factor so the zoomed card still fits the window (24px margin each side). */
  .dialog {
    --scale: 1.15;
    zoom: var(--scale);
    width: min(680px, calc((100vw - 48px) / var(--scale)));
    max-height: calc((100vh - 48px) / var(--scale));
    overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    padding: 18px 20px;
    box-shadow: var(--shadow);
    animation: dialog-in 180ms cubic-bezier(0.23, 1, 0.32, 1);
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .dialog {
      animation: none;
    }
  }

  .dialog-head {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 6px;
  }

  .dialog-art {
    flex: none;
    display: grid;
    width: 64px;
    height: 52px;
  }

  .dialog-art > :global(img) {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .head-text {
    min-width: 0;
  }

  .dialog-head h2 {
    margin: 0;
    font-size: 18px;
  }

  .dialog-head p {
    margin: 2px 0 0;
    font-size: 13px;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .muted {
    color: var(--muted);
  }

  .wiki {
    margin-left: auto;
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 5px 8px;
    border: none;
    border-radius: 6px;
    background: none;
    font: inherit;
    font-size: 12px;
    color: var(--muted);
    cursor: pointer;
  }

  .wiki:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .wiki svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
  }

  .close {
    margin-left: auto;
    align-self: flex-start;
    width: 28px;
    height: 28px;
    flex: none;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }

  .wiki + .close {
    margin-left: 0;
  }

  .close:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .close svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
  }
</style>
