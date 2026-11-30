<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { hideOnError, imageUrl } from "$lib/format";

  type Ingredient = { name: string; image: string | null; needed: number; owned: number | null };
  type Recipe = { ingredients: Ingredient[] };

  let { path, name }: { path: string; name: string } = $props();
  let recipe = $state<Recipe | null>(null);
  let loading = $state(true);
  let failed = $state(false);

  onMount(() => {
    let latest = 0;

    async function load() {
      const request = ++latest;
      try {
        const result = await invoke<Recipe | null>("get_blueprint_recipe", { path });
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

<section class="blueprint-recipe" id="inventory-blueprint-recipe" aria-labelledby="inventory-blueprint-recipe-title">
  <header>
    <h3 id="inventory-blueprint-recipe-title">{name}</h3>
    <p>Ingredients for one craft</p>
  </header>
  <div class="recipe-contents">
    {#if loading}
      <p role="status">Loading ingredients…</p>
    {:else if failed}
      <p role="status">Couldn't load ingredients</p>
    {:else if recipe}
      <table aria-label="Ingredients for one craft">
        <colgroup><col class="ingredient-column" /><col /></colgroup>
        <thead>
          <tr><th scope="col">Ingredient</th><th scope="col">Have / need</th></tr>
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
    {:else}
      <p role="status">This blueprint has no ingredient data</p>
    {/if}
  </div>
</section>

<style>
  .blueprint-recipe {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
    gap: 16px;
    padding: 16px;
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
  }

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  header p {
    margin-top: 4px;
  }

  @media (max-width: 900px) {
    .blueprint-recipe {
      grid-template-columns: minmax(0, 1fr);
      gap: 8px;
    }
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
    padding: 6px 8px;
    border-bottom: 1px solid var(--line);
  }

  tbody tr:last-child > * {
    border-bottom: 0;
  }

  th {
    font-weight: 500;
    text-align: left;
  }

  thead {
    font-size: 12px;
    color: var(--muted);
  }

  thead th:first-child {
    padding-left: 40px;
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
    margin: 0;
  }
</style>
