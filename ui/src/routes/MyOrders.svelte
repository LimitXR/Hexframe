<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api, errorText } from "../lib/api";
  import { go, showToast, accountState } from "../lib/nav.svelte";
  import type { MyOrder } from "../lib/types";
  import Thumb from "../components/Thumb.svelte";
  import Price from "../components/Price.svelte";

  let orders = $state<MyOrder[] | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(false);
  let kind = $state<"sell" | "buy">("sell");
  /** Precio más bajo en el juego ahora, por orden. */
  let floor = $state<Record<string, number | null>>({});
  let busy = $state<Record<string, boolean>>({});
  let confirmDelete = $state<string | null>(null);

  const loggedIn = $derived(accountState.account?.logged_in ?? false);
  const shown = $derived((orders ?? []).filter((o) => o.type === kind));
  const counts = $derived({
    sell: (orders ?? []).filter((o) => o.type === "sell").length,
    buy: (orders ?? []).filter((o) => o.type === "buy").length,
  });

  onMount(() => {
    load();
    const un = listen("account-changed", () => load());
    return () => un.then((f) => f());
  });

  async function load() {
    error = null;
    loading = true;
    try {
      const acc = await api.account();
      accountState.account = acc;
      if (!acc.logged_in) {
        orders = null;
        return;
      }
      orders = await api.myOrders();
      loadFloors();
    } catch (e) {
      error = errorText(e);
    } finally {
      loading = false;
    }
  }

  /** De a uno, para respetar el límite de consultas de warframe.market. */
  async function loadFloors() {
    for (const o of orders ?? []) {
      if (!o.slug || o.type !== "sell" || o.id in floor) continue;
      try {
        floor[o.id] = await api.suggestPrice(o.slug, o.rank);
      } catch {
        floor[o.id] = null;
      }
    }
  }

  function replace(updated: MyOrder) {
    orders = (orders ?? []).map((o) => (o.id === updated.id ? updated : o));
  }

  async function act(o: MyOrder, fn: () => Promise<void>) {
    busy[o.id] = true;
    try {
      await fn();
    } catch (e) {
      showToast(errorText(e));
    } finally {
      busy[o.id] = false;
    }
  }

  function setNumber(o: MyOrder, field: "platinum" | "quantity", raw: string, input: HTMLInputElement) {
    const v = Math.floor(Number(raw));
    if (!v || v < 1) {
      input.value = String(o[field]);
      showToast(field === "platinum" ? "El precio tiene que ser al menos 1" : "La cantidad tiene que ser al menos 1");
      return;
    }
    if (v === o[field]) return;
    act(o, async () => {
      replace(await api.updateMyOrder(o.id, o.slug, { [field]: v }));
      showToast(field === "platinum" ? `Precio de ${o.name}: ${v} platino` : `Cantidad de ${o.name}: ${v}`);
    });
  }

  function toggleVisible(o: MyOrder) {
    act(o, async () => {
      replace(await api.updateMyOrder(o.id, o.slug, { visible: !o.visible }));
    });
  }

  function sold(o: MyOrder) {
    act(o, async () => {
      await api.closeMyOrder(o.id, o.slug);
      if (o.quantity <= 1) orders = (orders ?? []).filter((x) => x.id !== o.id);
      else replace({ ...o, quantity: o.quantity - 1 });
      showToast(`Vendiste 1 ${o.name}`);
    });
  }

  function remove(o: MyOrder) {
    confirmDelete = null;
    act(o, async () => {
      await api.deleteMyOrder(o.id, o.slug);
      orders = (orders ?? []).filter((x) => x.id !== o.id);
      showToast(`Orden de ${o.name} borrada`);
    });
  }

  async function login() {
    try {
      await api.loginStart();
    } catch (e) {
      showToast(errorText(e));
    }
  }
</script>

<section class="wrap">
  <div class="top">
    <h1>Mis órdenes</h1>
    {#if loggedIn}
      <div class="seg" role="tablist" aria-label="Tipo de orden">
        <button role="tab" aria-selected={kind === "sell"} onclick={() => (kind = "sell")}>Venta <span class="n">{counts.sell}</span></button>
        <button role="tab" aria-selected={kind === "buy"} onclick={() => (kind = "buy")}>Compra <span class="n">{counts.buy}</span></button>
      </div>
      <button class="btn" onclick={load} disabled={loading}>{loading ? "Actualizando…" : "Actualizar"}</button>
    {/if}
  </div>

  {#if error}
    <p class="err" role="alert">{error}</p>
  {/if}

  {#if accountState.account && !loggedIn}
    <div class="empty">
      <p class="t">Iniciá sesión para ver tus órdenes</p>
      <p>Se abre la página oficial de warframe.market: entrás como siempre (Steam, Google o email). Hexframe solo guarda la sesión en tu PC.</p>
      <button class="btn primary" onclick={login}>Iniciar sesión</button>
    </div>
  {:else if orders && !shown.length}
    <div class="empty">
      <p class="t">{kind === "sell" ? "No tenés órdenes de venta" : "No tenés órdenes de compra"}</p>
      {#if kind === "sell"}
        <p>Buscá un artículo y tocá <strong>Vender</strong> en su ficha para publicarlo.</p>
        <button class="btn" onclick={() => go({ name: "search" })}>Buscar un artículo</button>
      {/if}
    </div>
  {:else if orders}
    <table>
      <thead>
        <tr>
          <th scope="col">Artículo</th>
          <th scope="col" class="r">Precio</th>
          {#if kind === "sell"}<th scope="col" class="r">Más barato en el juego</th>{/if}
          <th scope="col" class="c">Cant.</th>
          <th scope="col" class="c">Visible</th>
          <th scope="col"><span class="sr-only">Acciones</span></th>
        </tr>
      </thead>
      <tbody>
        {#each shown as o (o.id)}
          <tr class={{ hidden: !o.visible, busy: busy[o.id] }}>
            <td>
              <div class="it">
                <Thumb src={o.thumb_url} size={36} />
                <span>
                  {#if o.slug}
                    <button class="link" onclick={() => go({ name: "item", slug: o.slug })}>{o.name}</button>
                  {:else}{o.name}{/if}
                  {#if o.max_rank !== null}<span class="sub">Rango {o.rank ?? 0} de {o.max_rank}</span>{/if}
                </span>
              </div>
            </td>
            <td class="r">
              <label class="sr-only" for="p-{o.id}">Precio de {o.name}</label>
              <input id="p-{o.id}" class="input num price" type="number" min="1" value={o.platinum} disabled={busy[o.id]}
                onchange={(e) => setNumber(o, "platinum", e.currentTarget.value, e.currentTarget)} />
            </td>
            {#if kind === "sell"}
              <td class="r">
                {#if !(o.id in floor)}<span class="muted">…</span>
                {:else if floor[o.id] === null}<span class="muted">Nadie</span>
                {:else}<span class={{ under: (floor[o.id] ?? 0) < o.platinum }}><Price value={floor[o.id] ?? 0} /></span>{/if}
              </td>
            {/if}
            <td class="c">
              <label class="sr-only" for="q-{o.id}">Cantidad de {o.name}</label>
              <input id="q-{o.id}" class="input num qty" type="number" min="1" value={o.quantity} disabled={busy[o.id]}
                onchange={(e) => setNumber(o, "quantity", e.currentTarget.value, e.currentTarget)} />
            </td>
            <td class="c">
              <button class="btn ghost iconbtn" onclick={() => toggleVisible(o)} disabled={busy[o.id]}
                aria-pressed={o.visible} aria-label={o.visible ? `Ocultar ${o.name}` : `Mostrar ${o.name}`} title={o.visible ? "Visible: tocá para ocultarla" : "Oculta: tocá para mostrarla"}>
                {#if o.visible}
                  <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12Z" fill="none" stroke="currentColor" stroke-width="1.7" /><circle cx="12" cy="12" r="2.8" fill="none" stroke="currentColor" stroke-width="1.7" /></svg>
                {:else}
                  <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M4 4l16 16M9.9 5.8A9.7 9.7 0 0 1 12 5.5C18 5.5 21.5 12 21.5 12a16 16 0 0 1-3 3.8M6.4 7.4A16 16 0 0 0 2.5 12S6 18.5 12 18.5a9 9 0 0 0 4-.9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" /></svg>
                {/if}
              </button>
            </td>
            <td class="actions">
              {#if confirmDelete === o.id}
                <span class="confirm">¿Borrar la orden de {o.name}?</span>
                <button class="btn danger" onclick={() => remove(o)}>Borrar orden</button>
                <button class="btn ghost" onclick={() => (confirmDelete = null)}>Cancelar</button>
              {:else}
                {#if kind === "sell"}
                  <button class="btn" onclick={() => sold(o)} disabled={busy[o.id]} title="Marca 1 unidad como vendida">Vendido</button>
                {/if}
                <button class="btn ghost iconbtn" onclick={() => (confirmDelete = o.id)} disabled={busy[o.id]} aria-label="Borrar la orden de {o.name}" title="Borrar orden">
                  <svg viewBox="0 0 24 24" width="17" height="17" aria-hidden="true"><path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" /></svg>
                </button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else if loading}
    <p class="muted">Cargando tus órdenes…</p>
  {/if}
</section>

<style>
  .wrap {
    padding: var(--s5) var(--s6) var(--s6);
  }
  .top {
    display: flex;
    align-items: center;
    gap: var(--s4);
    margin-bottom: var(--s4);
  }
  .top .btn {
    margin-left: auto;
  }
  h1 {
    margin: 0;
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  .seg {
    display: inline-flex;
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
  }
  .seg button {
    border: 0;
    background: none;
    color: var(--muted);
    padding: 6px 14px;
    font: inherit;
    font-size: var(--t-sm);
    cursor: pointer;
  }
  .seg button[aria-selected="true"] {
    background: var(--line);
    color: var(--text);
  }
  .n {
    color: var(--muted);
    margin-left: 4px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  thead th {
    text-align: left;
    font: 500 var(--t-xs) / 1 var(--font-body);
    color: var(--muted);
    padding: var(--s2);
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: var(--s2);
    border-bottom: 1px solid var(--line);
  }
  .r {
    text-align: right;
  }
  .c {
    text-align: center;
  }
  .it {
    display: flex;
    align-items: center;
    gap: var(--s3);
  }
  .sub {
    display: block;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .price {
    width: 84px;
    text-align: right;
  }
  .qty {
    width: 64px;
    text-align: center;
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    color: var(--text);
    font: inherit;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .hidden td:not(.c):not(.actions) {
    opacity: 0.55;
  }
  .busy {
    cursor: progress;
  }
  .under :global(*) {
    color: var(--gold);
  }
  .iconbtn {
    width: 34px;
    height: 34px;
    padding: 0;
    justify-content: center;
    color: var(--muted);
  }
  .btn.danger {
    background: rgb(240 122 106 / 0.16);
    border-color: var(--danger);
    color: var(--text);
  }
  .btn.danger:hover {
    background: rgb(240 122 106 / 0.28);
  }
  .actions {
    text-align: right;
    white-space: nowrap;
  }
  .actions .btn + .btn {
    margin-left: var(--s2);
  }
  .confirm {
    font-size: var(--t-sm);
    margin-right: var(--s2);
  }
  .muted {
    color: var(--muted);
  }
  .err {
    color: var(--danger);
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
