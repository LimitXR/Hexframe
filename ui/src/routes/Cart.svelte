<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { api, errorText, fmt } from "../lib/api";
  import { go, showToast, toastOnNextShow, refreshCartCount } from "../lib/nav.svelte";
  import type { Cart, CartLine } from "../lib/types";
  import Price from "../components/Price.svelte";

  let cart = $state<Cart | null>(null);
  let refreshing = $state(false);

  onMount(async () => (cart = await api.cart()));

  async function setQty(l: CartLine, raw: string) {
    const q = Math.max(0, Math.floor(Number(raw) || 0));
    cart = await api.cartSetQuantity(l.id, q);
    refreshCartCount();
  }

  async function remove(l: CartLine) {
    cart = await api.cartRemove(l.id);
    refreshCartCount();
  }

  async function refresh() {
    refreshing = true;
    try {
      cart = await api.cartRefresh();
      const gone = cart.lines.filter((l) => l.unavailable).length;
      showToast(
        gone
          ? gone === 1
            ? tr("1 orden ya no está disponible", "1 order is no longer available")
            : tr(`${gone} órdenes ya no están disponibles`, `${gone} orders are no longer available`)
          : tr("Todas las órdenes siguen disponibles", "All orders are still available"),
      );
    } catch (e) {
      showToast(errorText(e));
    } finally {
      refreshing = false;
    }
  }

  async function copy(l: CartLine) {
    try {
      const hidden = await api.cartCopyWhisper(l.id);
      const msg = tr(`Mensaje para ${l.seller} copiado: pégalo en el chat del juego`, `Message for ${l.seller} copied: paste it in the game chat`);
      if (hidden) toastOnNextShow(msg);
      else showToast(msg);
    } catch (e) {
      showToast(errorText(e));
    }
  }
</script>

<section class="wrap">
  <div class="top">
    <h1>{tr("Carrito", "Cart")}</h1>
    {#if cart?.lines.length}
      <button class="btn" onclick={refresh} disabled={refreshing}>{refreshing ? tr("Revisando…", "Checking…") : tr("Revisar disponibilidad", "Check availability")}</button>
    {/if}
  </div>

  {#if cart && !cart.lines.length}
    <div class="empty">
      <p class="t">{tr("El carrito está vacío", "Your cart is empty")}</p>
      <p>{tr("En la lista de vendedores de un artículo, toca el botón del carrito para ir sumando lo que piensas comprar.", "In an item's seller list, tap the cart button to collect what you plan to buy.")}</p>
      <button class="btn" onclick={() => go({ name: "search" })}>{tr("Buscar un artículo", "Search for an item")}</button>
    </div>
  {:else if cart}
    <table>
      <thead>
        <tr>
          <th scope="col">{tr("Artículo", "Item")}</th>
          <th scope="col">{tr("Vendedor", "Seller")}</th>
          <th scope="col" class="r">{tr("Precio", "Price")}</th>
          <th scope="col" class="c">{tr("Cant.", "Qty")}</th>
          <th scope="col" class="r">Tax</th>
          <th scope="col"><span class="sr-only">{tr("Acciones", "Actions")}</span></th>
        </tr>
      </thead>
      <tbody>
        {#each cart.lines as l (l.id)}
          <tr class={{ gone: l.unavailable }}>
            <td>
              <button class="link" onclick={() => go({ name: "item", slug: l.slug })}>{l.item_name_en}{l.rank !== null ? tr(` (rango ${l.rank})`, ` (rank ${l.rank})`) : ""}</button>
              {#if l.unavailable}<span class="warn">{tr("Ya no disponible", "No longer available")}</span>{/if}
            </td>
            <td>{l.seller}</td>
            <td class="r"><Price value={l.platinum} /></td>
            <td class="c">
              <label class="sr-only" for="q-{l.id}">{tr("Cantidad de", "Quantity of")} {l.item_name_en}</label>
              <input id="q-{l.id}" class="input num qty" type="number" min="0" value={l.quantity} onchange={(e) => setQty(l, e.currentTarget.value)} />
            </td>
            <td class="r num">{fmt(l.trading_tax * l.quantity)}</td>
            <td class="actions">
              <button class="btn primary" disabled={l.unavailable} onclick={() => copy(l)} title={tr(`Copia el mensaje para ${l.seller} y oculta la ventana`, `Copies the message for ${l.seller} and hides the window`)}>{tr("Comprar", "Buy")}</button>
              <button class="btn ghost" onclick={() => remove(l)} aria-label={tr("Quitar del carrito", "Remove from cart")} title={tr("Quitar del carrito", "Remove from cart")}>
                <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <div class="totals">
      <div><span class="muted">Total</span> <Price value={cart.total_platinum} size="lg" /></div>
      <div><span class="muted">Tax</span> <span class="num tax">{fmt(cart.total_tax)} {tr("créditos", "credits")}</span></div>
    </div>
  {/if}
</section>

<style>
  .wrap {
    padding: var(--s5) var(--s6) var(--s6);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--s4);
  }
  h1 {
    margin: 0;
    font: 600 var(--t-xl) / 1.2 var(--font-display);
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
  .qty {
    width: 64px;
    text-align: center;
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    font-weight: 500;
    text-align: left;
  }
  .link:hover {
    text-decoration: underline;
  }
  .warn {
    display: block;
    color: var(--danger);
    font-size: var(--t-xs);
  }
  .gone td {
    opacity: 0.6;
  }
  .actions {
    text-align: right;
    white-space: nowrap;
  }
  .totals {
    display: flex;
    justify-content: flex-end;
    align-items: baseline;
    gap: var(--s6);
    margin-top: var(--s4);
  }
  .tax {
    font-size: var(--t-lg);
  }
  .muted {
    color: var(--muted);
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
