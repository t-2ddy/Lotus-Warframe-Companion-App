<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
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
    return {
      items: [...rows.entries()].sort(([, a], [, b]) => a.name.localeCompare(b.name)),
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
<p class="muted intro">Save one craft per blueprint and check your materials against the combined cost.</p>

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
            <span>Find an owned blueprint</span>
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

    <section aria-labelledby="materials-heading">
      <header>
        <h2 id="materials-heading">Shopping list</h2>
        {#if selected.length}<p class="muted">Counts include materials for one craft of each saved blueprint.</p>{/if}
      </header>
      {#if shopping.items.length}
        <ul>
          {#each shopping.items as [key, item] (key)}
            {@const missing = item.owned === null ? null : Math.max(0, item.needed - item.owned)}
            <li class="material">
              <div class="art">
                {#if item.image}<img src={item.image.startsWith("/icons/") ? item.image : imageUrl(item.image)}
                  alt="" loading="lazy" onerror={hideOnError} />{/if}
              </div>
              <div class="item">
                <strong>{item.name}</strong>
                <span class="muted">{item.owned === null ? "Stock unknown" : `${number.format(item.owned)} owned`} · {number.format(item.needed)} needed</span>
              </div>
              <span class="amount" class:complete={missing === 0} class:short={missing !== null && missing > 0}>
                {missing === null ? "Unknown" : missing === 0 ? "Enough" : `${number.format(missing)} short`}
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
  h2 { margin: 0; font-size: 17px; }
  .intro { margin: 0 0 16px; }
  .muted { color: var(--muted); font-size: 13px; }
  .board { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr)); gap: 16px; align-items: start; }
  section { min-width: 0; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius); }
  header { padding: 12px 16px; }
  header p { margin: 4px 0 0; }
  h2 span { margin-left: 4px; }
  form, label { display: grid; gap: 8px; }
  form { margin-top: 12px; }
  label span { font-size: 13px; }
  .add { display: flex; gap: 8px; }
  input, select, button { min-height: 32px; border: 1px solid var(--line); border-radius: 6px; background: var(--surface-2); color: var(--text); font: inherit; font-size: 13px; padding: 4px 8px; }
  select { min-width: 0; flex: 1; }
  button { display: inline-flex; align-items: center; justify-content: center; gap: 4px; cursor: pointer; }
  button:hover:not(:disabled) { border-color: var(--line-strong); }
  button:disabled { opacity: .55; cursor: default; }
  .remove { padding: 4px; width: 32px; color: var(--muted); }
  ul { list-style: none; padding: 0; margin: 0; }
  li { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: 8px; align-items: center; padding: 8px 16px; border-top: 1px solid var(--line); }
  .art { display: block; width: 40px; height: 40px; object-fit: contain; }
  .art img { width: 100%; height: 100%; object-fit: contain; }
  .item { display: grid; gap: 4px; overflow-wrap: anywhere; }
  strong { font-weight: 600; }
  .amount { font-size: 13px; color: var(--muted); text-align: end; font-variant-numeric: tabular-nums; }
  .complete { color: var(--good); }
  .short { color: var(--text); }
  .empty { margin: 0; padding: 12px 16px; border-top: 1px solid var(--line); }
</style>
