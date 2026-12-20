<script lang="ts">
  import { tr, i18n } from "../lib/i18n.svelte";
  import { api } from "../lib/api";
  import { go, searchState } from "../lib/nav.svelte";
  import type { SearchResult } from "../lib/types";
  import ItemCard from "../components/ItemCard.svelte";
  import RotationsSummary from "../components/RotationsSummary.svelte";

  let { loading }: { loading: boolean } = $props();
  let results = $state<SearchResult[]>([]);
  let recents = $state<SearchResult[]>([]);
  let active = $state(0);
  let pending = $state(false);
  let seq = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const q = $derived(searchState.query.trim());
  const list = $derived(q ? results : recents);


  $effect(() => {
    const query = q;
    loading; // vuelve a buscar cuando termina de cargar el catálogo
    i18n.lang; // y cuando cambia el idioma (nombres en el otro idioma)
    clearTimeout(timer);
    const mine = ++seq;
    if (!query) {
      results = [];
      pending = false;
      api.recents().then((r) => (recents = r));
      return;
    }
    pending = true;
    timer = setTimeout(async () => {
      const found = await api.search(query);
      if (mine !== seq) return; // llegó tarde: ya hay otra búsqueda en curso
      results = found;
      active = 0;
      pending = false;
    }, 80);
  });

  function open(slug: string) {
    api.pushRecent(slug);
    go({ name: "item", slug });
  }

  function onKey(e: KeyboardEvent) {
    if (!list.length) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      active = (active + 1) % list.length;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      active = (active - 1 + list.length) % list.length;
    } else if (e.key === "Enter") {
      e.preventDefault();
      open(list[active].slug);
    }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if q}
  <section class="page">
    <h2>{tr(`Resultados para “${q}”`, `Results for “${q}”`)}</h2>
    {#if !results.length && pending}
      <div class="grid">{#each Array(9) as _}<div class="sk"></div>{/each}</div>
    {:else if !results.length}
      <div class="empty">
        <p class="t">{tr(`No hay artículos que coincidan con “${q}”`, `No items match “${q}”`)}</p>
        <p>{tr("Prueba con otra parte del nombre, en inglés o en español.", "Try another part of the name, in English or Spanish.")}</p>
      </div>
    {:else}
      <ul class={["grid", { stale: pending }]} role="listbox" aria-label={tr("Resultados", "Results")}>
        {#each results as r, i (r.slug)}
          <li role="option" aria-selected={i === active}><ItemCard {r} active={i === active} onopen={() => open(r.slug)} /></li>
        {/each}
      </ul>
    {/if}
  </section>
{:else}
  <div class="home">
    <section class="main-col">
      <h2>{tr("Recientes", "Recent")}</h2>
      {#if loading && !recents.length}
        <div class="grid">{#each Array(6) as _}<div class="sk"></div>{/each}</div>
      {:else if !recents.length}
        <div class="empty">
          <p class="t">{tr("Escribe el nombre de un artículo arriba", "Type an item name above")}</p>
          <p>{tr("Sirve en inglés o en español, con o sin tildes. Lo que abras va a aparecer acá para volver rápido.", "English or Spanish both work. Items you open show up here so you can get back to them quickly.")}</p>
        </div>
      {:else}
        <ul class="grid" role="listbox" aria-label={tr("Recientes", "Recent")}>
          {#each recents as r, i (r.slug)}
            <li role="option" aria-selected={i === active}><ItemCard {r} active={i === active} onopen={() => open(r.slug)} /></li>
          {/each}
        </ul>
      {/if}
    </section>

    <aside class="side-col">
      <RotationsSummary />
    </aside>
  </div>
{/if}

<style>
  .page {
    padding: var(--s5) var(--s6) var(--s6);
  }
  .home {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s6);
    padding: var(--s5) var(--s6) var(--s6);
  }
  h2 {
    margin: 0 0 var(--s3);
    font: 600 var(--t-lg) / 1.3 var(--font-display);
  }
  .grid {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: var(--s3);
  }
  .stale {
    opacity: 0.6;
  }
  .empty {
    padding: var(--s5) 0;
    color: var(--muted);
    max-width: 52ch;
  }
  .empty p {
    margin: 0 0 var(--s2);
  }
  .empty .t {
    color: var(--text);
    font: 600 var(--t-lg) / 1.3 var(--font-display);
  }
  .sk {
    height: 82px;
    border-radius: var(--r-md);
    background: linear-gradient(90deg, var(--deep), var(--raised), var(--deep));
    background-size: 200% 100%;
    animation: shimmer 1.2s linear infinite;
  }
  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
  @media (max-width: 1100px) {
    .home {
      grid-template-columns: 1fr;
    }
  }
</style>
