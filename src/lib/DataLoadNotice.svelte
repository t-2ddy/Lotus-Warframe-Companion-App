<script lang="ts">
  let { label, stale, loading, retry }: { label: string; stale: boolean; loading: boolean; retry: () => void } = $props();
</script>

<div class="notice">
  <p role="status">
    {#if loading}Retrying…
    {:else if stale}Couldn't refresh {label}. Showing the last loaded data.
    {:else}Couldn't load {label}.
    {/if}
  </p>
  <button type="button" onclick={retry} disabled={loading}>Retry</button>
</div>

<style>
  .notice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
    padding: 8px 12px;
    margin: 0 0 12px;
    border: 1px solid var(--line);
    border-radius: 6px;
    font-size: 13px;
  }

  p { margin: 0; }

  button {
    background: transparent;
    border: 1px solid var(--line);
    border-radius: 4px;
    color: inherit;
    cursor: pointer;
    font: inherit;
    padding: 4px 8px;
  }

  button:disabled { cursor: default; opacity: .6; }
</style>
