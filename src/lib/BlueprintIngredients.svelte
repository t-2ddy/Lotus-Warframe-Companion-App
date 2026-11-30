<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";

  type Ingredient = { name: string; needed: number; owned: number | null };
  type Recipe = { ingredients: Ingredient[]; wikiSourced: boolean };

  let { path, name, onclose }: { path: string; name: string; onclose: () => void } = $props();
  let dialog: HTMLDialogElement;
  let recipe = $state<Recipe | null>(null);
  let loading = $state(true);
  let failed = $state(false);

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
    <div>
      <h2 id="blueprint-ingredients-title">{name}</h2>
      <p>Ingredients for one craft</p>
    </div>
    <button type="button" onclick={() => dialog.close()}>Close</button>
  </header>

  {#if loading}
    <p role="status">Loading ingredients…</p>
  {:else if failed}
    <p role="status">Couldn't load the ingredients.</p>
  {:else if recipe}
    <table>
      <thead>
        <tr><th scope="col">Ingredient</th><th scope="col">Owned</th><th scope="col">Needed</th><th scope="col">Status</th></tr>
      </thead>
      <tbody>
        {#each recipe.ingredients as ingredient}
          <tr>
            <th scope="row">{ingredient.name}</th>
            <td>{ingredient.owned?.toLocaleString() ?? "—"}</td>
            <td>{ingredient.needed.toLocaleString()}</td>
            <td class:have={ingredient.owned !== null && ingredient.owned >= ingredient.needed}>
              {#if ingredient.owned === null}
                Unknown
              {:else if ingredient.owned >= ingredient.needed}
                Have enough
              {:else}
                Missing {(ingredient.needed - ingredient.owned).toLocaleString()}
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if recipe.wikiSourced}
      <p class="source">Recipe data from the <a href="https://wiki.warframe.com/w/Module:Blueprints/data" target="_blank" rel="noreferrer">Warframe wiki</a> (CC BY-SA 3.0).</p>
    {/if}
  {:else}
    <p role="status">No ingredient data available for this blueprint.</p>
  {/if}
</dialog>

<style>
  dialog {
    width: min(560px, calc(100% - 48px));
    max-height: calc(100% - 48px);
    padding: 18px 20px;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
  }

  dialog::backdrop {
    background: rgba(0, 0, 0, 0.6);
  }

  header {
    display: flex;
    align-items: start;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 16px;
  }

  h2, p {
    margin: 0;
  }

  p {
    color: var(--muted);
  }

  button {
    cursor: pointer;
    font: inherit;
    color: inherit;
    background: var(--surface-2);
    border: 1px solid var(--line-strong);
    border-radius: 6px;
    padding: 6px 12px;
  }

  button:hover {
    background: var(--surface-hover);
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
  }

  td.have {
    color: var(--good);
  }

  .source {
    margin-top: 12px;
    font-size: 12px;
  }

  a {
    color: inherit;
  }
</style>
