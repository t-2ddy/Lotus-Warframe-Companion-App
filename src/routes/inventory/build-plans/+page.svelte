<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import Check from "@lucide/svelte/icons/check";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Plus from "@lucide/svelte/icons/plus";
  import X from "@lucide/svelte/icons/x";
  import { onMount } from "svelte";
  import { hideOnError, imageUrl } from "$lib/format";

  type Material = { path: string | null; name: string; image: string | null; needed: number; owned: number | null };
  type Blueprint = { path: string; name: string; image: string | null; owned: number; credits: number | null; ingredients: Material[] | null };
  type Data = { account: string | null; blueprints: Blueprint[]; credits: number | null };
  const number = new Intl.NumberFormat();

  let data = $state<Data | null>(null);
  let saved = $state<string[]>([]);
  let query = $state("");
  let choice = $state("");
  let failed = $state(false);
  let storageFailed = $state(false);
  let request = 0;

  const storageKey = (account: string) => `build-plans.${account}`;

  function read(account: string | null): string[] {
    if (!account) return [];
    try {
      const stored: unknown = JSON.parse(localStorage.getItem(storageKey(account)) ?? "[]");
      if (Array.isArray(stored)) return [...new Set(stored.filter((path): path is string => typeof path === "string"))];
    } catch {}
    return [];
  }

  async function load() {
    const id = ++request;
    const get = (account: string | null, paths: string[]) =>
      invoke<Data>("get_build_plans", { savedAccount: account, saved: paths });
    try {
      const account = data?.account ?? null;
      let next = await get(account, saved);
      if (id !== request) return;
      if (next.account !== account) {
        const stored = read(next.account);
        if (stored.length) {
          const owner = next.account;
          next = await get(owner, stored);
          if (id !== request) return;
          if (next.account !== owner) {
            void load();
            return;
          }
        }
        saved = stored;
        query = "";
        choice = "";
        storageFailed = false;
      }
      data = next;
      failed = false;
    } catch {
      if (id === request) failed = true;
    }
  }

  const available = $derived((data?.blueprints ?? []).filter((bp) => bp.owned > 0 && bp.ingredients
    && !saved.includes(bp.path) && bp.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  const selected = $derived(saved.map((path): Blueprint => data?.blueprints.find((bp) => bp.path === path) ?? {
    path, name: path.split("/").at(-1) || path, image: null, owned: 0, credits: null, ingredients: null,
  }));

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
    if (credits > 0) rows.set("credits", { path: null, name: "Credits", image: "/icons/credits.png",
      needed: credits, owned: data?.credits ?? null });
    const order = (item: Material) => item.owned === null ? 1 : item.owned < item.needed ? 0 : 2;
    const items = [...rows.entries()].sort(([, a], [, b]) => order(a) - order(b) || a.name.localeCompare(b.name));
    return {
      items,
      covered: items.filter(([, item]) => item.owned !== null && item.owned >= item.needed).length,
      unknownCosts,
    };
  });

  function change(paths: string[]) {
    if (!data?.account) return;
    saved = paths;
    try {
      localStorage.setItem(storageKey(data.account), JSON.stringify(saved));
      storageFailed = false;
    } catch { storageFailed = true; }
  }

  function add() {
    if (!available.some((blueprint) => blueprint.path === choice)) return;
    change([...saved, choice]);
    choice = "";
    query = "";
  }

  onMount(() => {
    void load();
    const off = listen("inventory-updated", load);
    return () => {
      ++request;
      void off.then((stop) => stop());
    };
  });
</script>

<a class="back" href="/inventory"><ArrowLeft size={16} /> Inventory</a>
<h1>Build Plans</h1>
<p class="muted intro">Combine materials for one craft of each saved blueprint</p>

{#if failed}
  <p role="status" class="muted">{data ? "Couldn’t refresh your inventory. These counts are from the last load." : "Couldn’t load your inventory."}
    <button onclick={load}>Retry</button>
  </p>
{/if}

{#if data?.account}
  <div class="board">
    <section aria-labelledby="blueprints-heading">
      <header>
        <h2 id="blueprints-heading">Blueprints <span class="muted">{selected.length}</span></h2>
        <form onsubmit={(event) => { event.preventDefault(); add(); }}>
          <label>
            <span>Owned blueprints</span>
            <input type="search" placeholder="Search by name" bind:value={query} oninput={() => (choice = "")} />
          </label>
          <div class="add">
            <select aria-label="Blueprint to add" bind:value={choice}>
              <option value="">{available.length ? "Choose a blueprint" : "No matching recipes"}</option>
              {#each available as blueprint (blueprint.path)}
                <option value={blueprint.path}>{blueprint.name}</option>
              {/each}
            </select>
            <button type="submit" disabled={!choice}><Plus size={16} /> Add</button>
          </div>
        </form>
      </header>
      {#if selected.length}
        <ul>
          {#each selected as blueprint (blueprint.path)}
            <li>
              <img class="art" src={blueprint.image ? imageUrl(blueprint.image) : "/icons/foundry.png"} alt="" onerror={hideOnError} />
              <div class="item">
                <strong>{blueprint.name}</strong>
                {#if !blueprint.ingredients}<span class="muted">Recipe unavailable</span>{/if}
                {#if blueprint.owned === 0}<span class="muted">Blueprint no longer held</span>{/if}
              </div>
              <button class="remove" onclick={() => change(saved.filter((path) => path !== blueprint.path))}
                aria-label="Remove {blueprint.name}" title="Remove"><X size={16} /></button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="empty muted">Add an owned blueprint to start a plan.</p>
      {/if}
      {#if storageFailed}<p class="empty muted" role="status">Couldn’t save these plans to this device.</p>{/if}
    </section>

    <section class="shopping" aria-labelledby="materials-heading">
      <header>
        <h2 id="materials-heading">Shopping list</h2>
        {#if shopping.items.length}<span class="summary muted">{shopping.covered}/{shopping.items.length} covered</span>{/if}
      </header>
      {#if shopping.items.length}
        <div class="columns muted" aria-hidden="true">
          <span>Material</span><span>Owned / needed</span>
        </div>
        <ul>
          {#each shopping.items as [key, item] (key)}
            {@const missing = item.owned === null ? null : Math.max(0, item.needed - item.owned)}
            {@const fill = item.owned === null ? 0 : Math.min(100, Math.max(0, item.owned / item.needed * 100))}
            {@const ownedText = item.owned === null ? "Stock unknown" : `${number.format(item.owned)} owned`}
            {@const neededText = `${number.format(item.needed)} needed`}
            {@const stockText = missing === null ? `${ownedText}, ${neededText}`
              : `${ownedText}, ${neededText}, ${missing === 0 ? "enough" : `${number.format(missing)} short`}`}
            <li class="material">
              <div class="art">
                {#if item.image}<img src={item.image.startsWith("/icons/") ? item.image : imageUrl(item.image)}
                  alt="" loading="lazy" onerror={hideOnError} />{/if}
              </div>
              <strong class="material-name">{item.name}</strong>
              <span class="sr-only">{stockText}</span>
              <span class="stock" title={stockText} aria-hidden="true">
                <span class="amount"><span>{item.owned === null ? "—" : number.format(item.owned)}</span><span class="required">/{number.format(item.needed)}</span></span>
                <span class="ring" class:complete={missing === 0} class:unknown={missing === null} style:--fill={`${fill}%`}>
                  {#if missing === 0}<Check size={12} strokeWidth={2} />{/if}
                </span>
              </span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="empty muted">{selected.length ? "No recipe costs available." : "Materials will appear here as you add blueprints."}</p>
      {/if}
      {#if shopping.unknownCosts}<p class="empty muted">Some recipe costs are unavailable.</p>{/if}
    </section>
  </div>
{:else if data}
  <p class="muted">Capture your inventory to see your blueprints and materials.</p>
{:else if !failed}
  <p class="muted" role="status">Loading blueprints…</p>
{/if}

<style>
  .back { display: inline-flex; align-items: center; gap: 4px; color: var(--accent); font-size: 13px; }
  h1 { margin: 8px 0 4px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .intro { margin: 0 0 16px; }
  .muted { color: var(--muted); font-size: 13px; }
  .board { display: grid; gap: 16px; align-items: start; }
  @media (min-width: 1024px) {
    .board { grid-template-columns: minmax(0, 4fr) minmax(0, 5fr); }
  }
  section { min-width: 0; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius); }
  header { padding: 12px 16px; }
  h2 span { margin-left: 4px; }
  form, label { display: grid; gap: 8px; }
  form { margin-top: 12px; }
  label span { font-size: 13px; }
  .add { display: flex; gap: 8px; }
  input, select, button { min-height: 32px; border: 1px solid var(--line); border-radius: 6px; background: var(--surface-2); color: var(--text); font: inherit; font-size: 13px; padding: 4px 8px; }
  select { min-width: 0; flex: 1; }
  button { display: inline-flex; align-items: center; justify-content: center; gap: 4px; cursor: pointer; }
  button:hover:not(:disabled) { border-color: var(--line-strong); }
  :is(button, input, select, a):focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  button:disabled { opacity: .55; cursor: default; }
  .remove { padding: 4px; width: 32px; color: var(--muted); }
  ul { list-style: none; padding: 0; margin: 0; }
  li { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: 8px; align-items: center; padding: 8px 16px; border-top: 1px solid var(--line); }
  .art { display: block; width: 40px; height: 40px; object-fit: contain; }
  .art img { width: 100%; height: 100%; object-fit: contain; }
  .item { display: grid; gap: 4px; overflow-wrap: anywhere; }
  strong { font-weight: 600; }
  .shopping { container-type: inline-size; }
  .shopping header { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 4px 12px; }
  .summary, .amount { font-variant-numeric: tabular-nums; }
  .columns { display: flex; justify-content: space-between; gap: 8px; padding: 4px 48px 8px 16px; }
  .material { grid-template-columns: 32px minmax(0, 1fr) auto; min-height: 48px; }
  .material .art { width: 32px; height: 32px; }
  .material-name { overflow-wrap: anywhere; }
  .stock { display: grid; grid-template-columns: minmax(0, 1fr) 24px; align-items: center; gap: 8px; max-inline-size: min(52cqi, 256px); }
  .amount { font-size: 13px; text-align: end; overflow-wrap: anywhere; }
  .required { color: var(--muted); }
  .ring {
    --ring-color: var(--accent);
    position: relative;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: conic-gradient(var(--ring-color) 0 var(--fill), var(--line-strong) var(--fill) 100%);
    color: var(--ring-color);
  }
  .ring::before { content: ""; position: absolute; inset: 2px; border-radius: inherit; background: var(--surface); }
  .ring :global(svg) { position: relative; }
  .ring.complete { --ring-color: var(--good); }
  .ring.unknown { background: none; border: 1px dashed var(--muted); }
  .sr-only { position: absolute; clip-path: inset(50%); width: 1px; height: 1px; overflow: hidden; white-space: nowrap; }
  .empty { margin: 0; padding: 12px 16px; border-top: 1px solid var(--line); }
</style>
