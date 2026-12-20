<script lang="ts">
  import { tr, i18n } from "../lib/i18n.svelte";
  import { api, errorText, fmt } from "../lib/api";
  import { back, go, showToast, toastOnNextShow, orderFilters, refreshCartCount } from "../lib/nav.svelte";
  import type { Item, OrderRow, RankMode, StatusFilter } from "../lib/types";
  import Thumb from "../components/Thumb.svelte";
  import StatusDot from "../components/StatusDot.svelte";
  import Price from "../components/Price.svelte";
  import SetComparePanel from "../components/SetComparePanel.svelte";
  import ErrorBanner from "../components/ErrorBanner.svelte";
  import StatusFilterBar from "../components/StatusFilterBar.svelte";
  import OrderPanel from "../components/OrderPanel.svelte";

  let { slug }: { slug: string } = $props();

  let item = $state<Item | null>(null);
  let orders = $state<OrderRow[] | null>(null);
  let onlyMaxed = $state(false);
  let cardFailed = $state(false);
  let filtersH = $state(0);
  let pickedRank = $state<number | null>(null);
  const ranks = $derived(item?.effect?.ranks ?? []);
  const shownRank = $derived(
    pickedRank ?? (onlyMaxed ? Math.max(0, ranks.length - 1) : 0),
  );
  let minPrice = $state<number | null>(null);
  let maxPrice = $state<number | null>(null);
  let fav = $state(false);
  let error = $state<string | null>(null);
  let busy = $state<string | null>(null);
  let seq = 0;
  let priceTimer: ReturnType<typeof setTimeout> | undefined;

  const rankMode = $derived<RankMode | null>(item?.is_ranked ? (onlyMaxed ? "Max" : "Lowest") : null);

  async function loadOrders(force = false) {
    const mine = ++seq;
    orders = null;
    error = null;
    try {
      const rows = await api.orders(slug, orderFilters.status, minPrice, maxPrice, force, orderFilters.kind);
      if (mine === seq) orders = rows;
    } catch (e) {
      if (mine !== seq) return;
      error = errorText(e);
      orders = [];
    }
  }

  $effect(() => {
    (async () => {
      try {
        item = await api.item(slug);
        onlyMaxed = await api.getOnlyMaxed();
        loadOrders();
      } catch (e) {
        error = errorText(e);
      }
    })();
  });

  $effect(() => {
    if (item) api.isFavorite(slug, rankMode).then((v) => (fav = v));
  });

  async function toggleMaxed() {
    onlyMaxed = !onlyMaxed;
    await api.setOnlyMaxed(onlyMaxed);
    loadOrders();
  }

  function setKind(k: "sell" | "buy") {
    if (orderFilters.kind === k) return;
    orderFilters.kind = k;
    loadOrders();
  }

  async function refresh() {
    await loadOrders(true);
    if (orders && !error) showToast(orderFilters.kind === "sell" ? tr("Vendedores actualizados", "Sellers refreshed") : tr("Compradores actualizados", "Buyers refreshed"));
  }

  function setStatus(v: StatusFilter) {
    orderFilters.status = v;
    loadOrders();
  }

  function parsePrice(raw: string): number | null {
    const n = Math.floor(Number(raw));
    return raw.trim() === "" || !Number.isFinite(n) || n < 0 ? null : n;
  }

  function onPrice(which: "min" | "max", raw: string) {
    if (which === "min") minPrice = parsePrice(raw);
    else maxPrice = parsePrice(raw);
    clearTimeout(priceTimer);
    priceTimer = setTimeout(loadOrders, 300);
  }

  async function toggleFav() {
    fav = await api.toggleFavorite(slug, rankMode);
    showToast(fav ? tr("Agregado a favoritos", "Added to favorites") : tr("Quitado de favoritos", "Removed from favorites"));
  }

  async function buy(o: OrderRow) {
    busy = o.order_id;
    try {
      const hidden = await api.copyWhisper(slug, o.order_id);
      const msg = tr(`Mensaje para ${o.seller} copiado: pégalo en el chat del juego`, `Message to ${o.seller} copied: paste it in the game chat`);
      if (hidden) toastOnNextShow(msg);
      else showToast(msg);
    } catch (e) {
      showToast(errorText(e));
    } finally {
      busy = null;
    }
  }

  async function addToCart(o: OrderRow) {
    try {
      await api.cartAdd(slug, o.order_id, 1);
      await refreshCartCount();
      showToast(tr("Agregado al carrito", "Added to cart"));
    } catch (e) {
      showToast(errorText(e));
    }
  }

  const emptyText = $derived.by(() => {
    const who = orderFilters.kind === "sell" ? tr("vende", "selling") : tr("compra", "buying");
    if (orderFilters.status === "ingame") return tr(`Nadie en el juego ${who} este artículo con estos filtros`, `Nobody in game is ${who} this item with these filters`);
    if (orderFilters.status === "online") return tr(`Nadie conectado ${who} este artículo con estos filtros`, `Nobody online is ${who} this item with these filters`);
    return tr(`Nadie ${who} este artículo con estos filtros`, `Nobody is ${who} this item with these filters`);
  });
</script>

{#if error && !item}
  <ErrorBanner text={error} action={tr("Volver", "Back")} onaction={back} />
{:else if item}
  <div class="layout">
    <aside class="info">
      {#if item.effect?.card && !cardFailed}
        <div class="art card">
          <img src={item.effect.card} alt={tr(`Carta de ${item.name_en}`, `${item.name_en} card`)} onerror={() => (cardFailed = true)} />
        </div>
      {:else}
        <div class="art"><Thumb src={item.icon_url ?? item.thumb_url} size={168} alt="" /></div>
      {/if}
      {#if item.set}
        <nav class="parts" aria-label={tr("Set y sus partes", "Set and its parts")}>
          {#each [item.set, ...item.parts] as p (p.slug)}
            <button
              class="part"
              aria-current={p.slug === item.slug ? "page" : undefined}
              onclick={() => p.slug !== item?.slug && go({ name: "item", slug: p.slug })}
              title={p.slug === item.slug ? p.name : tr(`Ver ${p.name}`, `View ${p.name}`)}
              aria-label={p.slug === item.slug ? tr(`${p.name} (estás aquí)`, `${p.name} (you are here)`) : tr(`Ver ${p.name}`, `View ${p.name}`)}
            >
              <Thumb src={p.thumb_url} fallback={item.set.thumb_url} size={36} alt="" />
              {#if p.quantity > 1}<span class="qty">×{p.quantity}</span>{/if}
            </button>
          {/each}
        </nav>
      {/if}
      <h1>{item.name}</h1>
      {#if item.name !== item.name_en}<p class="alt">{item.name_en}</p>{/if}
      <dl class="stats">
        <div><dt>Tax</dt><dd class="num">{fmt(item.trading_tax)}<span class="u">{tr(" créditos", " credits")}</span></dd></div>
        <div><dt>{tr("Ducados", "Ducats")}</dt><dd class="num">{item.ducats ? fmt(item.ducats) : "—"}</dd></div>
        {#if item.max_rank !== null}<div><dt>{tr("Rango máximo", "Max rank")}</dt><dd class="num">{item.max_rank}</dd></div>{/if}
        {#if item.vaulted}<div><dt>{tr("Estado", "Status")}</dt><dd class="vault">{tr("En la Bóveda", "Vaulted")}</dd></div>{/if}
      </dl>
      {#if ranks.length}
        <section class="effect" aria-labelledby="effect-title">
          <div class="effect-head">
            <h2 id="effect-title">{tr("Efecto", "Effect")}{#if i18n.lang === "es"} <span class="muted">en inglés</span>{/if}</h2>
            {#if ranks.length > 1}<span class="muted">{tr("Rango", "Rank")} {shownRank}</span>{/if}
          </div>
          {#if ranks.length > 1}
            <div class="rankpick" role="group" aria-label={tr("Rango del efecto", "Effect rank")} style:grid-template-columns="repeat({ranks.length}, minmax(0, 1fr))">
              {#each ranks as _, r}
                <button class="rk" aria-pressed={shownRank === r} onclick={() => (pickedRank = r)}>{r}</button>
              {/each}
            </div>
          {/if}
          <ul class="lines">
            {#each ranks[shownRank] ?? [] as line}<li>{line}</li>{/each}
          </ul>
        </section>
      {/if}
      <button class="btn favbtn" aria-pressed={fav} onclick={toggleFav}>
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M12 4.5l2.3 4.7 5.2.8-3.8 3.7.9 5.2-4.6-2.4-4.6 2.4.9-5.2L4.5 10l5.2-.8Z" fill={fav ? "currentColor" : "none"} stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
        {fav ? tr("En favoritos", "In favorites") : tr("Agregar a favoritos", "Add to favorites")}{#if item.is_ranked}<span class="muted"> ({onlyMaxed ? tr("maxeado", "max rank") : tr("rango 0", "rank 0")})</span>{/if}
      </button>
      {#if item.set_root}
        <SetComparePanel {slug} />
      {/if}
    </aside>

    <section class="orders" aria-labelledby="orders-title">
      <div class="head">
        <h2 id="orders-title">{orderFilters.kind === "sell" ? tr("Vendedores", "Sellers") : tr("Compradores", "Buyers")}{#if item.is_ranked && onlyMaxed} <span class="sub">{tr("rango", "rank")} {item.max_rank}</span>{/if}</h2>
        {#if orders}<span class="count">{orders.length} {orders.length === 1 ? tr("orden", "order") : tr("órdenes", "orders")}</span>{/if}
      </div>

      <div class="filters" bind:offsetHeight={filtersH}>
        <div class="group">
          <span class="label">{tr("Tipo de pedido", "Order type")}</span>
          <div class="kind" role="radiogroup" aria-label={tr("Tipo de pedido", "Order type")}>
            <button role="radio" class="k sell" aria-checked={orderFilters.kind === "sell"} onclick={() => setKind("sell")}>
              <span class="kd" aria-hidden="true"></span>{tr("Vendedores", "Sellers")}
            </button>
            <button role="radio" class="k buy" aria-checked={orderFilters.kind === "buy"} onclick={() => setKind("buy")}>
              <span class="kd" aria-hidden="true"></span>{tr("Compradores", "Buyers")}
            </button>
          </div>
        </div>
        <div class="group">
          <span class="label">{tr("Estado", "Status")}</span>
          <StatusFilterBar value={orderFilters.status} onchange={setStatus} />
        </div>
        <div class="group">
          <span class="label">{tr("Precio", "Price")}</span>
          <div class="range">
            <label><span class="sr-only">{tr("Precio mínimo en platino", "Minimum price in platinum")}</span>
              <input class="input num" type="number" min="0" inputmode="numeric" placeholder={tr("Mín", "Min")} value={minPrice ?? ""} oninput={(e) => onPrice("min", e.currentTarget.value)} />
            </label>
            <span class="muted">{tr("a", "to")}</span>
            <label><span class="sr-only">{tr("Precio máximo en platino", "Maximum price in platinum")}</span>
              <input class="input num" type="number" min="0" inputmode="numeric" placeholder={tr("Máx", "Max")} value={maxPrice ?? ""} oninput={(e) => onPrice("max", e.currentTarget.value)} />
            </label>
            <span class="muted">{tr("platino", "platinum")}</span>
          </div>
        </div>
        <div class="tools">
          {#if item.is_ranked}
            <button class="btn tool" aria-pressed={onlyMaxed} onclick={toggleMaxed}>{tr("Solo maxeados", "Max rank only")}</button>
          {/if}
          <OrderPanel {item} kind="buy" onchanged={() => loadOrders(true)} />
          <OrderPanel {item} kind="sell" onchanged={() => loadOrders(true)} />
          <button class="btn tool" onclick={refresh} disabled={orders === null} title={tr("Volver a pedir las órdenes a warframe.market", "Fetch the orders from warframe.market again")}>
            <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" /></svg>
            {tr("Actualizar", "Refresh")}
          </button>
        </div>
      </div>

      {#if error}
        <ErrorBanner text={error} action={tr("Reintentar", "Retry")} onaction={loadOrders} />
      {:else if orders === null}
        <div class="loading">{#each Array(8) as _}<div class="sk"></div>{/each}</div>
      {:else if !orders.length}
        <div class="empty">
          <p class="t">{emptyText}</p>
          {#if orderFilters.status !== "all"}<button class="btn" onclick={() => setStatus("all")}>{tr("Ver todos", "Show all")}</button>{/if}
        </div>
      {:else}
        <table style:--sticky-top="{filtersH}px">
          <thead>
            <tr>
              <th scope="col" colspan="2">{orderFilters.kind === "sell" ? tr("Vendedor", "Seller") : tr("Comprador", "Buyer")}</th>
              <th scope="col" class="r">{tr("Reputación", "Reputation")}</th>
              <th scope="col" class="r">{tr("Precio", "Price")}</th>
              <th scope="col" class="r">{tr("Cantidad", "Quantity")}</th>
              {#if item.is_ranked}<th scope="col" class="r">{tr("Rango", "Rank")}</th>{/if}
              <th scope="col"><span class="sr-only">{tr("Acciones", "Actions")}</span></th>
            </tr>
          </thead>
          <tbody>
            {#each orders as o (o.order_id)}
              <tr>
                <td class="av-cell"><span class="avatar" aria-hidden="true">
                  <svg viewBox="0 0 32 32" width="22" height="22"><path d="M16 5c2.6 3.4 3.6 6.6 3 9.6 2.2-1.6 4.9-2.3 8-2.1-1.4 4.4-4.4 7.3-9 8.6v3.4h-4v-3.4c-4.6-1.3-7.6-4.2-9-8.6 3.1-.2 5.8.5 8 2.1-.6-3 .4-6.2 3-9.6Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
                </span></td>
                <td>
                  <span class="seller">{o.seller}</span>
                  <StatusDot status={o.status} />
                </td>
                <td class="r num rep" title={tr("Reputación en warframe.market", "warframe.market reputation")}>
                  <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true"><path d="M7 11v8H4v-8Zm3 8h7.5a2 2 0 0 0 2-1.6l1-5A2 2 0 0 0 18.5 10H14l.6-3.4A1.6 1.6 0 0 0 13 4.7L10 11Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" /></svg>
                  {fmt(o.reputation)}
                </td>
                <td class="r"><Price value={o.platinum} /></td>
                <td class="r num">{o.quantity}</td>
                {#if item.is_ranked}<td class="r num rank">{o.rank ?? 0} de {item.max_rank ?? 0}</td>{/if}
                <td class="actions">
                  {#if orderFilters.kind === "sell"}
                    <button
                      class="btn primary"
                      disabled={busy === o.order_id}
                      onclick={() => buy(o)}
                      title={tr(`Copia el mensaje para ${o.seller} y oculta la ventana: pégalo en el chat del juego`, `Copies the message to ${o.seller} and hides the window: paste it in the game chat`)}
                    >{tr("Comprar", "Buy")}</button>
                    <button class="btn icon" onclick={() => addToCart(o)} aria-label={tr("Agregar al carrito", "Add to cart")} title={tr("Agregar al carrito", "Add to cart")}>
                      <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M4 5h2l2.2 10h9.6L20 8H7.2M12 9.5v4M10 11.5h4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
                    </button>
                  {:else}
                    <button
                      class="btn primary"
                      disabled={busy === o.order_id}
                      onclick={() => buy(o)}
                      title={tr(`Copia el mensaje para venderle a ${o.seller} y oculta la ventana: pégalo en el chat del juego`, `Copies the message to sell to ${o.seller} and hides the window: paste it in the game chat`)}
                    >{tr("Vender", "Sell")}</button>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </section>
  </div>
{:else}
  <div class="loading pad">{#each Array(4) as _}<div class="sk"></div>{/each}</div>
{/if}

<style>
  .layout {
    display: grid;
    grid-template-columns: 340px minmax(0, 1fr);
    gap: var(--s6);
    padding: var(--s5) var(--s6) var(--s6);
    align-items: start;
  }
  .info {
    position: sticky;
    top: var(--s5);
    display: grid;
    gap: var(--s4);
  }
  .art {
    display: grid;
    place-items: center;
    padding: var(--s4);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: radial-gradient(circle at 50% 40%, var(--raised), var(--deep) 70%);
  }
  h1 {
    margin: 0;
    font: 600 var(--t-xl) / 1.15 var(--font-display);
  }
  .alt {
    margin: calc(var(--s3) * -1) 0 0;
    color: var(--muted);
  }
  .stats {
    margin: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--s2);
  }
  .stats div {
    padding: var(--s2) var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    background: var(--deep);
  }
  dt {
    font-size: var(--t-xs);
    color: var(--muted);
  }
  dd {
    margin: 0;
    font-size: var(--t-lg);
    font-weight: 600;
  }
  .parts {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--s2);
    margin-top: calc(-1 * var(--s6));
    position: relative;
    z-index: 1;
  }
  .part {
    position: relative;
    display: grid;
    place-items: center;
    width: 50px;
    height: 50px;
    padding: 0;
    border: 2px solid var(--line-strong);
    border-radius: 50%;
    background: var(--deep);
    overflow: visible;
    cursor: pointer;
    transition: border-color 120ms ease-out;
  }
  .part :global(img) {
    border-radius: 50%;
  }
  .part:hover,
  .part:focus-visible {
    border-color: var(--platinum);
  }
  .part[aria-current="page"] {
    border-color: var(--gold);
    cursor: default;
  }
  .qty {
    position: absolute;
    right: -4px;
    bottom: -4px;
    padding: 0 5px;
    border-radius: 8px;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    font: 600 var(--t-xs) / 16px var(--font-display);
    color: var(--text);
  }
  .u {
    margin-left: 4px;
    font-size: var(--t-xs);
    color: var(--muted);
    font-weight: 400;
  }
  .vault {
    color: var(--gold);
    font-size: var(--t-md);
  }
  .favbtn {
    justify-content: center;
    min-height: 40px;
  }
  .favbtn[aria-pressed="true"] {
    color: var(--gold);
    border-color: var(--gold);
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: var(--s3);
    margin-bottom: var(--s3);
  }
  h2 {
    margin: 0;
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  .sub {
    color: var(--muted);
    font-weight: 500;
    font-size: var(--t-md);
  }
  .count {
    color: var(--muted);
    font-size: var(--t-sm);
  }
  .filters {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--s5);
    padding: var(--s3) var(--s4);
    margin-bottom: var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
    /* Fijos al bajar por la lista */
    position: sticky;
    top: 0;
    z-index: 3;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: var(--s1);
  }
  .label {
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .range {
    display: flex;
    align-items: center;
    gap: var(--s2);
  }
  .range .input {
    width: 88px;
    min-height: 36px;
  }
  .kind {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    background: var(--void-solid);
  }
  .k {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    height: 30px;
    padding: 0 var(--s3);
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--muted);
    font: inherit;
    font-size: var(--t-sm);
    cursor: pointer;
  }
  .k:hover {
    color: var(--text);
  }
  .kd {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    border: 1.5px solid currentColor;
  }
  .k.sell[aria-checked="true"] {
    color: var(--text);
    background: rgb(214 96 170 / 0.22);
    border-color: rgb(214 96 170 / 0.7);
  }
  .k.buy[aria-checked="true"] {
    color: var(--text);
    background: rgb(63 208 182 / 0.18);
    border-color: rgb(63 208 182 / 0.65);
  }
  .k[aria-checked="true"] .kd {
    background: currentColor;
  }
  .tools {
    display: flex;
    align-items: center;
    gap: var(--s2);
    margin-left: auto;
  }
  .tool {
    min-height: 36px;
    gap: var(--s2);
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  thead th {
    position: sticky;
    top: var(--sticky-top, 0);
    z-index: 2;
    background: var(--void-solid);
    text-align: left;
    font: 500 var(--t-xs) / 1 var(--font-body);
    color: var(--muted);
    padding: var(--s2) var(--s3);
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: var(--s2) var(--s3);
    border-bottom: 1px solid var(--line);
    vertical-align: middle;
  }
  .r,
  thead th.r {
    text-align: right;
  }
  .rep {
    color: var(--muted);
    white-space: nowrap;
  }
  .rep svg {
    vertical-align: -2px;
    margin-right: 2px;
  }
  .av-cell {
    width: 52px;
    padding-right: 0;
  }
  .avatar {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    color: var(--muted);
  }
  .rank {
    color: var(--muted);
    white-space: nowrap;
  }
  .art.card {
    padding: var(--s3);
  }
  .art.card img {
    display: block;
    max-width: 100%;
    max-height: 340px;
    object-fit: contain;
  }
  .effect {
    margin-top: var(--s4);
    padding: var(--s3) var(--s4) var(--s4);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
  }
  .effect-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .effect h2 {
    margin: 0;
    font: 600 var(--t-md) / 1.2 var(--font-display);
  }
  .effect h2 .muted,
  .effect-head > .muted {
    font: 400 var(--t-xs) / 1 var(--font-body);
    color: var(--muted);
  }
  .rankpick {
    display: grid;
    gap: 4px;
    margin: var(--s3) 0;
  }
  .rk {
    min-width: 0;
    height: 28px;
    padding: 0;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--muted);
    font: 600 var(--t-xs) / 1 var(--font-display);
  }
  .rk:hover {
    color: var(--text);
  }
  .rk[aria-pressed="true"] {
    border-color: var(--gold);
    color: var(--gold);
    background: rgb(226 182 92 / 0.1);
  }
  .lines {
    margin: var(--s2) 0 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: var(--s2);
  }
  .lines li {
    white-space: pre-line;
    font-size: var(--t-sm);
    line-height: 1.45;
    color: var(--platinum);
  }
  .seller {
    display: block;
    font-weight: 600;
  }
  .actions {
    text-align: right;
    white-space: nowrap;
  }
  .actions .btn + .btn {
    margin-left: var(--s1);
  }
  .actions .primary {
    min-width: 96px;
    justify-content: center;
  }
  .icon {
    width: 32px;
    padding: 0;
    justify-content: center;
  }
  tbody tr:hover td {
    background: rgb(255 255 255 / 0.025);
  }
  .muted {
    color: var(--muted);
  }
  .empty {
    padding: var(--s5) 0;
    color: var(--muted);
  }
  .empty .t {
    color: var(--text);
    margin: 0 0 var(--s3);
  }
  .loading {
    display: grid;
    gap: var(--s2);
  }
  .pad {
    padding: var(--s5);
  }
  .sk {
    height: 52px;
    border-radius: var(--r-sm);
    background: var(--deep);
  }
  @media (max-width: 1100px) {
    .layout {
      grid-template-columns: 1fr;
    }
    .info {
      position: static;
    }
  }
</style>
