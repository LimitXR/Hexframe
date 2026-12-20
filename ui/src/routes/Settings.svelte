<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "../lib/api";
  import { showToast } from "../lib/nav.svelte";
  import { hotkeyFromEvent } from "../lib/hotkey";
  import { listen } from "@tauri-apps/api/event";
  import { getVersion } from "@tauri-apps/api/app";
  import type { Account, Settings } from "../lib/types";
  import { tr, i18n, type UiLang } from "../lib/i18n.svelte";
  import { loadRotations } from "../lib/rotations.svelte";

  let { onsaved }: { onsaved: (s: Settings) => void } = $props();
  let s = $state<Settings | null>(null);
  let capturing = $state(false);
  let error = $state<string | null>(null);

  let account = $state<Account | null>(null);
  let waitingLogin = $state(false);
  let accountError = $state<string | null>(null);
  let version = $state("");

  onMount(() => {
    api.settings().then((v) => (s = v));
    getVersion().then((v) => (version = v)).catch(() => {});
    refreshAccount();
    const un = [
      listen("account-changed", () => {
        waitingLogin = false;
        refreshAccount();
      }),
      listen("login-closed", () => (waitingLogin = false)),
    ];
    return () => un.forEach((p) => p.then((f) => f()));
  });

  async function refreshAccount() {
    try {
      account = await api.account();
    } catch (e) {
      accountError = errorText(e);
    }
  }

  async function login() {
    accountError = null;
    try {
      await api.loginStart();
      waitingLogin = true;
    } catch (e) {
      accountError = errorText(e);
    }
  }

  async function logout() {
    account = await api.logout();
    showToast(tr("Sesión cerrada", "Signed out"));
  }

  function capture(e: KeyboardEvent) {
    if (!capturing || !s) return;
    if (e.key === "Escape") {
      capturing = false;
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    const hk = hotkeyFromEvent(e);
    if (hk) {
      s.hotkey = hk;
      capturing = false;
    }
  }

  async function save(ev: SubmitEvent) {
    ev.preventDefault();
    if (!s) return;
    try {
      s = await api.saveSettings(s);
      error = s.hotkey_error ?? null;
      onsaved(s);
      if (!error) showToast(tr("Configuración guardada", "Settings saved"));
    } catch (e) {
      error = errorText(e);
    }
  }

  async function pickLang(lang: UiLang) {
    if (!s || s.language === lang) return;
    try {
      s = await api.setLanguage(lang);
      i18n.lang = lang;
      loadRotations(true);
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<section class="wrap">
  <h1>{tr("Configuración", "Settings")}</h1>
  <div class="account" aria-labelledby="acc-title">
    <h2 id="acc-title">{tr("Cuenta de warframe.market", "warframe.market account")}</h2>
    {#if account?.logged_in}
      <p class="acc-line">
        {tr("Sesión iniciada", "Signed in")}{#if account.name}{tr(" como ", " as ")}<strong>{account.name}</strong>{/if}.
        {#if account.error}<span class="help">{tr("No pude comprobarla:", "Couldn't verify it:")} {account.error}</span>{/if}
      </p>
      <div><button class="btn" type="button" onclick={logout}>{tr("Cerrar sesión", "Sign out")}</button></div>
    {:else}
      <p class="help">
        {tr(
          "Para vender, iniciá sesión con la página oficial: entrás como siempre (Steam, Google o email). Hexframe solo guarda la sesión en tu PC, nunca tu contraseña.",
          "To sell, sign in on the official page the way you always do (Steam, Google or email). Hexframe only keeps the session on your PC, never your password.",
        )}
      </p>
      <div>
        <button class="btn primary" type="button" onclick={login}>
          {waitingLogin ? tr("Esperando que inicies sesión…", "Waiting for you to sign in…") : tr("Iniciar sesión", "Sign in")}
        </button>
      </div>
    {/if}
    {#if accountError}<span class="err" role="alert">{accountError}</span>{/if}
  </div>
  {#if s}
    <div class="field">
      <span id="lang-label">{tr("Idioma", "Language")}</span>
      <div class="seg" role="radiogroup" aria-labelledby="lang-label">
        {#each [["en", "English"], ["es", "Español"]] as [code, name] (code)}
          <button
            type="button"
            role="radio"
            aria-checked={s.language === code}
            class={{ on: s.language === code }}
            onclick={() => pickLang(code as UiLang)}>{name}</button
          >
        {/each}
      </div>
      <span class="help">{tr("Los nombres de ítems usan la traducción oficial del juego.", "Item names use the game's official names.")}</span>
    </div>
    <form onsubmit={save}>
      <div class="field">
        <span id="hk-label">{tr("Atajo para abrir el overlay encima del juego", "Shortcut to open the overlay over the game")}</span>
        <button
          type="button"
          class="input hk"
          aria-labelledby="hk-label"
          aria-describedby="hk-help"
          onclick={() => (capturing = true)}
          onkeydown={capture}
          onblur={() => (capturing = false)}
        >
          {capturing ? tr("Pulsa la combinación…", "Press the keys…") : s.hotkey}
        </button>
        <span id="hk-help" class="help">{tr("Haz clic y pulsa una combinación con Ctrl, Alt o Shift. Esc cancela.", "Click, then press a combination with Ctrl, Alt or Shift. Esc cancels.")}</span>
        {#if s.hotkey_error || error}<span class="err" role="alert">{s.hotkey_error ?? error}</span>{/if}
      </div>

      <label class="check">
        <input type="checkbox" bind:checked={s.autostart} />
        <span>{tr("Iniciar con Windows", "Start with Windows")}</span>
      </label>

      <div><button class="btn primary" type="submit">{tr("Guardar configuración", "Save settings")}</button></div>
    </form>
  {/if}
  <div class="about" aria-labelledby="about-title">
    <h2 id="about-title">{tr("Acerca de", "About")}</h2>
    <p>Hexframe {version}</p>
    <p class="help">
      {tr(
        "Proyecto de fans, gratuito y sin fines de lucro. No está afiliado a Digital Extremes ni a warframe.market. Warframe es una marca de Digital Extremes Ltd.",
        "Free, non-commercial fan project. Not affiliated with Digital Extremes or warframe.market. Warframe is a trademark of Digital Extremes Ltd.",
      )}
    </p>
    <p class="help">
      {tr(
        "Hecho por LimitXR con ayuda de IA: gran parte del código lo escribió Claude (Anthropic).",
        "Made by LimitXR with AI assistance: much of the code was written by Claude (Anthropic).",
      )}
    </p>
    <p class="help">
      {tr(
        "Datos e imágenes: warframe.market, WFCD (warframe-items, warframestat.us), browse.wf y la WARFRAME Wiki.",
        "Data and images: warframe.market, WFCD (warframe-items, warframestat.us), browse.wf and the WARFRAME Wiki.",
      )}
    </p>
  </div>
</section>

<style>
  .wrap {
    padding: var(--s4) var(--s5) var(--s6);
    max-width: 560px;
  }
  h1 {
    margin: 0 0 var(--s4);
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  .account {
    display: grid;
    gap: var(--s3);
    padding-bottom: var(--s5);
    margin-bottom: var(--s5);
    border-bottom: 1px solid var(--line);
  }
  h2 {
    margin: 0;
    font: 600 var(--t-md) / 1.3 var(--font-display);
  }
  .acc-line {
    margin: 0;
  }
  .account .help {
    font-size: var(--t-sm);
  }
  form {
    display: grid;
    gap: var(--s5);
  }
  .hk {
    text-align: left;
    font-family: var(--font-display);
    width: 240px;
  }
  .help {
    display: block;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .err {
    color: var(--danger);
    font-size: var(--t-sm);
  }
  .seg {
    display: inline-flex;
    width: max-content;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    padding: 2px;
    gap: 2px;
  }
  .seg button {
    border: 0;
    background: transparent;
    color: var(--muted);
    padding: 6px 14px;
    border-radius: 6px;
    font: inherit;
    cursor: pointer;
  }
  .seg button.on {
    background: var(--raised);
    color: var(--text);
  }
  .seg button:focus-visible {
    outline: 2px solid var(--gold);
    outline-offset: 1px;
  }
  .about {
    display: grid;
    gap: var(--s2);
    margin-top: var(--s6);
    padding-top: var(--s5);
    border-top: 1px solid var(--line);
  }
  .about p {
    margin: 0;
  }
  .about .help {
    font-size: var(--t-sm);
    max-width: 60ch;
  }
  .field + form {
    margin-top: var(--s5);
  }
  .check {
    display: flex;
    gap: var(--s3);
    align-items: flex-start;
  }
  .check input {
    margin-top: 5px;
    accent-color: var(--gold);
  }
</style>
