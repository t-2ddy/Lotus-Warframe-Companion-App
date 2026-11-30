<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import { hideOnError, imageUrl } from "$lib/format";

  type Ingredient = { name: string; image: string | null; needed: number; owned: number | null };
  type Recipe = { ingredients: Ingredient[]; wikiSourced: boolean };

  let { path, name }: { path: string; name: string } = $props();
  let open = $state(false);
  let recipe = $state<Recipe | null>(null);
  let loading = $state(true);
  let failed = $state(false);

  $effect(() => {
    if (!open) return;

    const blueprintPath = path;
    let latest = 0;
    loading = true;
    failed = false;

    async function load() {
      const request = ++latest;
      try {
        const result = await invoke<Recipe | null>("get_blueprint_recipe", { path: blueprintPath });
        if (request !== latest) return;
        recipe = result;
        failed = false;
      } catch {
        if (request === latest) failed = true;
      } finally {
        if (request === latest) loading = false;
      }
    }

    const stop = listen("inventory-updated", load);
    void load();
    return () => {
      latest++;
      void stop.then((unlisten) => unlisten());
    };
  });
</script>

<details class="blueprint-recipe" name="inventory-blueprint-recipes" bind:open>
  <summary aria-label={`Ingredients for ${name}`}>
    Ingredients <ChevronRight size={16} strokeWidth={1.5} aria-hidden="true" />
  </summary>

  {#if open}
    {#if loading}
      <p role="status">Loading ingredients…</p>
    {:else if failed}
      <p role="status">Couldn't load ingredients</p>
    {:else if recipe}
      <table aria-label="Ingredients for one craft">
        <colgroup><col class="ingredient-column" /><col /></colgroup>
        <thead>
          <tr><th scope="col">One craft</th><th scope="col">Owned / needed</th></tr>
        </thead>
        <tbody>
          {#each recipe.ingredients as ingredient}
            {@const missing = ingredient.owned === null ? null : Math.max(0, ingredient.needed - ingredient.owned)}
            <tr>
              <th scope="row">
                <span class="ingredient">
                  <span class="ingredient-art">
                    {#if ingredient.image}
                      <img src={imageUrl(ingredient.image)} alt="" loading="lazy" decoding="async" onerror={hideOnError} />
                    {/if}
                  </span>
                  {ingredient.name}
                </span>
              </th>
              <td>
                {ingredient.owned?.toLocaleString() ?? "—"} / {ingredient.needed.toLocaleString()}
                <span class="status" class:missing={missing !== null && missing > 0}>
                  {#if missing === null}
                    Unknown
                  {:else if missing === 0}
                    Ready
                  {:else}
                    Missing {missing.toLocaleString()}
                  {/if}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if recipe.wikiSourced}
        <p>Recipe from the <a href="https://wiki.warframe.com/w/Module:Blueprints/data" target="_blank" rel="noreferrer">Warframe wiki</a> (CC BY-SA 3.0)</p>
      {/if}
    {:else}
      <p role="status">This blueprint has no ingredient data</p>
    {/if}
  {/if}
</details>

<style>
  details {
    align-self: stretch;
    margin-top: auto;
    border-top: 1px solid var(--line);
    text-align: left;
  }

  summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 36px;
    padding: 0 4px;
    border-radius: 4px;
    color: var(--muted);
    cursor: pointer;
    list-style: none;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  summary:hover, details[open] summary {
    color: var(--text);
  }

  summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  details[open] summary :global(svg) {
    transform: rotate(90deg);
  }

  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  .ingredient-column {
    width: 56%;
  }

  th, td {
    padding: 6px 4px;
    border-bottom: 1px solid var(--line);
  }

  th {
    font-weight: 500;
    text-align: left;
  }

  thead {
    font-size: 12px;
    color: var(--muted);
  }

  th:last-child, td {
    text-align: right;
  }

  td {
    overflow-wrap: anywhere;
  }

  .ingredient {
    display: flex;
    align-items: center;
    gap: 8px;
    overflow-wrap: anywhere;
  }

  .ingredient-art {
    flex: none;
    width: 24px;
    height: 24px;
  }

  .ingredient-art img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  p, .status {
    color: var(--muted);
    font-size: 12px;
  }

  .status {
    display: block;
  }

  .status.missing {
    color: color-mix(in srgb, var(--bad) 70%, var(--text));
  }

  p {
    margin: 8px 4px 0;
  }

  a {
    color: inherit;
  }
</style>
