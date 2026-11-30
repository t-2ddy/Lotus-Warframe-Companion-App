<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount, type Snippet } from "svelte";
  import X from "@lucide/svelte/icons/x";
  import { hideOnError, imageUrl } from "$lib/format";

  type Ingredient = { name: string; image: string | null; needed: number; owned: number | null };
  type Recipe = { ingredients: Ingredient[]; wikiSourced: boolean };

  let { path, name, artwork, onclose }: { path: string; name: string; artwork: Snippet; onclose: () => void } = $props();
  let dialog: HTMLDialogElement;
  let recipe = $state<Recipe | null>(null);
  let loading = $state(true);
  let failed = $state(false);
  const ready = $derived(recipe?.ingredients.filter(({ owned, needed }) => owned !== null && owned >= needed).length ?? 0);

  onMount(() => {
    dialog.showModal();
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
      stop.then((unlisten) => unlisten());
    };
  });
</script>

<dialog bind:this={dialog} {onclose} aria-labelledby="blueprint-ingredients-title">
  <header>
    {@render artwork()}
    <div class="heading">
      <h2 id="blueprint-ingredients-title">{name}</h2>
      {#if recipe && !failed}
        <p>{ready} of {recipe.ingredients.length} ingredients ready for one craft</p>
      {:else}
        <p>Ingredients for one craft</p>
      {/if}
    </div>
    <button class="close" type="button" aria-label="Close" onclick={() => dialog.close()}>
      <X size={16} strokeWidth={1.5} aria-hidden="true" />
    </button>
  </header>

  {#if loading}
    <p class="message" role="status">Loading ingredients…</p>
  {:else if failed}
    <p class="message" role="status">Couldn't load ingredients</p>
  {:else if recipe}
    <div class="recipe">
      <table>
        <thead>
          <tr><th scope="col">Ingredient</th><th scope="col">Owned</th><th scope="col">Needed</th><th scope="col">Status</th></tr>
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
              <td>{ingredient.owned?.toLocaleString() ?? "—"}</td>
              <td>{ingredient.needed.toLocaleString()}</td>
              <td class:missing={missing !== null && missing > 0} class="status">
                {#if missing === null}
                  Unknown
                {:else if missing === 0}
                  Ready
                {:else}
                  Missing {missing.toLocaleString()}
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if recipe.wikiSourced}
        <p class="source">Recipe from the <a href="https://wiki.warframe.com/w/Module:Blueprints/data" target="_blank" rel="noreferrer">Warframe wiki</a> (CC BY-SA 3.0)</p>
      {/if}
    </div>
  {:else}
    <p class="message" role="status">This blueprint has no ingredient data</p>
  {/if}
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: min(600px, calc(100% - 32px));
    max-height: calc(100% - 32px);
    padding: 0;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: 12px;
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.6);
  }

  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px;
    background: var(--surface-2);
    border-bottom: 1px solid var(--line);
  }

  .heading {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  h2, p {
    margin: 0;
  }

  h2 {
    font-size: 20px;
    font-weight: 600;
    line-height: 24px;
  }

  p {
    color: var(--muted);
  }

  .close {
    display: grid;
    place-items: center;
    align-self: start;
    flex: none;
    width: 32px;
    height: 32px;
    padding: 0;
    cursor: pointer;
    color: var(--muted);
    background: transparent;
    border: 0;
    border-radius: 4px;
  }

  .close:hover {
    color: var(--text);
    background: var(--surface-hover);
  }

  .close:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .recipe, .message {
    padding: 12px 16px 16px;
  }

  .recipe {
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }

  th, td {
    padding: 8px;
    border-bottom: 1px solid var(--line);
    text-align: right;
  }

  th:first-child {
    text-align: left;
  }

  thead th {
    color: var(--muted);
    font-size: 12px;
    font-weight: 500;
  }

  thead th:first-child {
    padding-left: 44px;
  }

  tbody th {
    font-weight: 500;
  }

  .ingredient {
    display: flex;
    align-items: center;
    gap: 8px;
    overflow-wrap: anywhere;
  }

  .ingredient-art {
    flex: none;
    width: 28px;
    height: 28px;
  }

  .ingredient-art img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .status {
    color: var(--muted);
    font-size: 13px;
  }

  .status.missing {
    color: color-mix(in srgb, var(--bad) 70%, var(--text));
  }

  .source {
    margin-top: 12px;
    font-size: 12px;
  }

  a {
    color: inherit;
  }
</style>
