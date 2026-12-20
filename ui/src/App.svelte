<script lang="ts">
  import { tr, i18n } from "./lib/i18n.svelte";
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { listen } from "@tauri-apps/api/event";
  import { api, errorText } from "./lib/api";
  import { nav, go, back, searchState, focusSearch, toast, showToast, cartState, refreshCartCount, refreshAccount, accountState } from "./lib/nav.svelte";
  import type { CatalogStatus } from "./lib/types";
  import Search from "./routes/Search.svelte";
  import ItemView from "./routes/Item.svelte";
  import Favorites from "./routes/Favorites.svelte";
  import CartView from "./routes/Cart.svelte";
  import SettingsView from "./routes/Settings.svelte";
  import RotationsView from "./routes/Rotations.svelte";
  import MyOrdersView from "./routes/MyOrders.svelte";
  import StatusMenu from "./components/StatusMenu.svelte";
  import Welcome from "./components/Welcome.svelte";
  import Toast from "./components/Toast.svelte";
  import ErrorBanner from "./components/ErrorBanner.svelte";

  let status = $state<CatalogStatus>({ source: "Loading", error: null });
  let hotkey = $state("Alt+Shift+M");
  let hotkeyError = $state<string | null>(null);
  let firstRun = $state(false);
  let welcome = $state(false);
  let input: HTMLInputElement | undefined = $state();
  let mode = $state<"overlay" | "window">("window");

  async function pollStatus() {
    status = await api.catalogStatus();
    if (status.source === "Loading") setTimeout(pollStatus, 400);
  }

  async function retry() {
    status = { source: "Loading", error: null };
    await api.retryCatalog();
    pollStatus();
  }

  async function onShown() {
    focusSearch.tick++;
    if (toast.pending) {
      showToast(toast.pending);
      toast.pending = null;
    }
  }

  onMount(() => {
    pollStatus();
    refreshCartCount();
    api.settings().then((s) => {
      hotkey = s.hotkey;
      hotkeyError = s.hotkey_error ?? null;
      firstRun = !localStorage.getItem("wfm-first-run-note");
      welcome = !s.welcome_done;
    });
    const un = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (focused) onShown();
    });
    api.windowMode().then((m) => (mode = m));
    const unMode = listen<"overlay" | "window">("window-mode", (e) => (mode = e.payload));
    refreshAccount();
    const unAcc = listen("account-changed", () => refreshAccount());
    onShown();
    return () => {
      un.then((f) => f());
      unMode.then((f) => f());
      unAcc.then((f) => f());
    };
  });

  $effect(() => {
    focusSearch.tick;
    input?.focus();
    input?.select();
  });

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape" && mode === "overlay") {
      e.preventDefault();
      api.hide();
    } else if (e.key === "Backspace" && e.altKey) {
      back();
    }
  }

  function onType() {
    if (nav.view.name !== "search") go({ name: "search" });
  }

  function dismissFirstRun() {
    localStorage.setItem("wfm-first-run-note", "1");
    firstRun = false;
  }

  const leftTabs = [
    { name: "search", label: ["Inicio", "Home"], icon: "M4 11.5 12 5l8 6.5V19a1 1 0 0 1-1 1h-4.5v-5h-5v5H5a1 1 0 0 1-1-1Z" },
    { name: "favorites", label: ["Favoritos", "Favorites"], icon: "M12 4.5l2.3 4.7 5.2.8-3.8 3.7.9 5.2-4.6-2.4-4.6 2.4.9-5.2L4.5 10l5.2-.8Z" },
    { name: "rotations", label: ["Rotaciones", "Rotations"], icon: "M12 4a8 8 0 1 0 8 8M12 8v4l3 2M17 3.5l3 .5-.5 3" },
  ] as const;
  /** Sin sesión, además de abrir la sección abre directamente la ventana de inicio de sesión. */
  async function openOrders() {
    go({ name: "orders" });
    if (accountState.account && !accountState.account.logged_in) {
      try {
        await api.loginStart();
      } catch (e) {
        showToast(errorText(e));
      }
    }
  }
  const ordersIcon = "M4 12.6V5a1 1 0 0 1 1-1h7.6a1 1 0 0 1 .7.3l6.4 6.4a1 1 0 0 1 0 1.4l-7.6 7.6a1 1 0 0 1-1.4 0l-6.4-6.4a1 1 0 0 1-.3-.7ZM8.5 8.5h.01";
  const cartIcon = "M4 5h2l2.2 10h9.6L20 8H7.2M10 19.5a.5.5 0 1 0 0-1M17 19.5a.5.5 0 1 0 0-1";
  const gearIcon =
    "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z";

  const closeLabel = $derived(
    mode === "overlay" ? tr("Ocultar (Esc)", "Hide (Esc)") : tr("Cerrar (sigue en la bandeja)", "Close (stays in the tray)"),
  );
  const activeTab = $derived(nav.view.name === "item" ? "search" : nav.view.name);
</script>

<svelte:window onkeydown={onKey} />

<div class="shell">
  <header class="bar" data-tauri-drag-region>
    <div class="left" data-tauri-drag-region>
      <span class="mark" aria-hidden="true" data-tauri-drag-region>
        <svg viewBox="0 0 24 24" width="20" height="20"><path d="M12 2 22 12 12 22 2 12Z" fill="none" stroke="currentColor" stroke-width="2" /><path d="M12 8 16 12 12 16 8 12Z" fill="currentColor" /></svg>
      </span>
      <nav class="tabs" aria-label={tr("Secciones", "Sections")}>
        {#each leftTabs as t}
          <button class="tab" aria-current={activeTab === t.name ? "page" : undefined} onclick={() => go({ name: t.name })}>
            <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={t.icon} fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" /></svg>
            <span class="label">{tr(t.label[0], t.label[1])}</span>
          </button>
        {/each}
      </nav>
    </div>
    <label class="search">
      <span class="sr-only">{tr("Buscar artículo", "Search items")}</span>
      <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14Zm9 16-4.2-4.2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
      <input
        bind:this={input}
        bind:value={searchState.query}
        oninput={onType}
        placeholder={tr("Buscar", "Search")}
        autocomplete="off"
        spellcheck="false"
      />
    </label>
    <div class="right" data-tauri-drag-region>
      <StatusMenu />
      <button class="tab" aria-current={activeTab === "orders" ? "page" : undefined} onclick={openOrders}>
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={ordersIcon} fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" /></svg>
        <span class="label">{tr("Mis órdenes", "My orders")}</span>
      </button>
      <button class="tab" aria-current={activeTab === "cart" ? "page" : undefined} onclick={() => go({ name: "cart" })}>
        <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={cartIcon} fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" /></svg>
        <span class="label">{tr("Carrito", "Cart")}</span>
        {#if cartState.count > 0}
          <span class="badge" aria-label={tr(`${cartState.count} en el carrito`, `${cartState.count} in the cart`)}>{cartState.count}</span>
        {/if}
      </button>
      <div class="win" data-tauri-drag-region>
        <button
          class={["btn ghost iconbtn", { on: activeTab === "settings" }]}
          onclick={() => go({ name: "settings" })}
          aria-label={tr("Configuración", "Settings")}
          title={tr("Configuración", "Settings")}
        >
          <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d={gearIcon} fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" /></svg>
        </button>
        {#if mode === "window"}
          <button class="btn ghost iconbtn" onclick={() => api.minimize()} aria-label={tr("Minimizar", "Minimize")} title={tr("Minimizar", "Minimize")}>
            <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M6 12h12" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
          </button>
        {/if}
        <button
          class="btn ghost iconbtn close"
          onclick={() => api.hide()}
          aria-label={closeLabel}
          title={closeLabel}
        >
          <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
        </button>
      </div>
    </div>
  </header>

  {#if hotkeyError}
    <ErrorBanner
      text={tr(`El atajo ${hotkey} no está activo: elige otro en Configuración.`, `The ${hotkey} shortcut isn't active: pick another one in Settings.`)}
      action={tr("Abrir configuración", "Open settings")} onaction={() => go({ name: "settings" })} />
  {/if}

  {#if status.source === "CacheStale"}
    <ErrorBanner
      text={tr("Sin conexión con warframe.market: mostrando el catálogo guardado.", "No connection to warframe.market: showing the saved catalog.")}
      action={tr("Reintentar", "Retry")} onaction={retry} />
  {:else if status.source === "Error"}
    <ErrorBanner
      text={tr("No pude cargar el catálogo de warframe.market. Revisa tu conexión.", "Couldn't load the warframe.market catalog. Check your connection.")}
      action={tr("Reintentar", "Retry")} onaction={retry} />
  {/if}

  {#if firstRun && !welcome}
    <div class="note">
      {#if i18n.lang === "es"}
        <span>Para ver el overlay encima del juego, pon Warframe en <strong>modo ventana sin bordes</strong>. Ábrelo y ciérralo con <kbd>{hotkey}</kbd>.</span>
      {:else}
        <span>To see the overlay over the game, set Warframe to <strong>borderless window</strong> mode. Open and close it with <kbd>{hotkey}</kbd>.</span>
      {/if}
      <button class="btn" onclick={dismissFirstRun}>{tr("Entendido", "Got it")}</button>
    </div>
  {/if}

  <main class="content">
    {#if nav.view.name === "search"}
      <Search loading={status.source === "Loading"} />
    {:else if nav.view.name === "item"}
      {#key nav.view.slug}
        <ItemView slug={nav.view.slug} />
      {/key}
    {:else if nav.view.name === "favorites"}
      <Favorites />
    {:else if nav.view.name === "cart"}
      <CartView />
    {:else if nav.view.name === "rotations"}
      <RotationsView />
    {:else if nav.view.name === "orders"}
      <MyOrdersView />
    {:else}
      <SettingsView
        onsaved={(s) => {
          hotkey = s.hotkey;
          hotkeyError = s.hotkey_error ?? null;
        }}
      />
    {/if}
  </main>
  {#if welcome}
    <Welcome ondone={() => (welcome = false)} />
  {/if}
  <Toast />
</div>

<style>
  .shell {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    background: var(--void);
    overflow: hidden;
  }
  .bar {
    display: grid;
    grid-template-columns: 1fr minmax(260px, 420px) 1fr;
    align-items: center;
    gap: var(--s4);
    padding: var(--s3) var(--s3) var(--s3) var(--s5);
    border-bottom: 1px solid var(--line);
    background: var(--deep);
  }
  .left,
  .right {
    display: flex;
    align-items: center;
    gap: var(--s3);
    min-width: 0;
  }
  .right {
    justify-content: flex-end;
  }
  .mark {
    color: var(--gold);
    display: inline-flex;
    margin-right: var(--s2);
  }
  .search {
    display: flex;
    align-items: center;
    gap: var(--s2);
    height: 40px;
    padding: 0 var(--s3);
    border-radius: var(--r-md);
    background: var(--void-solid);
    border: 1px solid var(--line-strong);
    color: var(--muted);
  }
  .search:focus-within {
    border-color: var(--gold);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: var(--t-md);
    outline: none;
  }
  .search input::placeholder {
    color: var(--muted);
  }
  .tabs {
    display: flex;
    gap: var(--s1);
  }
  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--s2);
    height: 40px;
    padding: 0 var(--s3);
    border: 1px solid transparent;
    border-radius: var(--r-md);
    background: transparent;
    color: var(--muted);
    font-weight: 500;
  }
  .tab svg {
    flex: none;
  }
  .tab .label {
    white-space: nowrap;
  }
  .tab:hover {
    color: var(--text);
  }
  .tab[aria-current="page"] {
    color: var(--text);
    background: var(--raised);
    border-color: var(--line-strong);
  }
  .tab[aria-current="page"] svg {
    color: var(--gold);
  }
  .badge {
    min-width: 20px;
    height: 20px;
    padding: 0 6px;
    border-radius: 10px;
    background: var(--gold);
    color: var(--gold-ink);
    font: 600 var(--t-xs) / 20px var(--font-display);
    text-align: center;
  }
  .win {
    display: flex;
    gap: var(--s1);
    padding-left: var(--s2);
    border-left: 1px solid var(--line);
  }
  .iconbtn {
    width: 40px;
    height: 40px;
    padding: 0;
    justify-content: center;
    color: var(--muted);
  }
  .iconbtn.on {
    color: var(--gold);
  }
  .iconbtn.close:hover {
    color: var(--text);
    background: rgb(240 122 106 / 0.16);
  }
  kbd {
    font-family: var(--font-display);
    font-size: var(--t-xs);
    padding: 2px var(--s2);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    white-space: nowrap;
  }
  .note {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: var(--s2) var(--s5);
    border-bottom: 1px solid var(--line);
    background: rgb(226 182 92 / 0.08);
    font-size: var(--t-sm);
  }
  .content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  @media (max-width: 1280px) {
    .tab .label {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip: rect(0 0 0 0);
    }
    .tab {
      padding: 0 var(--s3);
    }
  }
</style>
