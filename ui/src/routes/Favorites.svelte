<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { api, errorText } from "../lib/api";
  import { go, showToast } from "../lib/nav.svelte";
  import type { Favorite } from "../lib/types";
  import Thumb from "../components/Thumb.svelte";
  import Price from "../components/Price.svelte";

  let favs = $state<Favorite[] | null>(null);
  let error = $state<string | null>(null);

  async function load() {
    try {
      favs = await api.favorites();
    } catch (e) {
      error = errorText(e);
      favs = [];
    }
  }
  onMount(load);

  async function remove(f: Favorite) {
    await api.toggleFavorite(f.slug, f.rank_mode);
    favs = favs?.filter((x) => x !== f) ?? null;
    showToast(tr("Quitado de favoritos", "Removed from favorites"));
  }

  const rankLabel = (f: Favorite) => (f.rank_mode === "Max" ? tr("Maxeado", "Maxed") : f.rank_mode === "Lowest" ? tr("Rango 0", "Rank 0") : null);
</script>

<section class="wrap">
  <h1>{tr("Favoritos", "Favorites")}</h1>
  {#if error}<p class="muted">{error}</p>{/if}
  {#if favs === null}
    <p class="muted">{tr("Buscando los precios actuales…", "Getting current prices…")}</p>
  {:else if !favs.length}
    <div class="empty">
      <p class="t">{tr("Todavía no tienes favoritos", "No favorites yet")}</p>
      <p>{tr("Abre un artículo y toca la estrella para guardarlo acá con su precio actual.", "Open an item and tap the star to keep it here with its current price.")}</p>
      <button class="btn" onclick={() => go({ name: "search" })}>{tr("Buscar un artículo", "Search for an item")}</button>
    </div>
  {:else}
    <ul>
      {#each favs as f (f.slug + f.rank_mode)}
        <li class="fav">
          <button class="open" onclick={() => go({ name: "item", slug: f.slug })}>
            <Thumb src={f.thumb_url} size={44} />
            <span class="names">
              <span class="name">{f.name}</span>
              {#if rankLabel(f)}<span class="muted">{rankLabel(f)}</span>{/if}
            </span>
          </button>
          <div class="now">
            <span class="muted small">{tr("Más barato ahora", "Cheapest now")}</span>
            <Price value={f.lowest_price} />
          </div>
          <button class="btn ghost" onclick={() => remove(f)} aria-label={tr(`Quitar ${f.name} de favoritos`, `Remove ${f.name} from favorites`)} title={tr("Quitar de favoritos", "Remove from favorites")}>
            <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .wrap {
    padding: var(--s5) var(--s6) var(--s6);
    max-width: 1100px;
  }
  h1 {
    margin: 0 0 var(--s4);
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .fav {
    display: grid;
    grid-template-columns: 1fr auto auto;
    align-items: center;
    gap: var(--s4);
    padding: var(--s3) 0;
    border-bottom: 1px solid var(--line);
  }
  .open {
    display: flex;
    align-items: center;
    gap: var(--s3);
    min-width: 0;
    border: 0;
    background: none;
    text-align: left;
    padding: 0;
  }
  .names {
    display: flex;
    flex-direction: column;
  }
  .name {
    font-weight: 500;
  }
  .now {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--t-xs);
  }
  .empty {
    color: var(--muted);
    max-width: 52ch;
  }
  .empty .t {
    color: var(--text);
    font: 600 var(--t-lg) / 1.3 var(--font-display);
    margin: 0 0 var(--s2);
  }
</style>
