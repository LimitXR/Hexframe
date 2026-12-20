<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api, errorText } from "../lib/api";
  import { refreshAccount } from "../lib/nav.svelte";
  import { loadRotations } from "../lib/rotations.svelte";
  import { tr, i18n, type UiLang } from "../lib/i18n.svelte";
  import type { Account } from "../lib/types";

  let { ondone }: { ondone: () => void } = $props();

  let step = $state<"lang" | "login">("lang");
  let account = $state<Account | null>(null);
  let waiting = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);

  const LANGS: { code: UiLang; name: string; note: string }[] = [
    { code: "en", name: "English", note: "Original item names" },
    { code: "es", name: "Español", note: "Nombres oficiales del juego en español" },
  ];

  onMount(() => {
    api.account().then((a) => (account = a)).catch(() => {});
    const un = [
      listen("account-changed", async () => {
        waiting = false;
        account = await api.account();
        refreshAccount();
      }),
      listen("login-closed", () => (waiting = false)),
    ];
    return () => un.forEach((p) => p.then((f) => f()));
  });

  async function pick(code: UiLang) {
    if (i18n.lang === code) return;
    i18n.lang = code;
    try {
      await api.setLanguage(code);
      loadRotations(true);
    } catch (e) {
      error = errorText(e);
    }
  }

  async function login() {
    error = null;
    try {
      await api.loginStart();
      waiting = true;
    } catch (e) {
      error = errorText(e);
    }
  }

  async function finish() {
    busy = true;
    try {
      await api.finishWelcome();
      ondone();
    } catch (e) {
      error = errorText(e);
      busy = false;
    }
  }
</script>

<div class="welcome" role="dialog" aria-modal="true" aria-labelledby="wel-title" data-tauri-drag-region>
  <button class="btn ghost iconbtn close" onclick={() => api.hide()} aria-label={tr("Cerrar", "Close")} title={tr("Cerrar", "Close")}>
    <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
  </button>

  <div class="panel">
    <span class="mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" width="40" height="40"><path d="M12 2 22 12 12 22 2 12Z" fill="none" stroke="currentColor" stroke-width="1.6" /><path d="M12 8 16 12 12 16 8 12Z" fill="currentColor" /></svg>
    </span>

    {#if step === "lang"}
      <h1 id="wel-title">{tr("Bienvenido a Hexframe", "Welcome to Hexframe")}</h1>
      <p class="lead">
        {tr(
          "Precios de warframe.market encima del juego. Primero, elegí el idioma.",
          "warframe.market prices on top of the game. First, pick your language.",
        )}
      </p>
      <div class="langs" role="radiogroup" aria-label={tr("Idioma", "Language")}>
        {#each LANGS as l (l.code)}
          <button type="button" role="radio" aria-checked={i18n.lang === l.code} class={{ on: i18n.lang === l.code }} onclick={() => pick(l.code)}>
            <span class="name">{l.name}</span>
            <span class="sub">{l.note}</span>
          </button>
        {/each}
      </div>
      <div class="actions">
        <button class="btn primary" onclick={() => (step = "login")}>{tr("Continuar", "Continue")}</button>
      </div>
    {:else}
      <h1 id="wel-title">{tr("Conectá tu cuenta de warframe.market", "Connect your warframe.market account")}</h1>
      {#if account?.logged_in}
        <p class="lead ok">
          {tr("Sesión iniciada", "Signed in")}{#if account.name}{tr(" como ", " as ")}<strong>{account.name}</strong>{/if}.
        </p>
        <div class="actions">
          <button class="btn primary" onclick={finish} disabled={busy}>{tr("Empezar", "Get started")}</button>
        </div>
      {:else}
        <p class="lead">
          {tr(
            "Opcional. Hace falta para vender, publicar órdenes y mostrar tu estado. Entrás en la página oficial como siempre (Steam, Google o email); Hexframe nunca ve tu contraseña.",
            "Optional. You need it to sell, post orders and show your status. You sign in on the official page as usual (Steam, Google or email); Hexframe never sees your password.",
          )}
        </p>
        <div class="actions">
          <button class="btn primary" onclick={login}>
            {waiting ? tr("Esperando que inicies sesión…", "Waiting for you to sign in…") : tr("Iniciar sesión", "Sign in")}
          </button>
          <button class="btn ghost" onclick={finish} disabled={busy}>{tr("Ahora no", "Not now")}</button>
        </div>
        <p class="hint">{tr("Podés hacerlo después desde Configuración.", "You can do it later from Settings.")}</p>
      {/if}
      <button class="back" onclick={() => (step = "lang")}>{tr("Cambiar idioma", "Change language")}</button>
    {/if}
    {#if error}<p class="err" role="alert">{error}</p>{/if}
  </div>
</div>

<style>
  .welcome {
    position: absolute;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    background:
      radial-gradient(120% 80% at 50% 0%, rgb(226 182 92 / 0.08), transparent 60%),
      var(--void-solid);
    border-radius: var(--r-lg);
  }
  .close {
    position: absolute;
    top: var(--s3);
    right: var(--s3);
  }
  .panel {
    width: min(440px, calc(100% - 48px));
    display: grid;
    gap: var(--s4);
  }
  .mark {
    color: var(--gold);
    display: inline-flex;
  }
  h1 {
    margin: 0;
    font: 600 var(--t-xl) / 1.15 var(--font-display);
    text-wrap: balance;
  }
  .lead {
    margin: 0;
    color: var(--muted);
    line-height: 1.5;
  }
  .lead.ok {
    color: var(--text);
  }
  .langs {
    display: grid;
    gap: var(--s2);
  }
  .langs button {
    display: grid;
    gap: 2px;
    text-align: left;
    padding: var(--s3) var(--s4);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    background: var(--deep);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .langs button:hover {
    border-color: var(--muted);
  }
  .langs button.on {
    border-color: var(--gold);
    background: var(--raised);
  }
  .langs button:focus-visible,
  .back:focus-visible {
    outline: 2px solid var(--gold);
    outline-offset: 2px;
  }
  .name {
    font: 600 var(--t-md) / 1.3 var(--font-display);
  }
  .sub {
    font-size: var(--t-sm);
    color: var(--muted);
  }
  .actions {
    display: flex;
    gap: var(--s2);
    margin-top: var(--s2);
  }
  .hint {
    margin: 0;
    font-size: var(--t-sm);
    color: var(--muted);
  }
  .back {
    justify-self: start;
    border: 0;
    background: none;
    padding: 0;
    color: var(--muted);
    font: inherit;
    font-size: var(--t-sm);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
  .back:hover {
    color: var(--text);
  }
  .err {
    margin: 0;
    color: var(--danger);
    font-size: var(--t-sm);
  }
</style>
