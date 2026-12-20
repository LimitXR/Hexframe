<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { api, errorText } from "../lib/api";
  import { accountState, showToast } from "../lib/nav.svelte";
  import type { Item, MyOrder } from "../lib/types";

  let { item, kind, onchanged }: { item: Item; kind: "sell" | "buy"; onchanged: () => void } = $props();
  const isSell = $derived(kind === "sell");

  let open = $state(false);
  let mine = $state<MyOrder | null>(null);
  let platinum = $state<number | null>(null);
  let quantity = $state(1);
  let rank = $state(0);
  let visible = $state(true);
  let suggested = $state<number | null>(null);
  let saving = $state(false);
  let error = $state<string | null>(null);

  let root = $state<HTMLDivElement | null>(null);

  function onDocClick(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }

  const loggedIn = $derived(accountState.account?.logged_in ?? false);

  // Orden de venta propia de este artículo (si hay), para ofrecer editarla.
  $effect(() => {
    if (!loggedIn) {
      mine = null;
      return;
    }
    api.myOrders()
      .then((list) => (mine = list.find((o) => o.slug === item.slug && o.type === kind) ?? null))
      .catch(() => (mine = null));
  });

  async function start() {
    if (!loggedIn) {
      try {
        await api.loginStart();
      } catch (e) {
        showToast(errorText(e));
      }
      return;
    }
    error = null;
    if (mine) {
      platinum = mine.platinum;
      quantity = mine.quantity;
      visible = mine.visible;
      rank = mine.rank ?? 0;
    } else {
      quantity = 1;
      visible = true;
      rank = 0;
      platinum = null;
    }
    open = true;
    loadSuggestion();
  }

  async function loadSuggestion() {
    suggested = null;
    try {
      suggested = await api.suggestPrice(item.slug, item.max_rank !== null ? rank : null, kind);
      if (!mine && platinum === null && suggested !== null) platinum = suggested;
    } catch {
      suggested = null;
    }
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    const p = Math.floor(Number(platinum));
    const q = Math.floor(Number(quantity));
    if (!p || p < 1) {
      error = tr("Poné un precio de al menos 1 platino", "Set a price of at least 1 platinum");
      return;
    }
    if (!q || q < 1) {
      error = tr("La cantidad tiene que ser al menos 1", "Quantity must be at least 1");
      return;
    }
    saving = true;
    error = null;
    try {
      if (mine) {
        mine = await api.updateMyOrder(mine.id, item.slug, { platinum: p, quantity: q, visible });
        showToast(tr(`Orden de ${item.name} actualizada`, `${item.name} order updated`));
      } else {
        mine = await api.createOrder(item.slug, kind, p, q, item.max_rank !== null ? rank : null, visible);
        showToast(
          isSell
            ? tr(`${item.name} publicado a ${p} platino`, `${item.name} listed for ${p} platinum`)
            : tr(`Orden de compra de ${item.name} a ${p} platino`, `Buy order for ${item.name} at ${p} platinum`),
        );
      }
      open = false;
      onchanged();
    } catch (e) {
      error = errorText(e);
    } finally {
      saving = false;
    }
  }
</script>

<svelte:window onclick={onDocClick} />

<div class="sellwrap" bind:this={root}>
    <button class="btn sell" aria-expanded={open} onclick={() => (open ? (open = false) : start())}
      title={isSell ? tr("Publicar una orden de venta", "Post a sell order") : tr("Publicar una orden de compra", "Post a buy order")}>
      {#if isSell}
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M4 12.6V5a1 1 0 0 1 1-1h7.6a1 1 0 0 1 .7.3l6.4 6.4a1 1 0 0 1 0 1.4l-7.6 7.6a1 1 0 0 1-1.4 0l-6.4-6.4a1 1 0 0 1-.3-.7ZM8.5 8.5h.01" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" /></svg>
      {:else}
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M4 5h2l2.2 10h9.6L20 8H7.2M10 19.5a.5.5 0 1 0 0-1M17 19.5a.5.5 0 1 0 0-1" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" /></svg>
      {/if}
      {isSell ? tr("Vender", "Sell") : tr("Comprar", "Buy")}
      {#if mine}<span class="has" title={tr(`Ya tenés una orden a ${mine.platinum} platino`, `You already have an order at ${mine.platinum} platinum`)}>{mine.platinum} p</span>{/if}
    </button>
{#if open}
  <form class="panel" onsubmit={submit} aria-labelledby="{kind}-title">
    <h2 id="{kind}-title">{mine ? (isSell ? tr("Editar mi orden de venta", "Edit my sell order") : tr("Editar mi orden de compra", "Edit my buy order")) : `${isSell ? tr("Vender", "Sell") : tr("Comprar", "Buy")} ${item.name}`}</h2>
    <div class="grid">
      <label class="field">
        {tr("Precio (platino)", "Price (platinum)")}
        <input class="input num" type="number" min="1" inputmode="numeric" bind:value={platinum} required />
        <span class="help">
          {#if suggested !== null}
            {isSell ? tr("Más barato en el juego ahora", "Cheapest in game now") : tr("Mejor comprador en el juego ahora", "Best in-game buyer now")}: {suggested}
            {#if platinum !== suggested}<button type="button" class="link" onclick={() => (platinum = suggested)}>{tr("Usar", "Use")} {suggested}</button>{/if}
          {:else}
            {isSell ? tr("Nadie lo vende en el juego ahora", "Nobody in game is selling it now") : tr("Nadie lo compra en el juego ahora", "Nobody in game is buying it now")}
          {/if}
        </span>
      </label>
      <label class="field">
        {tr("Cantidad", "Quantity")}
        <input class="input num" type="number" min="1" inputmode="numeric" bind:value={quantity} required />
      </label>
      {#if item.max_rank !== null && !mine}
        <label class="field">
          {tr("Rango", "Rank")}
          <select class="input" bind:value={rank} onchange={loadSuggestion}>
            {#each Array(item.max_rank + 1) as _, r}<option value={r}>{r}{r === item.max_rank ? tr(" (maxeado)", " (max)") : ""}</option>{/each}
          </select>
        </label>
      {/if}
    </div>
    <label class="check">
      <input type="checkbox" bind:checked={visible} />
      <span>{isSell ? tr("Visible para los compradores", "Visible to buyers") : tr("Visible para los vendedores", "Visible to sellers")}</span>
    </label>
    {#if error}<p class="err" role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="btn primary" type="submit" disabled={saving}>
        {saving ? tr("Guardando…", "Saving…") : mine ? tr("Guardar cambios", "Save changes") : tr("Publicar orden", "Post order")}
      </button>
      <button class="btn ghost" type="button" onclick={() => (open = false)}>{tr("Cancelar", "Cancel")}</button>
    </div>
  </form>
{/if}
</div>

<style>
  .sellwrap {
    position: relative;
  }
  .sell {
    gap: var(--s2);
    min-height: 36px;
  }
  .has {
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--line);
    color: var(--muted);
    font-size: var(--t-xs);
  }
  .panel {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 20;
    width: 340px;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
    display: grid;
    gap: var(--s3);
    padding: var(--s4);
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    background: var(--deep);
  }
  h2 {
    margin: 0;
    font: 600 var(--t-md) / 1.3 var(--font-display);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
    align-items: start;
    gap: var(--s3);
  }
  .field {
    display: grid;
    gap: var(--s1);
    font-size: var(--t-sm);
    color: var(--muted);
  }
  .field .input {
    width: 100%;
  }
  .help {
    font-size: var(--t-xs);
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    margin-left: var(--s1);
    color: var(--gold);
    font: inherit;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .check {
    display: flex;
    gap: var(--s2);
    align-items: center;
    font-size: var(--t-sm);
  }
  .check input {
    accent-color: var(--gold);
  }
  .err {
    margin: 0;
    color: var(--danger);
    font-size: var(--t-sm);
  }
  .actions {
    display: flex;
    gap: var(--s2);
  }
</style>
