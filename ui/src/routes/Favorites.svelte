<script lang="ts">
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

  async function saveTarget(f: Favorite, raw: string) {
    const n = raw.trim() === "" ? null : Math.max(1, Math.floor(Number(raw)));
    if (n !== null && !Number.isFinite(n)) return;
    await api.setTargetPrice(f.slug, f.rank_mode, n);
    f.target_price = n;
    showToast(n === null ? "Aviso desactivado" : `Te aviso si baja de ${n} p`);
  }

  async function remove(f: Favorite) {
    await api.toggleFavorite(f.slug, f.rank_mode);
    favs = favs?.filter((x) => x !== f) ?? null;
    showToast("Quitado de favoritos");
  }

  const rankLabel = (f: Favorite) => (f.rank_mode === "Max" ? "Maxeado" : f.rank_mode === "Lowest" ? "Rango 0" : null);
</script>

<section class="wrap">
  <h1>Favoritos</h1>
  {#if error}<p class="muted">{error}</p>{/if}
  {#if favs === null}
    <p class="muted">Buscando los precios actuales…</p>
  {:else if !favs.length}
    <div class="empty">
      <p class="t">Todavía no tienes favoritos</p>
      <p>Abre un artículo y toca la estrella. Luego puedes pedir que te avise cuando baje de un precio.</p>
      <button class="btn" onclick={() => go({ name: "search" })}>Buscar un artículo</button>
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
            <span class="muted small">Más barato ahora</span>
            <Price value={f.lowest_price} />
          </div>
          <label class="field target">
            Avísame si baja de
            <span class="with-unit">
              <input
                class="input num"
                type="number"
                min="1"
                inputmode="numeric"
                value={f.target_price ?? ""}
                placeholder="Sin aviso"
                onchange={(e) => saveTarget(f, e.currentTarget.value)}
              />
              <span class="unit">p</span>
            </span>
          </label>
          <button class="btn ghost" onclick={() => remove(f)} aria-label="Quitar {f.name} de favoritos" title="Quitar de favoritos">
            <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
          </button>
        </li>
      {/each}
    </ul>
    <p class="muted small foot">Los avisos se revisan en segundo plano mientras la app está abierta en la bandeja.</p>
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
    grid-template-columns: 1fr auto 168px auto;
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
  .with-unit {
    display: flex;
    align-items: center;
    gap: var(--s1);
  }
  .with-unit .input {
    width: 100%;
  }
  .unit {
    color: var(--muted);
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: var(--t-xs);
  }
  .foot {
    margin-top: var(--s4);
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
