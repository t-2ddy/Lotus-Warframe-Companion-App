<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { hideOnError, imageUrl } from "$lib/format";

  type Ingredient = { name: string; image: string | null; needed: number; owned: number | null };
  type Recipe = { ingredients: Ingredient[]; required_rank: number; player_rank: number | null };

  let { path }: { path: string } = $props();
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

<section class="blueprint-recipe" aria-labelledby="inventory-ingredients-title">
  <h3 id="inventory-ingredients-title">Ingredients</h3>
  {#if loading}
    <p role="status">Loading ingredients…</p>
  {:else if failed}
    <p role="status">Couldn't load ingredients</p>
  {:else if recipe}
    {#if recipe.required_rank > 0 && (recipe.player_rank === null || recipe.player_rank < recipe.required_rank)}
      <p class="rank">
        {recipe.player_rank === null
          ? `Requires Mastery Rank ${recipe.required_rank}`
          : `Requires Mastery Rank ${recipe.required_rank} · Yours ${recipe.player_rank}`}
      </p>
    {/if}
    <table aria-label="Ingredients for one craft">
      <colgroup><col class="ingredient-column" /><col /></colgroup>
      <thead>
        <tr><th scope="col">Per craft</th><th scope="col">Owned / Required</th></tr>
      </thead>
      <tbody>
        {#each recipe.ingredients as ingredient}
          {@const missing = ingredient.owned === null ? null : Math.max(0, ingredient.needed - ingredient.owned)}
          <tr>
            <th scope="row">
              <span class="ingredient">
                <span class="ingredient-art">
                  {#if ingredient.name === "Credits"}
                    <img src="/icons/credits.png" alt="" />
                  {:else if ingredient.image}
                    <img src={imageUrl(ingredient.image)} alt="" decoding="async" onerror={hideOnError} />
                  {/if}
                </span>
                {ingredient.name}
              </span>
            </th>
            <td>
              {ingredient.owned?.toLocaleString() ?? "—"} / {ingredient.needed.toLocaleString()}
              {#if missing === null}
                <span class="status">Ownership unknown</span>
              {:else if missing > 0}
                <span class="status missing">{missing.toLocaleString()} short</span>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p role="status">This blueprint has no ingredient data</p>
  {/if}
</section>

<style>
  /* Heading matches the item popup's section titles. */
  h3 {
    margin: 16px 0 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .rank { margin: 0 0 8px; }

  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  .ingredient-column {
    width: 60%;
  }

  th, td {
    padding: 8px 0;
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

  thead th:last-child, td {
    text-align: right;
  }

  td {
    padding-left: 8px;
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
