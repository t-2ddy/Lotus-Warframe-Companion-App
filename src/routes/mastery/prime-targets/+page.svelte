<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import Check from "@lucide/svelte/icons/check";
  import { onMount } from "svelte";
  import { hideOnError, imageUrl } from "$lib/format";

  type Relic = { name: string; era: string; refinement: string; image: string | null; owned: number; chance: number | null };
  type Target = { path: string; name: string; setName: string; image: string | null; overlay: string | null; missing: number; relics: Relic[] };
  type Data = { account: string | null; targets: Target[] };
  type Fissure = { tag: string; node: string; planet: string; era: string; missionType: string; steelPath: boolean; activationMs: number; expiryMs: number };

  let data = $state<Data | null>(null);
  let fissures = $state<Fissure[] | null>(null);
  let selected = $state("");
  let selectedRelic = $state("");
  let query = $state("");
  let choice = $state("");
  let now = $state(Date.now());
  let accountError = $state(false);
  let fissureError = $state(false);
  let storageError = $state(false);
  let request = 0;
  let fissureRequest = 0;

  const storageKey = (account: string) => `prime-target.${account}`;
  const relicKey = (relic: Relic) => `${relic.name} ${relic.refinement}`;
  const goal = $derived(data?.targets.find((target) => target.path === selected));
  const options = $derived((data?.targets ?? []).filter((target) => target.missing > 0 && target.path !== selected
    && target.name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  const relic = $derived(goal?.relics.find((item) => relicKey(item) === selectedRelic) ?? goal?.relics[0]);
  const missions = $derived((fissures ?? [])
    .filter((mission) => relic && mission.activationMs <= now && now < mission.expiryMs
      && (mission.era === relic.era || mission.era === "Omnia"))
    .sort((a, b) => a.expiryMs - b.expiryMs));
  const probability = new Intl.NumberFormat(undefined, { maximumFractionDigits: 2 });

  async function loadTargets() {
    const id = ++request;
    try {
      const next = await invoke<Data>("get_prime_targets");
      if (id !== request) return;
      if (next.account !== data?.account) {
        selected = "";
        selectedRelic = "";
        query = "";
        choice = "";
        storageError = false;
        try { if (next.account) selected = localStorage.getItem(storageKey(next.account)) ?? ""; } catch {}
      }
      data = next;
      accountError = false;
    } catch { if (id === request) accountError = true; }
  }

  async function loadFissures() {
    const id = ++fissureRequest;
    try {
      const result = await invoke<Fissure[]>("get_fissures");
      if (id !== fissureRequest) return;
      fissures = result;
      now = Date.now();
      fissureError = false;
    } catch { if (id === fissureRequest) fissureError = true; }
  }

  function track(path: string) {
    if (!data?.account) return;
    selected = path;
    selectedRelic = "";
    query = "";
    choice = "";
    try {
      if (path) localStorage.setItem(storageKey(data.account), path);
      else localStorage.removeItem(storageKey(data.account));
      storageError = false;
    } catch { storageError = true; }
  }

  function remaining(ms: number) {
    const minutes = Math.max(1, Math.ceil((ms - now) / 60_000));
    return minutes >= 60 ? `${Math.floor(minutes / 60)}h ${minutes % 60}m` : `${minutes}m`;
  }

  onMount(() => {
    void loadTargets();
    void loadFissures();
    const off = listen("inventory-updated", loadTargets);
    const poll = setInterval(loadFissures, 60_000);
    const tick = setInterval(() => (now = Date.now()), 15_000);
    return () => {
      ++request;
      ++fissureRequest;
      void off.then((stop) => stop());
      clearInterval(poll);
      clearInterval(tick);
    };
  });
</script>

<a class="back" href="/mastery"><ArrowLeft size={16} /> Mastery Helper</a>
<h1>Prime Targets</h1>
<p class="muted intro">Find an owned relic and an active Fissure for a missing Prime part</p>

{#if accountError}
  <p class="muted" role="status">{data ? "Couldn’t refresh your inventory. These counts are from the last load." : "Couldn’t load your inventory."}
    <button onclick={loadTargets}>Retry</button>
  </p>
{/if}

{#if data?.account}
  <section class="target" aria-labelledby="target-heading">
    <header>
      <h2 id="target-heading">Target part</h2>
      <form onsubmit={(event) => {
        event.preventDefault();
        if (options.some((target) => target.path === choice)) track(choice);
      }}>
        <input type="search" aria-label="Find a missing Prime part" placeholder="Search Prime parts"
          bind:value={query} oninput={() => (choice = "")} />
        <select aria-label="Prime part to track" bind:value={choice}>
          <option value="">{options.length ? "Choose a missing part" : "No matching parts"}</option>
          {#each options as target (target.path)}<option value={target.path}>{target.name}</option>{/each}
        </select>
        <button type="submit" disabled={!choice}>Track</button>
      </form>
    </header>

    {#if goal}
      <div class="target-row">
        <div class="art">
          {#if goal.image}<img src={imageUrl(goal.image)} alt="" onerror={hideOnError} />{/if}
          {#if goal.overlay}<img class="layer" src={imageUrl(goal.overlay)} alt="" onerror={hideOnError} />{/if}
        </div>
        <div class="label">
          <strong>{goal.name}</strong>
          {#if goal.missing}
            <span class="muted">{#if !goal.name.includes(goal.setName)}{goal.setName} · {/if}{goal.missing.toLocaleString()} missing</span>
          {:else}<span class="acquired"><Check size={16} /> Part acquired</span>{/if}
        </div>
        <button onclick={() => track("")}>Clear target</button>
      </div>
    {:else if selected}
      <p class="empty muted">The saved target is unavailable in the current item catalog. <button onclick={() => track("")}>Clear target</button></p>
    {/if}
    {#if storageError}<p class="empty muted" role="status">Couldn’t save the target to this device.</p>{/if}
  </section>

  {#if goal && goal.missing > 0}
    <div class="board">
      <section aria-labelledby="relics-heading">
        <header>
          <h2 id="relics-heading">Your relics</h2>
          {#if goal.relics.length}<p class="muted">Drop chance per relic</p>{/if}
        </header>
        {#if goal.relics.length}
          <ul>
            {#each goal.relics as item (relicKey(item))}
              <li>
                <button class="relic" aria-pressed={relicKey(item) === (relic && relicKey(relic))}
                  onclick={() => (selectedRelic = relicKey(item))}>
                  <span class="art">
                    <img src={item.image ? imageUrl(item.image) : `/icons/relics/${item.era.toLowerCase()}.png`} alt="" loading="lazy" onerror={hideOnError} />
                  </span>
                  <span class="label">
                    <strong>{item.name}</strong>
                    <span class="muted">{item.refinement} · {item.owned.toLocaleString()} owned</span>
                  </span>
                  <span class="chance">{item.chance === null ? "Unknown" : `${probability.format(item.chance)}%`}</span>
                </button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="empty muted">None of your captured relics drop this part.</p>
        {/if}
      </section>

      <section aria-labelledby="missions-heading">
        <header>
          <h2 id="missions-heading">Live Fissures</h2>
          {#if relic}<p class="muted" aria-live="polite">{relic.name} {relic.refinement} · {relic.era} or Omnia</p>{/if}
        </header>
        {#if fissureError}
          <p class="empty muted" role="status">Couldn’t refresh live Fissures. <button onclick={loadFissures}>Retry</button></p>
        {/if}
        {#if missions.length}
          <ul>
            {#each missions as mission}
              <li class="mission">
                <div class="label">
                  <strong>{mission.node}{mission.planet ? ` · ${mission.planet}` : ""}</strong>
                  <span class="muted">{mission.era} · {mission.missionType} · {mission.steelPath ? "Steel Path" : "Normal"}</span>
                </div>
                <span class="time">{remaining(mission.expiryMs)}</span>
              </li>
            {/each}
          </ul>
        {:else if !relic}
          <p class="empty muted">A matching relic is needed to show missions.</p>
        {:else if fissures}
          <p class="empty muted">No compatible Fissures are active.</p>
        {:else if !fissureError}
          <p class="empty muted">Loading live Fissures…</p>
        {/if}
      </section>
    </div>
  {/if}
{:else if data}
  <p class="muted">Capture your inventory to see missing parts and relics you own.</p>
{:else if !accountError}
  <p class="muted" role="status">Loading Prime parts…</p>
{/if}

<style>
  .back { display: inline-flex; align-items: center; gap: 4px; color: var(--accent); font-size: 13px; }
  h1 { margin: 8px 0 4px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .intro { margin: 0 0 16px; }
  .muted { color: var(--muted); font-size: 13px; }
  .target { margin-bottom: 16px; }
  .board { display: grid; gap: 16px; align-items: start; }
  @media (min-width: 1024px) {
    .board { grid-template-columns: minmax(0, 4fr) minmax(0, 5fr); }
  }
  section { min-width: 0; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius); }
  header { padding: 12px 16px; }
  header p { margin: 4px 0 0; }
  form { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto; gap: 8px; margin-top: 12px; }
  input, select, button { min-width: 0; min-height: 32px; border: 1px solid var(--line); border-radius: 6px; background: var(--surface-2); color: var(--text); font: inherit; font-size: 13px; padding: 4px 8px; }
  button { cursor: pointer; }
  button:hover:not(:disabled) { border-color: var(--line-strong); }
  :is(button, input, select, a):focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  button:disabled { opacity: .55; cursor: default; }
  ul { list-style: none; padding: 0; margin: 0; }
  li, .target-row, .empty { border-top: 1px solid var(--line); }
  .target-row, .relic, .mission { display: grid; align-items: center; gap: 8px; padding: 8px 16px; }
  .target-row, .relic { grid-template-columns: 40px minmax(0, 1fr) auto; }
  .mission { grid-template-columns: minmax(0, 1fr) auto; box-sizing: content-box; min-height: 40px; }
  .art { position: relative; display: block; width: 40px; height: 40px; }
  .art img { width: 100%; height: 100%; object-fit: contain; }
  .art .layer { position: absolute; inset: 0; }
  .label { display: grid; gap: 4px; overflow-wrap: anywhere; }
  strong { font-weight: 600; }
  .acquired { display: flex; align-items: center; gap: 4px; color: var(--good); font-size: 13px; }
  .relic { width: 100%; text-align: start; background: none; border: 0; border-radius: 0; }
  .relic:hover { background: var(--surface-2); }
  .relic[aria-pressed="true"] { background: var(--surface-2); box-shadow: inset 2px 0 var(--accent); }
  .relic:focus-visible { outline-offset: -2px; }
  .chance, .time { font-size: 13px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .relic[aria-pressed="true"] .chance { color: var(--text); }
  .empty { margin: 0; padding: 12px 16px; }
  @media (max-width: 630px) {
    form { grid-template-columns: minmax(0, 1fr) auto; }
    form input { grid-column: 1 / -1; }
  }
</style>
