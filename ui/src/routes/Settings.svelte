<script lang="ts">
  import { onMount } from "svelte";
  import { api, errorText } from "../lib/api";
  import { showToast } from "../lib/nav.svelte";
  import { hotkeyFromEvent } from "../lib/hotkey";
  import { listen } from "@tauri-apps/api/event";
  import type { Account, Settings } from "../lib/types";

  let { onsaved }: { onsaved: (s: Settings) => void } = $props();
  let s = $state<Settings | null>(null);
  let capturing = $state(false);
  let error = $state<string | null>(null);

  let account = $state<Account | null>(null);
  let waitingLogin = $state(false);
  let accountError = $state<string | null>(null);

  onMount(() => {
    api.settings().then((v) => (s = v));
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
    showToast("Sesión cerrada");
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
      s = await api.saveSettings({ ...s, alert_interval_min: Math.max(1, Math.floor(s.alert_interval_min)) });
      error = s.hotkey_error ?? null;
      onsaved(s);
      if (!error) showToast("Configuración guardada");
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<section class="wrap">
  <h1>Configuración</h1>
  <div class="account" aria-labelledby="acc-title">
    <h2 id="acc-title">Cuenta de warframe.market</h2>
    {#if account?.logged_in}
      <p class="acc-line">
        Sesión iniciada{#if account.name}{" como "}<strong>{account.name}</strong>{/if}.
        {#if account.error}<span class="help">No pude comprobarla: {account.error}</span>{/if}
      </p>
      <div><button class="btn" type="button" onclick={logout}>Cerrar sesión</button></div>
    {:else}
      <p class="help">
        Para vender, iniciá sesión con la página oficial: entrás como siempre (Steam, Google o email).
        Hexframe solo guarda la sesión en tu PC, nunca tu contraseña.
      </p>
      <div>
        <button class="btn primary" type="button" onclick={login}>
          {waitingLogin ? "Esperando que inicies sesión…" : "Iniciar sesión"}
        </button>
      </div>
    {/if}
    {#if accountError}<span class="err" role="alert">{accountError}</span>{/if}
  </div>
  {#if s}
    <form onsubmit={save}>
      <div class="field">
        <span id="hk-label">Atajo para abrir el overlay encima del juego</span>
        <button
          type="button"
          class="input hk"
          aria-labelledby="hk-label"
          aria-describedby="hk-help"
          onclick={() => (capturing = true)}
          onkeydown={capture}
          onblur={() => (capturing = false)}
        >
          {capturing ? "Pulsa la combinación…" : s.hotkey}
        </button>
        <span id="hk-help" class="help">Haz clic y pulsa una combinación con Ctrl, Alt o Shift. Esc cancela.</span>
        {#if s.hotkey_error || error}<span class="err" role="alert">{s.hotkey_error ?? error}</span>{/if}
      </div>

      <label class="field">
        Revisar avisos de precio cada
        <span class="row">
          <input class="input num short" type="number" min="1" max="120" bind:value={s.alert_interval_min} />
          <span>minutos</span>
        </span>
      </label>

      <label class="check">
        <input type="checkbox" bind:checked={s.autostart} />
        <span>Iniciar con Windows <span class="help">Los avisos solo llegan si la app está abierta en la bandeja.</span></span>
      </label>

      <div><button class="btn primary" type="submit">Guardar configuración</button></div>
    </form>
  {/if}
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
  .row {
    display: flex;
    align-items: center;
    gap: var(--s2);
    color: var(--text);
  }
  .short {
    width: 88px;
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
