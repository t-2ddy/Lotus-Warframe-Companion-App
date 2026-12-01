<script lang="ts">
  // Build Plans side panel (Inventory page): search any craftable item, keep a list of planned
  // blueprints, and see the resources they need combined against what you own.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import { onMount } from "svelte";
  import { hideOnError, imageUrl } from "$lib/format";
  import { addPlans, plans, removePlan, setPlansOpen, useAccount } from "$lib/buildPlans.svelte";

  type Material = { path: string | null; name: string; image: string | null; needed: number; owned: number | null };
  type Blueprint = { path: string; name: string; image: string | null; owned: number; credits: number | null; ingredients: Material[] | null };
  type Data = { account: string | null; blueprints: Blueprint[]; credits: number | null };
  const number = new Intl.NumberFormat();

  let data = $state<Data | null>(null);
  let failed = $state(false);
  let request = 0;

  let query = $state("");
  let results = $state<Blueprint[]>([]);
  let searching = $state(false);
  let searchRequest = 0;
  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  async function load() {
    const id = ++request;
    try {
      let next = await invoke<Data>("get_build_plans", { savedAccount: plans.account, saved: plans.paths });
      if (id !== request) return;
      if (next.account !== plans.account) {
        // First load, or another account was captured: switch to its saved plans.
        useAccount(next.account);
        next = await invoke<Data>("get_build_plans", { savedAccount: plans.account, saved: plans.paths });
        if (id !== request) return;
      }
      data = next;
      failed = false;
    } catch {
      if (id === request) failed = true;
    }
  }

  // Reload whenever the saved list changes (the panel's own edits or the Inventory "+").
  $effect(() => {
    void plans.paths.length;
    void plans.paths.join("|");
    void load();
  });

  function onSearch() {
    clearTimeout(searchTimer);
    const q = query.trim();
    if (!q) {
      results = [];
      searching = false;
      return;
    }
    searching = true;
    searchTimer = setTimeout(async () => {
      const id = ++searchRequest;
      try {
        const found = await invoke<Blueprint[]>("search_craftables", { query: q });
        if (id === searchRequest) results = found;
      } catch {
        if (id === searchRequest) results = [];
      } finally {
        if (id === searchRequest) searching = false;
      }
    }, 150);
  }

  function add(bp: Blueprint) {
    if (!plans.account) return;
    addPlans(plans.account, [bp.path]);
  }

  const selected = $derived(
    plans.paths.map(
      (path): Blueprint =>
        data?.blueprints.find((bp) => bp.path === path) ?? {
          path,
          name: path.split("/").at(-1) || path,
          image: null,
          owned: 0,
          credits: null,
          ingredients: null,
        },
    ),
  );

  const shopping = $derived.by(() => {
    const rows = new Map<string, Material>();
    let credits = 0;
    let unknownCosts = false;
    for (const blueprint of selected) {
      if (blueprint.credits === null) unknownCosts = true;
      else credits += blueprint.credits;
      for (const [position, material] of (blueprint.ingredients ?? []).entries()) {
        const key = material.path ?? `${blueprint.path}#${position}`;
        const row = rows.get(key);
        if (row) row.needed += material.needed;
        else rows.set(key, { ...material });
      }
    }
    if (credits > 0)
      rows.set("credits", { path: null, name: "Credits", image: "/icons/credits.png", needed: credits, owned: data?.credits ?? null });
    const order = (item: Material) => (item.owned === null ? 1 : item.owned < item.needed ? 0 : 2);
    const items = [...rows.entries()].sort(([, a], [, b]) => order(a) - order(b) || a.name.localeCompare(b.name));
    return {
      items,
      covered: items.filter(([, item]) => item.owned !== null && item.owned >= item.needed).length,
      unknownCosts,
    };
  });

  onMount(() => {
    const off = listen("inventory-updated", load);
    return () => {
      ++request;
      ++searchRequest;
      clearTimeout(searchTimer);
      void off.then((stop) => stop());
    };
  });
</script>

<aside class="panel" aria-labelledby="build-plans-title">
  <header class="panel-head">
    <h2 id="build-plans-title">Build Plans</h2>
    <button class="icon" type="button" onclick={() => setPlansOpen(false)} aria-label="Close Build Plans" title="Close">
      <X size={16} />
    </button>
  </header>

  {#if failed}
    <p class="note" role="status">
      {data ? "Couldn’t refresh. These counts are from the last load." : "Couldn’t load your inventory."}
      <button type="button" onclick={load}>Retry</button>
    </p>
  {/if}

  {#if data && !data.account}
    <p class="note">Capture your inventory to start planning.</p>
  {:else}
    <div class="search">
      <input
        type="search"
        placeholder="Search craftable items"
        aria-label="Search craftable items"
        bind:value={query}
        oninput={onSearch}
      />
      {#if query.trim()}
        <ul class="results" aria-label="Search results">
          {#each results as bp (bp.path)}
            {@const added = plans.paths.includes(bp.path)}
            <li>
              <img class="art" src={bp.image ? imageUrl(bp.image) : "/icons/foundry.png"} alt="" onerror={hideOnError} />
              <span class="name">
                {bp.name}
                {#if bp.owned > 0}<span class="muted">Own {number.format(bp.owned)}</span>{/if}
              </span>
              <button
                class="icon"
                type="button"
                disabled={added}
                onclick={() => add(bp)}
                aria-label={added ? `${bp.name} is planned` : `Add ${bp.name}`}
                title={added ? "Already planned" : "Add"}
              >
                {#if added}<Check size={16} />{:else}<Plus size={16} />{/if}
              </button>
            </li>
          {:else}
            <li class="muted empty-row">{searching ? "Searching…" : "No craftable item matches."}</li>
          {/each}
        </ul>
      {/if}
    </div>

    <div class="panel-body">
    <section aria-labelledby="plan-items-title">
      <h3 id="plan-items-title">Items <span class="muted">{selected.length}</span></h3>
      {#if selected.length}
        <ul class="items">
          {#each selected as bp (bp.path)}
            <li>
              <img class="art" src={bp.image ? imageUrl(bp.image) : "/icons/foundry.png"} alt="" onerror={hideOnError} />
              <span class="name">
                {bp.name}
                {#if !bp.ingredients}<span class="muted">Recipe unavailable</span>{/if}
              </span>
              <button class="icon" type="button" onclick={() => removePlan(bp.path)} aria-label="Remove {bp.name}" title="Remove">
                <X size={16} />
              </button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="note">Search above, or use + on an Inventory card.</p>
      {/if}
      {#if plans.storageFailed}<p class="note" role="status">Couldn’t save these plans to this device.</p>{/if}
    </section>

    <section aria-labelledby="plan-resources-title">
      <h3 id="plan-resources-title">
        Resources
        {#if shopping.items.length}<span class="muted">{shopping.covered}/{shopping.items.length} covered</span>{/if}
      </h3>
      {#if shopping.items.length}
        <ul class="materials">
          {#each shopping.items as [key, item] (key)}
            {@const missing = item.owned === null ? null : Math.max(0, item.needed - item.owned)}
            {@const fill = item.owned === null ? 0 : Math.min(100, Math.max(0, (item.owned / item.needed) * 100))}
            {@const ownedText = item.owned === null ? "Stock unknown" : `${number.format(item.owned)} owned`}
            {@const stockText =
              missing === null
                ? `${ownedText}, ${number.format(item.needed)} needed`
                : `${ownedText}, ${number.format(item.needed)} needed, ${missing === 0 ? "enough" : `${number.format(missing)} short`}`}
            <li>
              <span class="art">
                {#if item.image}<img
                    src={item.image.startsWith("/icons/") ? item.image : imageUrl(item.image)}
                    alt=""
                    loading="lazy"
                    onerror={hideOnError}
                  />{/if}
              </span>
              <span class="name">{item.name}</span>
              <span class="sr-only">{stockText}</span>
              <span class="stock" title={stockText} aria-hidden="true">
                <span class="amount">{item.owned === null ? "—" : number.format(item.owned)}<span class="muted">/{number.format(item.needed)}</span></span>
                <span class="ring" class:complete={missing === 0} class:unknown={missing === null} style:--fill={`${fill}%`}>
                  {#if missing === 0}<Check size={12} strokeWidth={2} />{/if}
                </span>
              </span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="note">{selected.length ? "No recipe costs available." : "Resources appear here as you add items."}</p>
      {/if}
      {#if shopping.unknownCosts && selected.length}<p class="note">Some recipe costs are unavailable.</p>{/if}
    </section>
    </div>
  {/if}
</aside>

<style>
  /* The card keeps its full outline at any height: the title and search stay put, and only the
     lists below scroll inside it. Its height limit comes from the page (`max-height: inherit`). */
  .panel {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-height: inherit;
    box-sizing: border-box;
    padding: 14px 14px 0;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    overflow: hidden;
  }

  .panel > :not(.panel-body) {
    flex: none;
  }

  .panel-body {
    flex: 1 1 auto;
    min-height: 0;
    display: grid;
    align-content: start;
    gap: 16px;
    margin: 0 -14px;
    padding: 12px 14px 16px;
    border-top: 1px solid var(--line);
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
  }

  .panel-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  h3 {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin: 0 0 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  h3 .muted {
    text-transform: none;
    letter-spacing: 0;
    font-weight: 400;
  }

  .muted {
    color: var(--muted);
    font-size: 12px;
  }

  .note {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }

  input,
  button {
    min-height: 32px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface-2);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    padding: 4px 8px;
  }

  input {
    width: 100%;
    box-sizing: border-box;
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    border-color: var(--line-strong);
  }

  button:disabled {
    cursor: default;
    color: var(--good);
  }

  :is(button, input):focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .icon {
    flex: none;
    width: 30px;
    min-height: 30px;
    padding: 0;
    border-color: transparent;
    background: none;
    color: var(--muted);
  }

  .icon:hover:not(:disabled) {
    color: var(--text);
    background: var(--surface-2);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) auto;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    border-top: 1px solid var(--line);
    font-size: 13px;
  }

  li:first-child {
    border-top: 0;
  }

  .art {
    display: block;
    width: 32px;
    height: 32px;
    object-fit: contain;
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .name {
    display: grid;
    gap: 2px;
    overflow-wrap: anywhere;
  }

  .search {
    display: grid;
    gap: 6px;
  }

  .panel > .note:last-child,
  .panel > .search:last-child {
    margin-bottom: 14px;
  }

  .results {
    max-height: min(260px, 40vh);
    overflow-y: auto;
    padding: 2px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--bg, var(--surface));
  }

  .empty-row {
    display: block;
    padding: 8px 0;
  }

  .stock {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .amount {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .ring {
    --ring-color: var(--accent);
    position: relative;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    flex: none;
    border-radius: 50%;
    background: conic-gradient(var(--ring-color) 0 var(--fill), var(--line-strong) var(--fill) 100%);
    color: var(--ring-color);
  }

  .ring::before {
    content: "";
    position: absolute;
    inset: 2px;
    border-radius: inherit;
    background: var(--surface);
  }

  .ring :global(svg) {
    position: relative;
  }

  .ring.complete {
    --ring-color: var(--good);
  }

  .ring.unknown {
    background: none;
    border: 1px dashed var(--muted);
  }

  .sr-only {
    position: absolute;
    clip-path: inset(50%);
    width: 1px;
    height: 1px;
    overflow: hidden;
    white-space: nowrap;
  }
</style>
