<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import { onMount } from "svelte";
  import { dateTime, hideOnError, imageUrl } from "$lib/format";

  type Mode = "normal" | "steel";
  type Choice = {
    id: string;
    name: string;
    image: string | null;
    frame: { owned: boolean; mastered: boolean; subsumed: boolean } | null;
    variants: { name: string; installed: boolean }[] | null;
  };
  type Rotation = { account: string | null; activationMs: number; expiryMs: number } & Record<Mode, Choice[]>;
  type Picks = Record<Mode, string[]>;

  let rotation = $state<Rotation | null>(null);
  let mode = $state<Mode>("normal");
  let picks = $state<Picks>({ normal: [], steel: [] });
  let now = $state(Date.now());
  let loading = $state(true);
  let failed = $state(false);
  let storageFailed = $state(false);
  let request = 0;
  const active = $derived(rotation && now < rotation.expiryMs ? rotation : null);
  const limit = $derived(mode === "normal" ? 1 : 2);

  function key(value: Rotation | null) {
    return value ? `circuit.picks.${value.account ?? "uncaptured"}` : null;
  }

  function read(value: Rotation | null): Picks {
    const empty: Picks = { normal: [], steel: [] };
    const storageKey = key(value);
    if (!value || !storageKey) return empty;
    try {
      const saved = JSON.parse(localStorage.getItem(storageKey) ?? "null");
      if (saved?.activationMs !== value.activationMs) return empty;
      for (const track of ["normal", "steel"] as const) {
        if (!Array.isArray(saved[track])) continue;
        const valid = new Set(value[track].map((choice) => choice.id));
        empty[track] = Array.from(new Set<string>(saved[track].filter((id: string) => valid.has(id))))
          .slice(0, track === "normal" ? 1 : 2);
      }
    } catch {}
    return empty;
  }

  async function load() {
    const id = ++request;
    try {
      const next = await invoke<Rotation | null>("get_circuit");
      if (id !== request) return;
      if (key(next) !== key(rotation) || next?.activationMs !== rotation?.activationMs) {
        picks = read(next);
        storageFailed = false;
      }
      rotation = next;
      failed = false;
    } catch {
      if (id === request) failed = true;
    } finally {
      if (id === request) {
        loading = false;
        now = Date.now();
      }
    }
  }

  function pick(id: string) {
    const storageKey = key(active);
    if (!active || !storageKey) return;
    const selected = picks[mode];
    if (!selected.includes(id) && mode === "steel" && selected.length >= limit) return;
    picks[mode] = selected.includes(id) ? selected.filter((value) => value !== id)
      : mode === "normal" ? [id] : [...selected, id];
    try {
      localStorage.setItem(storageKey, JSON.stringify({ activationMs: active.activationMs, ...picks }));
      storageFailed = false;
    } catch {
      storageFailed = true;
    }
  }

  onMount(() => {
    void load();
    const off = listen("inventory-updated", load);
    const poll = setInterval(load, 60_000);
    const tick = setInterval(() => (now = Date.now()), 15_000);
    return () => {
      ++request;
      void off.then((stop) => stop());
      clearInterval(poll);
      clearInterval(tick);
    };
  });
</script>

<section aria-labelledby="circuit-heading">
  <header>
    <div>
      <h2 id="circuit-heading">This week in the Circuit</h2>
      {#if active}<p class="muted">Resets {dateTime(active.expiryMs)}</p>{/if}
    </div>
    {#if active}
      <div class="modes" role="group" aria-label="Circuit difficulty">
        <button aria-pressed={mode === "normal"} onclick={() => (mode = "normal")}>Normal</button>
        <button aria-pressed={mode === "steel"} onclick={() => (mode = "steel")}>Steel Path</button>
      </div>
    {/if}
  </header>

  {#if active}
    {#if active[mode].length}
      <div class="guidance muted">
        <span>{mode === "normal" ? "Plan one Warframe reward" : "Plan up to two adapters in order"}</span>
        <span>{active.account ? "Picks are saved in Lotus" : "Capture an inventory to see collection status"}</span>
      </div>
      <ul>
        {#each active[mode] as choice (choice.id)}
          {@const position = picks[mode].indexOf(choice.id)}
          <li>
            <div class="art">
              {#if choice.image}<img src={imageUrl(choice.image)} alt="" onerror={hideOnError} />{/if}
            </div>
            <div class="reward">
              <strong>{choice.name}{mode === "steel" ? " Incarnon Genesis" : ""}</strong>
              {#if active.account}
                <span class="muted">
                  {#if choice.frame}
                    {choice.frame.owned ? "Owned" : "Unowned"} · {choice.frame.mastered ? "Mastered" : "Unmastered"} · {choice.frame.subsumed ? "Subsumed" : "Not subsumed"}
                  {:else if choice.variants}
                    {#if choice.variants.length}
                      {choice.variants.map((variant) => variant.installed ? `${variant.name} (installed)` : variant.name).join(" · ")}
                    {:else}
                      No compatible weapon owned
                    {/if}
                  {:else}
                    Collection match unavailable
                  {/if}
                </span>
              {/if}
            </div>
            <button class="pick" aria-pressed={position >= 0}
              aria-label="{position >= 0 ? `Remove planned pick ${choice.name}${mode === 'steel' ? ` (Pick ${position + 1})` : ''}` : `Plan ${choice.name}`}"
              disabled={mode === "steel" && position < 0 && picks.steel.length >= limit}
              onclick={() => pick(choice.id)}>
              {#if position >= 0}<Check size={16} />{mode === "steel" ? `Pick ${position + 1}` : "Planned"}
              {:else}<Plus size={16} /> Plan{/if}
            </button>
          </li>
        {/each}
      </ul>
      {#if storageFailed}<p class="notice muted" role="status">Couldn’t save these picks to this device.</p>{/if}
    {:else}
      <p class="notice muted">No rewards listed for this difficulty.</p>
    {/if}
  {:else}
    <p class="notice muted" role="status">{loading ? "Loading the rotation…" : failed ? "Couldn’t load the rotation." : "No current rotation is available."}
      {#if failed}<button onclick={load}>Retry</button>{/if}
    </p>
  {/if}
</section>

<style>
  section { margin-bottom: 20px; border: 1px solid var(--line); background: var(--surface); border-radius: var(--radius); }
  header { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 12px; padding: 12px 16px; }
  header p { margin: 4px 0 0; }
  h2 { font-size: 17px; font-weight: 600; margin: 0; }
  .muted { color: var(--muted); font-size: 13px; }
  .modes { display: flex; gap: 4px; padding: 4px; background: var(--surface-2); border-radius: 8px; }
  .modes button { min-height: 28px; background: transparent; color: var(--muted); border-color: transparent; }
  .modes button[aria-pressed="true"] { color: var(--text); background: var(--surface-hover); border-color: var(--line-strong); }
  button { font: inherit; font-size: 13px; color: var(--text); background: var(--surface-2); border: 1px solid var(--line); border-radius: 6px; padding: 4px 8px; min-height: 32px; cursor: pointer; }
  button:hover:not(:disabled) { border-color: var(--line-strong); }
  .pick[aria-pressed="true"] { color: var(--text); border-color: var(--line-strong); }
  .pick[aria-pressed="true"] :global(svg) { color: var(--accent); }
  button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  button:disabled { opacity: .55; cursor: default; }
  .guidance { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 4px 12px; padding: 0 16px 8px; }
  .notice { margin: 0; padding: 8px 16px 12px; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; align-items: center; gap: 12px; border-top: 1px solid var(--line); padding: 8px 16px; }
  .art { aspect-ratio: 1; display: grid; place-items: center; }
  img { width: 100%; height: 100%; object-fit: contain; }
  .reward { display: grid; gap: 4px; overflow-wrap: anywhere; }
  .reward strong { font-weight: 600; }
  .pick { display: inline-flex; align-items: center; justify-content: center; gap: 4px; min-width: 84px; }
</style>
