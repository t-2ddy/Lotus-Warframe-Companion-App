<script module lang="ts">
  export type DailyLimitObservation = {
    capturedAt: number;
    rows: { label: string; remaining: number; maximum: number | null }[];
  };
</script>

<script lang="ts">
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import { dateTime } from "$lib/format";

  let { observation, resetAt }: { observation: DailyLimitObservation | null; resetAt: number } = $props();

  const numbers = new Intl.NumberFormat();
  const stale = $derived(observation != null && observation.capturedAt < resetAt);
  const rows = $derived(observation?.rows ?? []);
  const capped = $derived(rows.filter((row) => row.remaining === 0).length);
</script>

<details>
  <summary>
    <ChevronRight size={16} aria-hidden="true" />
    <span>Daily limits</span>
    <span class="muted status">
      {#if stale}Awaiting refresh
      {:else if rows.length}{capped}/{rows.length} capped
      {:else}Unavailable
      {/if}
    </span>
  </summary>
  <div class="body">
    {#if stale}
      <p class="muted">Log in or finish a mission to refresh today’s limits.</p>
    {:else if rows.length}
      <p class="meta muted">
        <span>Remaining today</span>
        {#if observation}
          <time datetime={new Date(observation.capturedAt).toISOString()} title="Last inventory capture">
            {dateTime(observation.capturedAt)}
          </time>
        {/if}
      </p>
      <dl>
        {#each rows as row (row.label)}
          <div class="row">
            <dt>{row.label}</dt>
            <dd class:capped={row.remaining === 0}>
              {numbers.format(row.remaining)}{#if row.maximum != null}<span class="muted">{" / "}{numbers.format(row.maximum)}</span>{/if}
            </dd>
          </div>
        {/each}
      </dl>
    {:else if observation}
      <p class="muted">The last inventory capture didn’t include daily limits.</p>
    {:else}
      <p class="muted">Log in or finish a mission to capture your daily limits.</p>
    {/if}
  </div>
</details>

<style>
  details {
    border-top: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
  }

  summary {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 4px 16px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    list-style: none;
  }

  summary::-webkit-details-marker { display: none; }
  summary:hover { background: var(--surface-2); }
  summary:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
  summary :global(svg) { color: var(--muted); }
  details[open] summary :global(svg) { transform: rotate(90deg); }

  .status {
    font-size: 12px;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }

  .body {
    padding: 0 16px 12px 40px;
    font-size: 13px;
  }

  p { margin: 0; }

  .meta {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 12px;
    margin-bottom: 4px;
    font-size: 12px;
  }

  dl { margin: 0; }

  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    padding: 4px 0;
    border-bottom: 1px solid var(--line);
  }

  .row:last-child { border-bottom: 0; }

  dd {
    margin: 0;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  dd.capped { color: var(--accent); }
</style>
