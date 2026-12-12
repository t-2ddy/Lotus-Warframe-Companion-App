<script lang="ts">
  import DataLoadNotice from "$lib/DataLoadNotice.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { compact, hideOnError, imageUrl, markMissing } from "$lib/format";
  import CraftConstellation, { type CraftWeb } from "$lib/CraftConstellation.svelte";
  import ItemDetail from "$lib/ItemDetail.svelte";
  import { focusTrap } from "$lib/focusTrap";
  import Check from "@lucide/svelte/icons/check";

  type Part = { path: string; name: string; image: string | null; overlay: string | null; needed: number; owned: number };
  type Progress = { label: string; done: number; total: number };
  type Suggestion = {
    path: string;
    name: string;
    image: string | null;
    tab: string;
    xpGain: number;
    rank: number;
    maxRank: number;
    owned: boolean;
    building: boolean;
    favorite: boolean;
    parts: Part[];
    /** From relics: relic parts owned / in the set, and owned relics that drop the missing ones. */
    relicPartsOwned: number;
    relicPartsTotal: number;
    relicSources: string[];
    ready: boolean;
    buy: { path: string; count: number }[];
    /** With platinum: no parts owned (resources aside), so the whole set is the thing to buy. */
    ownsNoParts: boolean;
    /** From relics: each missing part, the owned relics that drop it (Intact chance), for the popup. */
    relicNeeds: RelicNeed[];
    /** Easy: owned, building, ready (build it now) or set (every part held, some to craft). */
    stage: "owned" | "building" | "ready" | "set" | "";
    /** MOAs, Hounds, Predasites, Vulpaphylas: times still to reach max rank (gilding in between); 0 = no note. */
    maxesLeft: number;
    /** Dojo: the Clan Dojo lab that researches it. */
    lab: string | null;
    /** Market: its credit price, and whether that buys it built (Mk1 weapons) or its blueprint. */
    marketCredits: number | null;
    marketBuilt: boolean;
  };
  type RelicNeed = {
    path: string;
    name: string;
    image: string | null;
    overlay: string | null;
    missing: number;
    relics: { name: string; owned: number; chance: number }[];
  };
  type MasteryData = {
    hasData: boolean;
    rank: number;
    totalXp: number;
    rankStart: number;
    nextRank: number;
    readyForTest: boolean;
    breakdown: { items: number; nodes: number; steelPathNodes: number; junctions: number; intrinsics: number };
    content: Progress[];
    starChart: Progress[];
    intrinsics: Progress[];
    easy: Suggestion[];
    relics: Suggestion[];
    platinum: Suggestion[];
    crafted: Suggestion[];
    market: Suggestion[];
    dojo: Suggestion[];
    trees: CraftWeb;
  };
  type PriceView = {
    path: string;
    rank: number;
    wts: number | null;
    wtb: number | null;
    status: "fresh" | "stale" | "loading" | "untradable";
  };

  type Mode = "easy" | "relics" | "platinum" | "market" | "dojo" | "trees";
  const MODES: { id: Mode; label: string }[] = [
    { id: "easy", label: "Easy" },
    { id: "relics", label: "Relics" },
    { id: "platinum", label: "Trading" },
    { id: "market", label: "Market" },
    { id: "dojo", label: "Dojo" },
    { id: "trees", label: "Crafting trees" },
  ];
  /** Tabs with the Favorites / Hide mastered filters; their cards open the item popup or a tree. */
  const FILTERED: Mode[] = ["market", "dojo", "trees"];
  /** Crafting trees: the card whose tree is open, and the weapon whose recipe popup is open over it. */
  let treeFocus = $state<Suggestion | null>(null);

  /** Crafting trees, Market and Dojo filters (shared), remembered between visits. */
  const TREE_FILTERS_KEY = "mastery.treeFilters";
  function loadTreeFilters(): { favorites: boolean; hideMastered: boolean } {
    try {
      const saved = JSON.parse(localStorage.getItem(TREE_FILTERS_KEY) ?? "{}");
      return { favorites: saved.favorites === true, hideMastered: saved.hideMastered === true };
    } catch {
      return { favorites: false, hideMastered: false };
    }
  }
  let treeFilters = $state(loadTreeFilters());
  function toggleTreeFilter(key: "favorites" | "hideMastered") {
    treeFilters[key] = !treeFilters[key];
    try {
      localStorage.setItem(TREE_FILTERS_KEY, JSON.stringify(treeFilters));
    } catch {}
  }
  let treeItem = $state<string | null>(null);

  /** Weapons mastered in an item's crafting tree (itself, what goes into it, what it goes into). */
  function treeProgress(path: string) {
    const web = data?.trees;
    if (!web) return { done: 0, total: 0 };
    const set = new Set([path]);
    const walk = (p: string, up: boolean) => {
      for (const l of web.links) {
        const [here, next] = up ? [l.to, l.from] : [l.from, l.to];
        if (here === p && !set.has(next)) {
          set.add(next);
          walk(next, up);
        }
      }
    };
    walk(path, true);
    walk(path, false);
    const nodes = web.nodes.filter((n) => set.has(n.path));
    return { done: nodes.filter((n) => n.mastered).length, total: nodes.length };
  }

  let data = $state<MasteryData | null>(null);
  let mode = $state<Mode>("easy");
  /** Lowest sell prices (rank 0) by part path. */
  let prices = $state<Record<string, PriceView>>({});
  const requestedPaths = new Set<string>();

  let loadFailed = $state(false);
  let loading = $state(true);
  let request = 0;

  async function load() {
    const id = ++request;
    loading = true;
    try {
      const result = await invoke<MasteryData>("get_mastery");
      if (id !== request) return;
      data = result;
      loadFailed = false;
    } catch {
      if (id === request) loadFailed = true;
    } finally {
      if (id === request) loading = false;
    }
  }

  onMount(() => {
    load();
    const offUpdated = listen("inventory-updated", load);
    const offPrice = listen<PriceView>("market-price", (e) => {
      if (e.payload.rank === 0) prices[e.payload.path] = e.payload;
    });
    return () => {
      offUpdated.then((f) => f());
      offPrice.then((f) => f());
    };
  });

  /** Platinum mode needs every part's price to sort by cost, so it asks for all of them once.
   *  The backend fetches them at ~3 per second and keeps each for 2 weeks. */
  async function requestAllPrices() {
    if (!data) return;
    const paths = [...new Set(data.platinum.flatMap((s) => s.buy.map((b) => b.path)))].filter((p) => !requestedPaths.has(p));
    if (!paths.length) return;
    for (const p of paths) requestedPaths.add(p);
    try {
      const result = await invoke<PriceView[]>("request_prices", { keys: paths.map((path) => ({ path, rank: 0 })) });
      for (const p of result) prices[p.path] = p;
    } catch {
      for (const p of paths) requestedPaths.delete(p);
    }
  }

  $effect(() => {
    if (mode === "platinum" && data) requestAllPrices();
  });

  const pct = (p: { done: number; total: number }) => (p.total ? Math.round((100 * p.done) / p.total) : 0);
  /** Segment colours for a box's rows, in order (a box has at most 4 rows). */
  const SEGMENT_COLORS = ["#3b82f6", "#2dd4bf", "#fbbf24", "#f472b6", "#a78bfa"];
  /** Each row's share of the box total as a ring segment: start and length out of 100. */
  function segments(rows: Progress[], total: number) {
    let start = 0;
    return rows.map((r, i) => {
      const length = total ? (100 * r.done) / total : 0;
      const seg = { start, length, color: SEGMENT_COLORS[i % SEGMENT_COLORS.length] };
      start += length;
      return seg;
    });
  }
  /** The progress-box row under the pointer (box title and row index); its ring segment grows. */
  let hoveredRow = $state<{ box: string; i: number } | null>(null);
  const isHovered = (box: string, i: number) => hoveredRow?.box === box && hoveredRow.i === i;
  const hoverRow = (box: string, i: number) => () => (hoveredRow = { box, i });
  const leaveRow = (box: string, i: number) => () => isHovered(box, i) && (hoveredRow = null);

  const sum = (list: Progress[]) => ({
    done: list.reduce((a, p) => a + p.done, 0),
    total: list.reduce((a, p) => a + p.total, 0),
  });

  const progressInRank = $derived(data ? data.totalXp - data.rankStart : 0);
  const rankSpan = $derived(data ? data.nextRank - data.rankStart : 1);
  const rankPct = $derived(Math.min(100, Math.max(0, (100 * progressInRank) / rankSpan)));

  /** The Easy card under the pointer: its XP shows as a lighter stretch on the rank bar. */
  let hovered = $state<Suggestion | null>(null);
  const previewGain = $derived(mode === "easy" && hovered ? hovered.xpGain : 0);
  const previewPct = $derived(Math.min(100, Math.max(0, (100 * (progressInRank + previewGain)) / rankSpan)));
  const previewRanksUp = $derived(previewGain > 0 && progressInRank + previewGain >= rankSpan);

  /** The rank header sticks to the top of the page and shrinks once the page scrolls down.
   *  Pages scroll inside the layout's .content. The gap between the two thresholds is bigger than
   *  the height the header loses, so shrinking it can't scroll the page back over the threshold. */
  let headEl = $state<HTMLElement | null>(null);
  let compactHead = $state(false);
  $effect(() => {
    const scroller = headEl?.closest<HTMLElement>(".content");
    if (!scroller) return;
    const onScroll = () => {
      if (!compactHead && scroller.scrollTop > 90) compactHead = true;
      else if (compactHead && scroller.scrollTop < 10) compactHead = false;
    };
    onScroll();
    scroller.addEventListener("scroll", onScroll, { passive: true });
    return () => scroller.removeEventListener("scroll", onScroll);
  });

  /** Platinum cost of a suggestion: null while any part is unpriced, undefined if a part can't be bought. */
  function cost(s: Suggestion): number | null | undefined {
    let total = 0;
    for (const b of s.buy) {
      const p = prices[b.path];
      if (!p || (p.status === "loading" && p.wts === null)) return null;
      if (p.status === "untradable" || p.wts === null) return undefined;
      total += p.wts * b.count;
    }
    return total;
  }

  const priced = $derived(
    (data?.platinum ?? [])
      .map((s) => ({ s, cost: cost(s) }))
      .filter((x) => x.cost !== undefined)
      .sort((a, b) => (a.cost ?? Infinity) - (b.cost ?? Infinity) || b.s.xpGain - a.s.xpGain),
  );
  const pricedCount = $derived(Object.values(prices).filter((p) => p.status !== "loading").length);
  const partCount = $derived(new Set((data?.platinum ?? []).flatMap((s) => s.buy.map((b) => b.path))).size);
  const platinumTotal = $derived(priced.reduce((a, x) => a + (x.cost ?? 0), 0));

  /** The full list behind a filtered tab, before the filters. */
  const unfiltered = $derived(
    mode === "market" ? (data?.market ?? []) : mode === "dojo" ? (data?.dojo ?? []) : (data?.crafted ?? []),
  );
  /** After Favorites / Hide mastered, before the category. */
  const passing = $derived(
    unfiltered.filter((s) => (!treeFilters.favorites || s.favorite) && (!treeFilters.hideMastered || s.xpGain > 0)),
  );

  /** Market and Dojo: one category at a time (Foundry tab names), remembered between visits. */
  const CATEGORIES = [
    { id: "all", label: "All" },
    { id: "warframe", label: "Warframes" },
    { id: "primary", label: "Primary" },
    { id: "secondary", label: "Secondary" },
    { id: "melee", label: "Melee" },
    { id: "arch", label: "Archwing" },
    { id: "companion", label: "Companions" },
  ] as const;
  type Category = (typeof CATEGORIES)[number]["id"];
  const CATEGORY_KEY = "mastery.buyCategory";
  function loadCategory(): Category {
    try {
      const saved = localStorage.getItem(CATEGORY_KEY);
      return CATEGORIES.some((c) => c.id === saved) ? (saved as Category) : "all";
    } catch {
      return "all";
    }
  }
  let category = $state<Category>(loadCategory());
  function pickCategory(c: Category) {
    category = c;
    try {
      localStorage.setItem(CATEGORY_KEY, c);
    } catch {}
  }
  const byCategory = $derived(mode === "market" || mode === "dojo");
  const categoryCounts = $derived.by(() => {
    const counts: Record<string, number> = { all: passing.length };
    for (const s of passing) counts[s.tab] = (counts[s.tab] ?? 0) + 1;
    return counts;
  });
  const inCategory = $derived(byCategory && category !== "all" ? passing.filter((s) => s.tab === category) : passing);

  /** Dojo: one lab at a time, or every lab (null, the "All" chip); remembered between visits. */
  const LAB_KEY = "mastery.dojoLab";
  function loadLab(): string | null {
    try {
      return localStorage.getItem(LAB_KEY);
    } catch {
      return null;
    }
  }
  let lab = $state<string | null>(loadLab());
  function pickLab(l: string | null) {
    lab = l;
    try {
      if (lab) localStorage.setItem(LAB_KEY, lab);
      else localStorage.removeItem(LAB_KEY);
    } catch {}
  }
  /** Every lab in the Dojo list, most items first; counts follow the other filters. */
  const labs = $derived.by(() => {
    const all = [...new Set((data?.dojo ?? []).map((s) => s.lab).filter((l): l is string => !!l))];
    const counts: Record<string, number> = {};
    for (const s of inCategory) if (s.lab) counts[s.lab] = (counts[s.lab] ?? 0) + 1;
    const total = (l: string) => (data?.dojo ?? []).filter((s) => s.lab === l).length;
    return all.sort((a, b) => total(b) - total(a) || a.localeCompare(b)).map((name) => ({ name, count: counts[name] ?? 0 }));
  });
  /** A saved lab the data no longer has counts as no pick. */
  const activeLab = $derived(mode === "dojo" && lab && labs.some((l) => l.name === lab) ? lab : null);
  const filteredShown = $derived(activeLab ? inCategory.filter((s) => s.lab === activeLab) : inCategory);

  /** Starred items first; each group keeps the tab's own order (the split is stable). */
  const favoritesFirst = (xs: Suggestion[]) => [...xs.filter((s) => s.favorite), ...xs.filter((s) => !s.favorite)];

  const list = $derived(
    mode === "easy"
      ? favoritesFirst(data?.easy ?? [])
      : mode === "relics"
        ? favoritesFirst(data?.relics ?? [])
        : FILTERED.includes(mode)
          ? filteredShown
          : favoritesFirst(priced.map((x) => x.s)),
  );

  /** Opens a card: its crafting tree, the item popup (Market, Dojo) or the set popup. */
  function openCard(s: Suggestion) {
    if (mode === "trees") treeFocus = s;
    else if (mode === "market" || mode === "dojo") treeItem = s.path;
    else openDetail(s);
  }

  /** The "From relics" or "With platinum" card whose popup is open, and which tab opened it. */
  let detail = $state<Suggestion | null>(null);
  let detailMode = $state<Mode>("relics");

  /** Opens a set's popup and asks for the prices it shows (cached by the backend): the missing
   *  parts from relics; the set and every part with platinum (a set's market path is its own). */
  async function openDetail(s: Suggestion) {
    detail = s;
    detailMode = mode;
    const paths = mode === "platinum" ? [s.path, ...s.parts.map((p) => p.path)] : s.relicNeeds.map((n) => n.path);
    const keys = [...new Set(paths)].filter((path) => !prices[path]).map((path) => ({ path, rank: 0 }));
    if (!keys.length) return;
    try {
      const result = await invoke<PriceView[]>("request_prices", { keys });
      for (const p of result) prices[p.path] = p;
    } catch {}
  }

  function onCardKey(e: KeyboardEvent, s: Suggestion) {
    if (e.target !== e.currentTarget) return;
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      openCard(s);
    }
  }

  /** Buying every missing part of the open set: null while any is unpriced, undefined if one can't be bought. */
  const detailCost = $derived.by(() => {
    if (!detail) return null;
    if (detailMode === "platinum") return cost(detail);
    let total = 0;
    for (const n of detail.relicNeeds) {
      const p = prices[n.path];
      if (!p || (p.status === "loading" && p.wts === null)) return null;
      if (p.status === "untradable" || p.wts === null) return undefined;
      total += p.wts * n.missing;
    }
    return total;
  });

  async function toggleFavorite(s: Suggestion) {
    const on = !s.favorite;
    s.favorite = on;
    try {
      await invoke("set_favorite", { item: s.path, on });
    } catch {
      s.favorite = !on;
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key !== "Escape") return;
    if (detail) detail = null;
    // The recipe popup over a tree closes first (it handles its own Escape).
    else if (treeFocus && !treeItem) treeFocus = null;
  }}
/>

{#snippet platinum()}
  <img class="plat-icon" src="/icons/platinum.png" alt="platinum" />
{/snippet}

{#snippet priceText(price: PriceView | undefined, count: number, verb: string)}
  {#if !price || (price.status === "loading" && price.wts === null)}
    <span class="muted">…</span>
  {:else if price.wts === null}
    <span class="muted">Not traded</span>
  {:else}
    {verb} {(price.wts * count).toLocaleString()} {@render platinum()}
  {/if}
{/snippet}

{#snippet progressBox(title: string, rows: Progress[])}
  {@const all = sum(rows)}
  {@const segs = segments(rows, all.total)}
  <section class="box">
    <h2>{title}</h2>
    <div class="box-body">
      <!-- Progress ring, one coloured segment per row sized by its share of the box total.
           r = 15.9155 makes the circumference 100, so dash lengths are percents. -->
      <div class="ring-wrap">
      <svg class="ring" viewBox="0 0 36 36" role="img" aria-label="{title}: {pct(all)}% done">
        <circle class="ring-track" cx="18" cy="18" r="15.9155" />
        {#each segs as s, i}
          {#if s.length > 0}
            <!-- svelte-ignore a11y_no_static_element_interactions (pointer-only highlight; the rows carry the same data) -->
            <circle
              class="ring-seg"
              class:active={isHovered(title, i)}
              class:dim={hoveredRow?.box === title && !isHovered(title, i)}
              onpointerenter={hoverRow(title, i)}
              onpointerleave={leaveRow(title, i)}
              cx="18"
              cy="18"
              r="15.9155"
              stroke={s.color}
              stroke-dasharray="{s.length} {100 - s.length}"
              stroke-dashoffset={-s.start}
            >
              <title>{rows[i].label}: {rows[i].done}/{rows[i].total}</title>
            </circle>
          {/if}
        {/each}
      </svg>
      <!-- HTML over the ring, not SVG text: redrawing the rotated SVG as segments animate made
           counter-rotated text shake by a sub-pixel. -->
      <span class="ring-pct" aria-hidden="true">{pct(all)}%</span>
      </div>
      <dl class:hovering={hoveredRow?.box === title}>
        {#each rows as r, i}
          <dt class:active={isHovered(title, i)} onpointerenter={hoverRow(title, i)} onpointerleave={leaveRow(title, i)}>
            <span class="swatch" style="background: {segs[i].color}"></span>{r.label}
          </dt>
          <dd class:active={isHovered(title, i)} onpointerenter={hoverRow(title, i)} onpointerleave={leaveRow(title, i)}>
            <span class="row-pct">{pct(r)}%</span> {r.done}/{r.total}
          </dd>
        {/each}
      </dl>
    </div>
  </section>
{/snippet}

{#if loadFailed}
  <DataLoadNotice label="mastery progress" stale={data !== null} {loading} retry={load} />
{/if}
{#if !data}
  {#if !loadFailed}<p class="muted" role="status">Loading mastery progress…</p>{/if}
{:else if !data.hasData}
  <p class="muted">No inventory captured yet. Log in or finish a mission with the app open.</p>
{:else}
  <header class="rank-head" class:compact={compactHead} bind:this={headEl}>
    <div class="rank">
      <span class="rank-number">{data.rank > 30 ? `L${data.rank - 30}` : data.rank}</span>
      <img
        class="rank-icon"
        src="/icons/ranks/rank{Math.min(Math.max(data.rank, 0), 51)}.png"
        alt=""
        title="Mastery Rank {data.rank > 30 ? `Legendary ${data.rank - 30}` : data.rank}"
      />
    </div>
    <div class="xp">
      <div class="xp-text">
        <span class="xp-pct">
          {Math.floor(rankPct)}%
          {#if previewGain > 0}
            <span class="gain">+{previewGain.toLocaleString()} XP → {previewRanksUp ? "rank up" : `${Math.floor(previewPct)}%`}</span>
          {/if}
        </span>
        <span>
          {progressInRank.toLocaleString()} / {rankSpan.toLocaleString()} XP
          {#if data.readyForTest}<span class="ready">· Rank test available</span>{/if}
        </span>
      </div>
      <div class="bar">
        <div class="preview" style="width: {previewGain > 0 ? previewPct : rankPct}%"></div>
        <div class="fill" style="width: {rankPct}%"></div>
      </div>
      <div class="breakdown">
        Total {data.totalXp.toLocaleString()} XP: items {data.breakdown.items.toLocaleString()} ·
        star chart {data.breakdown.nodes.toLocaleString()} · Steel Path {data.breakdown.steelPathNodes.toLocaleString()} ·
        junctions {data.breakdown.junctions.toLocaleString()} · intrinsics {data.breakdown.intrinsics.toLocaleString()}
      </div>
    </div>
  </header>

  <div class="boxes">
    {@render progressBox("Game content", data.content)}
    {@render progressBox("Star chart", data.starChart)}
    {@render progressBox("Intrinsics", data.intrinsics)}
  </div>

  <section class="ways">
    <div class="ways-head">
      <h2>Best ways to level up mastery</h2>
      <div class="modes" role="tablist">
        {#each MODES as m}
          <button role="tab" aria-selected={mode === m.id} class:active={mode === m.id} onclick={() => (mode = m.id)}>
            {m.label}
          </button>
        {/each}
      </div>
    </div>

    {#if mode === "platinum"}
      <p class="muted note">
        Cheapest way to get each item: the lowest warframe.market sell price for only the parts you're missing.
        {#if pricedCount < partCount}Pricing parts: {pricedCount} / {partCount}…{/if}
      </p>
    {:else if mode === "relics"}
      <p class="muted note">
        Prime sets closest to being built, where every missing part drops from a relic you own. Fewest missing parts first.
      </p>
    {:else if FILTERED.includes(mode)}
      <div class="tree-bar">
        <p class="muted note">
          {#if mode === "market"}
            Items whose blueprint the Market sells for credits (Mk1 weapons come built). Click one for its recipe.
          {:else if mode === "dojo"}
            Items researched in a Clan Dojo lab. Click one for its recipe; the lab has to finish the research first.
          {:else}
            Items built from other weapons. Click one for its crafting tree. Building uses those weapons up, so master them first.
          {/if}
        </p>
        <div class="toggles" role="group" aria-label="Filters">
          {#each [["favorites", "Favorites"], ["hideMastered", "Hide mastered"]] as const as [key, label]}
            <button class="toggle" class:on={treeFilters[key]} aria-pressed={treeFilters[key]} onclick={() => toggleTreeFilter(key)}>
              <span class="tick" aria-hidden="true">{#if treeFilters[key]}<Check size={14} strokeWidth={2.5} />{/if}</span>
              {label}
            </button>
          {/each}
          <span class="muted shown">{filteredShown.length} of {unfiltered.length}</span>
        </div>
      </div>
      {#if byCategory}
        <div class="filter-row">
          <div class="categories" role="group" aria-label="Category">
            {#each CATEGORIES as c}
              <button class="category" class:on={category === c.id} aria-pressed={category === c.id} onclick={() => pickCategory(c.id)}>
                {c.label}<span class="count">{categoryCounts[c.id] ?? 0}</span>
              </button>
            {/each}
          </div>
          {#if mode === "dojo" && labs.length}
            <div class="categories" role="group" aria-label="Research lab">
              <button class="category" class:on={!activeLab} aria-pressed={!activeLab} onclick={() => pickLab(null)}>
                All<span class="count">{inCategory.length}</span>
              </button>
              {#each labs as l (l.name)}
                <button class="category" class:on={activeLab === l.name} aria-pressed={activeLab === l.name} onclick={() => pickLab(l.name)}>
                  {l.name}<span class="count">{l.count}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    {:else}
      <p class="muted note">
        Items that aren't mastered yet: ones you own or are building, then sets ready to build, then full sets where you
        have every part (some still blueprints to craft).
      </p>
    {/if}

    <div class="cards">
      {#each list as s (s.path)}
        {@const c = mode === "platinum" ? cost(s) : null}
        {@const opens = mode !== "easy"}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (the card is role="button" whenever it's focusable) -->
        <article
          class="card lift"
          class:clickable={opens}
          role={opens ? "button" : undefined}
          tabindex={opens ? 0 : undefined}
          aria-label={mode === "relics"
            ? `${s.name}: relics and prices for the missing parts`
            : mode === "trees"
              ? `${s.name}: crafting tree`
              : mode === "market" || mode === "dojo"
                ? `${s.name}: recipe and where to get it`
                : opens
                ? `${s.name}: set and part prices`
                : undefined}
          onclick={opens ? () => openCard(s) : undefined}
          onkeydown={opens ? (e) => onCardKey(e, s) : undefined}
          onpointerenter={() => (hovered = s)}
          onpointerleave={() => hovered === s && (hovered = null)}
        >
          <div class="pic">
            {#if s.image}
              <img src={imageUrl(s.image)} alt="" loading="lazy" onerror={markMissing} />
            {:else}
              <div class="placeholder"></div>
            {/if}
            <span class="xp-badge">+{s.xpGain.toLocaleString()} XP</span>
          </div>
          <div class="info">
            <div class="name-row">
              <button
                class="star"
                class:on={s.favorite}
                onclick={(e) => {
                  e.stopPropagation();
                  toggleFavorite(s);
                }}
                aria-label={s.favorite ? `Unstar ${s.name}` : `Star ${s.name}`}
                aria-pressed={s.favorite}
              >
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M12 2.5l2.9 6.1 6.6.8-4.9 4.6 1.3 6.6L12 17.3l-5.9 3.3 1.3-6.6-4.9-4.6 6.6-.8z" />
                </svg>
              </button>
              <h3 title={s.name}>{s.name}</h3>
              {#if s.xpGain === 0}
                <img class="mastered-icon" src="/icons/mastered.png" alt="Mastered" title="Mastered" />
              {/if}
            </div>

            {#if mode === "easy"}
              <div class="detail">
                <span>Level <b>{s.rank}</b>/{s.maxRank}</span>
                {#if s.stage === "building"}<span class="chip building">Foundry</span>
                {:else if s.stage === "ready"}<span class="chip owned">Ready to build</span>
                {:else if s.stage === "set"}<span class="chip building" title="You have every part; some are still blueprints to craft, or resources are short">Full set</span>
                {:else}<span class="chip owned">Inventory</span>{/if}
              </div>
              {#if s.maxesLeft === 2}
                <div class="sources gild-note" title="Gives mastery only once gilded: level to {s.maxRank}, gild (back to 0), then level to {s.maxRank} again">
                  Max it 2×: gild after the first
                </div>
              {:else if s.maxesLeft === 1}
                <div class="sources gild-note" title="Already at max rank once: gild it (back to 0), then level to {s.maxRank} again for the mastery">
                  Gild it, then max it 1× more
                </div>
              {/if}
            {:else if mode === "relics"}
              <div class="detail">
                <span class="set-count"><b>{s.relicPartsOwned}</b>/{s.relicPartsTotal} relic parts</span>
                <span class="set-bar" aria-hidden="true">
                  <span style="width: {(100 * s.relicPartsOwned) / Math.max(1, s.relicPartsTotal)}%"></span>
                </span>
                {#if s.ready}<span class="chip owned">Ready to build</span>{/if}
              </div>
              {#if s.relicSources.length}
                <div class="sources" title={s.relicSources.join(", ")}>From: {s.relicSources.join(" · ")}</div>
              {/if}
            {:else if mode === "trees"}
              {@const t = treeProgress(s.path)}
              <div class="detail">
                <span>Level <b>{s.rank}</b>/{s.maxRank}</span>
                {#if s.xpGain === 0}<span class="chip owned">Mastered</span>{:else if s.owned}<span class="chip owned">Inventory</span>{/if}
              </div>
              <div class="sources" title="Weapons mastered in its crafting tree: itself, what goes into it and what it goes into">
                {t.done}/{t.total} mastered in its tree
              </div>
            {:else if mode === "market" || mode === "dojo"}
              <div class="detail">
                <span>Level <b>{s.rank}</b>/{s.maxRank}</span>
                {#if s.xpGain === 0}<span class="chip owned">Mastered</span>{:else if s.owned}<span class="chip owned">Inventory</span>{/if}
              </div>
              {#if mode === "market" && s.marketCredits !== null}
                <div class="sources credits">
                  {s.marketBuilt ? "Built" : "Blueprint"} · {s.marketCredits.toLocaleString()}
                  <img class="credit-icon" src="/icons/credits.png" alt="credits" />
                </div>
              {:else if s.lab}
                <div class="sources" title="Researched in the Clan Dojo's {s.lab}">{s.lab}</div>
              {/if}
            {:else}
              <div class="detail">
                <span class="price">
                  {#if c === null}…{:else}{c?.toLocaleString()}{/if}
                  {@render platinum()}
                </span>
              </div>
            {/if}

            {#if (mode !== "easy" || s.stage === "ready" || s.stage === "set") && s.parts.length}
              <ul class="parts" class:big={mode === "relics"}>
                {#each s.parts as p}
                  <li class:enough={p.owned >= p.needed} title="{p.name}: {p.owned.toLocaleString()} owned, {p.needed} needed">
                    {#if p.image}
                      <img src={imageUrl(p.image)} alt={p.name} loading="lazy" onerror={markMissing} />
                    {:else}
                      <div class="placeholder"></div>
                    {/if}
                    {#if p.overlay}
                      <img class="overlay" src={imageUrl(p.overlay)} alt="" loading="lazy" onerror={hideOnError} />
                    {/if}
                    {#if p.owned > 0}<span class="badge">{compact(p.owned)}</span>{/if}
                  </li>
                {/each}
              </ul>
            {/if}
          </div>
        </article>
      {:else}
        <p class="muted">Nothing here right now.</p>
      {/each}
    </div>

    {#if treeFocus}
      {@const f = treeFocus}
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
      <div class="backdrop" onclick={(e) => e.target === e.currentTarget && (treeFocus = null)}>
        <div class="dialog tree-dialog" role="dialog" aria-modal="true" aria-labelledby="tree-title" use:focusTrap={{ active: !treeItem }}>
          <header class="dialog-head">
            {#if f.image}<img class="dialog-pic" src={imageUrl(f.image)} alt="" onerror={markMissing} />{/if}
            <div>
              <h2 id="tree-title">{f.name}</h2>
              <p class="muted">
                Crafting tree{#if f.xpGain > 0} · +{f.xpGain.toLocaleString()} XP to master{:else} · mastered{/if}
              </p>
            </div>
            <!-- svelte-ignore a11y_autofocus -->
            <button class="close" onclick={() => (treeFocus = null)} aria-label="Close" autofocus>
              <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
            </button>
          </header>
          <CraftConstellation web={data.trees} focus={f.path} onopen={(path) => (treeItem = path)} />
        </div>
      </div>
    {/if}

    {#if treeItem}
      <ItemDetail path={treeItem} onclose={() => (treeItem = null)} />
    {/if}

    {#if detail}
      {@const d = detail}
      <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
      <div class="backdrop" onclick={(e) => e.target === e.currentTarget && (detail = null)}>
        <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="relic-detail-title" use:focusTrap>
          <header class="dialog-head">
            {#if d.image}<img class="dialog-pic" src={imageUrl(d.image)} alt="" onerror={markMissing} />{/if}
            <div>
              <h2 id="relic-detail-title">{d.name}</h2>
              <p class="muted">
                {#if detailMode === "platinum"}
                  {d.buy.length} part{d.buy.length === 1 ? "" : "s"} to buy · +{d.xpGain.toLocaleString()} XP
                {:else}
                  {d.relicPartsOwned}/{d.relicPartsTotal} relic parts · +{d.xpGain.toLocaleString()} XP
                {/if}
              </p>
            </div>
            <!-- svelte-ignore a11y_autofocus -->
            <button class="close" onclick={() => (detail = null)} aria-label="Close" autofocus>
              <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6" /></svg>
            </button>
          </header>

          {#if detailMode === "platinum"}
            {@const setPrice = prices[d.path]}
            <!-- Highlighted: what to buy. The missing parts, or the whole set when no part is owned. -->
            <ul class="needs">
              <li class:pick={d.ownsNoParts}>
                <div class="need-head">
                  <span class="need-icon">
                    {#if d.image}<img src={imageUrl(d.image)} alt="" onerror={markMissing} />{/if}
                  </span>
                  <span class="need-name">
                    {d.name} Set
                    {#if d.ownsNoParts}<span class="pick-tag">Buy this</span>{/if}
                  </span>
                  <span class="need-price" title="Lowest warframe.market sell price">
                    {@render priceText(setPrice, 1, d.ownsNoParts ? "Buy" : "")}
                  </span>
                </div>
              </li>
            </ul>
            <h3 class="dialog-sub">Parts</h3>
            <ul class="needs">
              {#each d.parts as p}
                {@const need = d.buy.find((b) => b.path === p.path)}
                {@const price = prices[p.path]}
                <li class:pick={need && !d.ownsNoParts}>
                  <div class="need-head">
                    <span class="need-icon">
                      {#if p.image}<img src={imageUrl(p.image)} alt="" onerror={markMissing} />{/if}
                      {#if p.overlay}<img class="overlay" src={imageUrl(p.overlay)} alt="" onerror={hideOnError} />{/if}
                    </span>
                    <span class="need-name">
                      {p.name}
                      <span class="muted part-count">{compact(p.owned)}/{p.needed} owned</span>
                    </span>
                    <span class="need-price" class:muted={!need} title="Lowest warframe.market sell price">
                      {#if need}
                        {@render priceText(price, need.count, need.count > 1 ? `Buy ${need.count} ·` : "Buy")}
                      {:else if p.owned >= p.needed}
                        <span class="have">Owned</span>
                      {:else}
                        <span>Resource</span>
                      {/if}
                    </span>
                  </div>
                </li>
              {/each}
            </ul>
            <footer class="dialog-foot">
              <span class="muted">Prices: lowest warframe.market sell order.</span>
              {#if detailCost !== undefined}
                <span>
                  {d.ownsNoParts ? "Parts separately:" : "Buy missing parts:"}
                  {#if detailCost === null}…{:else}<b>{detailCost.toLocaleString()}</b>{/if}
                  {@render platinum()}
                </span>
              {/if}
            </footer>
          {:else if !d.relicNeeds.length}
            <p class="muted">You have every relic part. Build it in the foundry.</p>
          {:else}
            <ul class="needs">
              {#each d.relicNeeds as n (n.path)}
                {@const price = prices[n.path]}
                <li>
                  <div class="need-head">
                    <span class="need-icon">
                      {#if n.image}<img src={imageUrl(n.image)} alt="" onerror={markMissing} />{/if}
                      {#if n.overlay}<img class="overlay" src={imageUrl(n.overlay)} alt="" onerror={hideOnError} />{/if}
                    </span>
                    <span class="need-name">{n.name}{#if n.missing > 1}<span class="muted"> ×{n.missing}</span>{/if}</span>
                    <span class="need-price" title="Lowest warframe.market sell price">
                      {#if !price || (price.status === "loading" && price.wts === null)}
                        <span class="muted">…</span>
                      {:else if price.wts === null}
                        <span class="muted">Not traded</span>
                      {:else}
                        Buy {(price.wts * n.missing).toLocaleString()} {@render platinum()}
                      {/if}
                    </span>
                  </div>
                  <ul class="drops">
                    {#each n.relics as r (r.name)}
                      <li>
                        <span class="relic">{r.name}</span>
                        <span class="muted">×{r.owned}</span>
                        <span class="chance">{r.chance.toLocaleString(undefined, { maximumFractionDigits: 2 })}%</span>
                      </li>
                    {/each}
                  </ul>
                </li>
              {/each}
            </ul>
            <footer class="dialog-foot">
              <span class="muted">Drop chances at Intact. Prices: lowest warframe.market sell order.</span>
              {#if detailCost !== undefined}
                <span>
                  Buy all missing:
                  {#if detailCost === null}…{:else}<b>{detailCost.toLocaleString()}</b>{/if}
                  {@render platinum()}
                </span>
              {/if}
            </footer>
          {/if}
        </div>
      </div>
    {/if}

    {#if mode === "platinum" && priced.length}
      <div class="total">Total: {platinumTotal.toLocaleString()} {@render platinum()}</div>
    {/if}
  </section>

  <p class="credit muted">
    Star chart mastery values: <a href="https://wiki.warframe.com/w/Module:Missions/data" target="_blank" rel="noreferrer">Warframe wiki</a>
    (CC BY-SA 3.0). Prices: warframe.market.
  </p>
{/if}

<style>
  .muted {
    color: var(--muted);
  }

  /* Header: rank and XP bar */
  /* Sticks to the top of .content. The negative margins and top cover .content's 20px padding,
     so cards scroll under a solid header instead of showing through the gap above it. */
  .rank-head {
    position: sticky;
    top: -20px;
    z-index: 5;
    display: flex;
    align-items: center;
    gap: 24px;
    margin: -20px -20px 0;
    padding: 20px;
    background: var(--bg);
    border-bottom: 1px solid transparent;
    transition:
      padding 0.2s ease-out,
      gap 0.2s ease-out,
      border-color 0.2s,
      box-shadow 0.2s;
  }

  .rank-head.compact {
    gap: 14px;
    padding: 16px 20px 8px;
    border-bottom-color: var(--line);
    box-shadow: 0 6px 14px rgba(0, 0, 0, 0.35);
  }

  .rank-head.compact .rank-number {
    font-size: 28px;
  }

  .rank-head.compact .rank-icon {
    width: 34px;
    height: 34px;
  }

  .rank-head.compact .xp-text {
    font-size: 13px;
    margin-bottom: 4px;
  }

  .rank-head.compact .bar {
    height: 10px;
  }

  .rank-head.compact .breakdown {
    max-height: 0;
    margin-top: 0;
    opacity: 0;
  }

  .rank {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .rank-number {
    font-size: 56px;
    font-weight: 700;
    line-height: 1;
    transition: font-size 0.2s ease-out;
  }

  .rank-icon {
    width: 64px;
    height: 64px;
    object-fit: contain;
    transition:
      width 0.2s ease-out,
      height 0.2s ease-out;
  }

  .xp {
    flex: 1;
    min-width: 0;
  }

  .xp-text {
    display: flex;
    justify-content: space-between;
    font-size: 16px;
    margin-bottom: 8px;
  }

  .xp-pct {
    font-weight: 700;
  }

  .ready {
    color: var(--good);
    font-weight: 600;
  }

  .bar {
    position: relative;
    height: 14px;
    border-radius: 7px;
    background: var(--surface-2);
    overflow: hidden;
    transition: height 0.2s ease-out;
  }

  .fill {
    position: relative;
    height: 100%;
    background: var(--accent);
    border-radius: 7px;
  }

  /* Hovered card's XP: a lighter bar under the fill, so only the gained stretch shows. */
  .preview {
    position: absolute;
    inset: 0 auto 0 0;
    background: rgba(96, 165, 250, 0.45);
    border-radius: 7px;
    transition: width 160ms ease-out;
  }

  .gain {
    margin-left: 8px;
    font-weight: 600;
    color: #93c5fd;
  }

  .breakdown {
    margin-top: 6px;
    max-height: 40px;
    overflow: hidden;
    font-size: 12px;
    color: var(--muted);
    transition:
      max-height 0.2s ease-out,
      margin-top 0.2s ease-out,
      opacity 0.15s;
  }

  /* Summary boxes */
  .boxes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 16px;
    margin-bottom: 20px;
  }

  .box {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 14px 18px;
  }

  .box h2 {
    margin: 0 0 12px;
    font-size: 17px;
    text-align: center;
  }

  /* The ring always sits above its rows, in every box alike (a short list like Intrinsics would
     otherwise fit beside it). */
  .box-body {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }

  .ring-wrap {
    position: relative;
    flex: none;
    width: 80px;
    height: 80px;
  }

  .ring-pct {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 17.8px;
    font-weight: 700;
    pointer-events: none;
  }

  .ring {
    display: block;
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
    /* A grown segment reaches past the viewBox edge. */
    overflow: visible;
  }

  .ring circle {
    fill: none;
    stroke-width: 3.2;
  }

  .ring-track {
    stroke: var(--surface-2);
  }

  /* Hovering a row (or the segment) grows its segment out from the centre and dims the rest. */
  .ring-seg {
    stroke-linecap: butt;
    transform-origin: 18px 18px;
    transition:
      transform 0.15s ease-out,
      opacity 0.15s;
  }

  .ring-seg.active {
    transform: scale(1.12);
  }

  .ring-seg.dim {
    opacity: 0.4;
  }

  .swatch {
    display: inline-block;
    width: 9px;
    height: 9px;
    border-radius: 2px;
    margin-right: 7px;
    vertical-align: 1px;
  }

  .box dl {
    display: grid;
    grid-template-columns: 1fr auto;
    margin: 0;
    font-size: 15px;
  }

  /* The gaps between rows and columns are padding on dt and dd instead of grid gap, so the pointer
     always sits on a row and moves straight from one to the next. */
  .box dt,
  .box dd {
    padding: 3px 0;
  }

  .box dt {
    text-align: right;
    padding-right: 14px;
  }

  /* Other rows fade by colour, not opacity: an opacity transition moves the text onto its own
     layer and back, which shifts it by a sub-pixel and makes the numbers shake. */
  .box dt,
  .box dd,
  .box .row-pct,
  .box .swatch {
    transition:
      color 0.15s,
      opacity 0.15s;
  }

  .box dl.hovering dt:not(.active),
  .box dl.hovering dd:not(.active),
  .box dl.hovering dd:not(.active) .row-pct {
    color: #4b5468;
  }

  .box dl.hovering dt:not(.active) .swatch {
    opacity: 0.4;
  }

  .box dd {
    margin: 0;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .row-pct {
    display: inline-block;
    min-width: 42px;
    color: var(--muted);
  }

  /* Best ways list */
  .ways {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 16px 18px 18px;
    position: relative;
  }

  .ways-head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }

  .ways-head h2 {
    margin: 0;
    font-size: 18px;
  }

  .modes {
    display: flex;
    gap: 6px;
  }

  .modes button {
    font: inherit;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 6px 14px;
    cursor: pointer;
  }

  .modes button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: white;
    font-weight: 600;
  }

  .note {
    margin: 10px 0 14px;
    font-size: 13px;
  }

  /* Crafting trees: the note, then its filter toggles on the right. */
  .tree-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0 16px;
  }

  .toggles {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 10px 0 14px;
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: inherit;
    font-size: 14px;
    color: var(--muted);
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: 6px;
    padding: 5px 12px 5px 8px;
    cursor: pointer;
    transition:
      background-color 0.15s,
      border-color 0.15s,
      color 0.15s;
  }

  .toggle:hover {
    border-color: var(--line-strong);
  }

  .toggle.on {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--text);
  }

  /* Categories, then the Dojo labs on a row of their own. */
  .filter-row {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: -4px 0 14px;
  }

  .categories {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .category {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: inherit;
    font-size: 13px;
    color: var(--muted);
    background: none;
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 3px 10px;
    cursor: pointer;
    transition:
      background-color 0.15s,
      border-color 0.15s,
      color 0.15s;
  }

  .category:hover {
    border-color: var(--line-strong);
    color: var(--text);
  }

  .category.on {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--text);
  }

  .category .count {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }






  .tick {
    display: inline-grid;
    place-items: center;
    width: 14px;
    height: 14px;
  }

  .shown {
    margin-left: 6px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  /* Always at least 2 per row (a window a third of the screen wide still shows two); 380px
     columns once there's room. */
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(380px, calc((100% - 12px) / 2)), 1fr));
    gap: 12px;
  }

  /* On a narrow card the details wrap under the picture. */
  .card {
    container-type: inline-size;
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    align-items: center;
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 8px 12px;
  }

  .pic {
    position: relative;
    flex: none;
    width: 96px;
    height: 78px;
  }

  .pic img,
  .pic .placeholder {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .xp-badge {
    position: absolute;
    left: 0;
    bottom: 0;
    font-size: 12px;
    font-weight: 700;
    padding: 1px 6px;
    border-radius: 4px;
    background: #070a10;
    border: 1px solid var(--line-strong);
  }

  .info {
    flex: 1 1 170px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  /* The title size sits on the row, so the name and the mastered icon scale together. */
  .name-row {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    font-size: 18px;
  }

  .name-row h3 {
    margin: 0;
    font-size: 1em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* The mastered wreath after the name, 1.5× the name as on Foundry cards. */
  .mastered-icon {
    flex: none;
    width: 1.5em;
    height: 1.5em;
    object-fit: contain;
  }

  .star {
    flex: none;
    width: 24px;
    height: 24px;
    padding: 2px;
    border: none;
    background: none;
    cursor: pointer;
  }

  .star svg {
    width: 100%;
    height: 100%;
    fill: none;
    stroke: var(--muted);
    stroke-width: 1.6;
  }

  .star.on svg {
    fill: var(--gold);
    stroke: var(--gold);
  }

  .detail {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    font-size: 15px;
  }

  @container (max-width: 290px) {
    .pic {
      margin: 0 auto;
    }

    .name-row {
      font-size: 16px;
    }

    .detail {
      font-size: 14px;
    }
  }

  .chip {
    font-size: 13px;
    font-weight: 600;
    padding: 2px 9px;
    border-radius: 4px;
    background: var(--surface);
  }

  .chip.owned {
    color: var(--good);
  }

  .chip.building {
    color: var(--accent);
  }

  .set-count b {
    font-size: 17px;
  }

  .set-bar {
    width: 90px;
    height: 8px;
    border-radius: 4px;
    background: var(--surface);
    overflow: hidden;
  }

  .set-bar span {
    display: block;
    height: 100%;
    background: var(--good);
  }

  .card.lift {
    position: relative;
    transition:
      border-color 0.15s,
      background-color 0.15s,
      box-shadow 0.15s,
      transform 0.15s;
  }

  .card.clickable {
    cursor: pointer;
  }

  /* Hover: a lift a little smaller than the Rivens page's. Easy cards lift too, while their XP
     shows on the rank bar. */
  .card.lift:hover,
  .card.clickable:focus-visible {
    border-color: var(--line-strong);
    background: var(--surface-hover);
    box-shadow: 0 8px 18px rgba(0, 0, 0, 0.45);
    transform: translateY(-3px) scale(1.015);
    z-index: 1;
  }

  .card.clickable:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .card.clickable:active {
    transform: translateY(-1px) scale(1.005);
  }

  /* The set's popup: relics to open and prices to buy, per missing part. */
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgba(0, 0, 0, 0.6);
  }

  .dialog {
    width: min(560px, 100%);
    max-height: 100%;
    overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    padding: 18px 20px;
    box-shadow: var(--shadow);
    animation: dialog-in 180ms cubic-bezier(0.23, 1, 0.32, 1);
  }

  /* The crafting tree: as wide as its constellation needs, centred. */
  .tree-dialog {
    width: auto;
    min-width: min(520px, 100%);
    max-width: min(1100px, 100%);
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
    margin-bottom: 14px;
  }

  .dialog-head h2 {
    margin: 0;
    font-size: 18px;
  }

  .dialog-head p {
    margin: 2px 0 0;
    font-size: 13px;
  }

  .dialog-pic {
    width: 64px;
    height: 52px;
    object-fit: contain;
  }

  .close {
    margin-left: auto;
    align-self: flex-start;
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    cursor: pointer;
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

  .needs {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }

  .needs > li {
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
  }

  .need-head {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .need-icon {
    position: relative;
    flex: none;
    width: 40px;
    height: 40px;
    border-radius: 50%;
    background: var(--surface);
    border: 2px solid var(--line-strong);
    display: grid;
    place-items: center;
  }

  .need-icon img {
    width: 30px;
    height: 30px;
    object-fit: contain;
  }

  .need-icon img.overlay {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 24px;
    height: 24px;
    transform: translate(-50%, -50%);
  }

  .need-name {
    flex: 1;
    min-width: 0;
    font-weight: 600;
  }

  /* With platinum: what to buy, the missing parts or the whole set when none is owned. */
  .needs > li.pick {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .pick-tag {
    margin-left: 8px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--accent);
    color: white;
    font-size: 11px;
    font-weight: 600;
    vertical-align: 1px;
  }

  .part-count {
    display: block;
    font-size: 12px;
    font-weight: 400;
  }

  .have {
    color: var(--good);
  }

  .dialog-sub {
    margin: 16px 0 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .need-price {
    display: flex;
    align-items: center;
    gap: 4px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .drops {
    list-style: none;
    margin: 8px 0 0 50px;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .drops li {
    display: flex;
    gap: 6px;
    align-items: baseline;
    padding: 3px 10px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--line);
    font-size: 13px;
  }

  .relic {
    font-weight: 600;
  }

  .chance {
    font-variant-numeric: tabular-nums;
    color: var(--muted);
  }

  .dialog-foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    margin-top: 14px;
    font-size: 13px;
  }

  .dialog-foot > span:last-child {
    display: flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
    font-size: 14px;
  }

  .sources.credits {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .credit-icon {
    width: 16px;
    height: 16px;
    object-fit: contain;
  }

  .sources {
    font-size: 13px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .gild-note {
    color: var(--accent);
  }

  .price {
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 700;
    font-size: 17px;
  }

  .plat-icon {
    width: 20px;
    height: 20px;
    object-fit: contain;
  }

  /* One row: each circle shrinks below its size when needed so a whole set fits the card. */
  .parts {
    list-style: none;
    margin: 0;
    padding: 0 7px 6px 0;
    display: flex;
    flex-wrap: nowrap;
    gap: 6px;
  }

  .parts li {
    position: relative;
    flex: 0 1 38px;
    min-width: 0;
    aspect-ratio: 1;
    border-radius: 50%;
    background: var(--surface);
    border: 2px solid var(--line-strong);
    display: grid;
    place-items: center;
  }

  /* From relics: bigger part icons. */
  .parts.big li {
    flex-basis: 48px;
  }

  .parts li.enough {
    border-color: var(--good);
  }

  .parts img,
  .parts .placeholder {
    width: 72%;
    height: 72%;
    object-fit: contain;
    border-radius: 50%;
  }

  .parts img.overlay {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 56%;
    height: 56%;
    transform: translate(-50%, -50%);
    border-radius: 0;
  }

  .badge {
    position: absolute;
    right: -6px;
    bottom: -6px;
    min-width: 18px;
    padding: 0 4px;
    border-radius: 9px;
    background: #070a10;
    border: 1px solid var(--line-strong);
    font-size: 10px;
    font-weight: 700;
    line-height: 15px;
    text-align: center;
  }

  .placeholder,
  img:global(.missing) {
    background: var(--line);
    color: transparent;
  }

  .total {
    position: sticky;
    bottom: 0;
    margin: 14px 0 0 auto;
    width: fit-content;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 14px;
    border-radius: 8px;
    background: var(--surface);
    border: 1px solid var(--line-strong);
    font-weight: 700;
    font-size: 16px;
  }

  .credit {
    font-size: 12px;
    margin-top: 14px;
  }

  .credit a {
    color: var(--muted);
  }
</style>
