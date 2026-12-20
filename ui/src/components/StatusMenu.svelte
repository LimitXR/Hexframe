<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api, errorText } from "../lib/api";
  import { showToast } from "../lib/nav.svelte";
  import type { Keep, Presence, PresenceStatus } from "../lib/types";

  let p = $state<Presence | null>(null);
  let open = $state(false);
  let root = $state<HTMLDivElement | null>(null);
  /** Opción de "mantener" elegida (índice en KEEPS). */
  let keepIdx = $state(0);
  let now = $state(Date.now());

  const KEEPS: { label: string; keep: Keep; title: string }[] = $derived([
    { label: "", keep: { kind: "Session" }, title: tr("Hasta cerrar Hexframe", "Until Hexframe closes") },
    { label: "30m", keep: { kind: "Minutes", minutes: 30 }, title: tr("30 minutos", "30 minutes") },
    { label: "1h", keep: { kind: "Minutes", minutes: 60 }, title: tr("1 hora", "1 hour") },
    { label: "2h", keep: { kind: "Minutes", minutes: 120 }, title: tr("2 horas", "2 hours") },
    { label: "4h", keep: { kind: "Minutes", minutes: 240 }, title: tr("4 horas", "4 hours") },
    { label: "8h", keep: { kind: "Minutes", minutes: 480 }, title: tr("8 horas", "8 hours") },
    { label: "", keep: { kind: "Forever" }, title: tr("Sin límite", "No limit") },
  ]);
  const OPTIONS: { value: PresenceStatus; label: string }[] = $derived([
    { value: "online", label: tr("En línea", "Online") },
    { value: "ingame", label: tr("En el juego", "In game") },
    { value: "invisible", label: "Invisible" },
  ]);
  const label = (s: PresenceStatus) => OPTIONS.find((o) => o.value === s)?.label ?? s;

  onMount(() => {
    api.presence().then((v) => (p = v));
    const un = listen<Presence>("presence-changed", (e) => (p = e.payload));
    const unAcc = listen("account-changed", () => api.presence().then((v) => (p = v)));
    const t = setInterval(() => (now = Date.now()), 30_000);
    return () => {
      un.then((f) => f());
      unAcc.then((f) => f());
      clearInterval(t);
    };
  });

  function onDocClick(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }

  function onKey(e: KeyboardEvent) {
    if (open && e.key === "Escape") {
      e.stopPropagation();
      open = false;
    }
  }

  async function toggle() {
    if (p && !p.logged_in) {
      try {
        await api.loginStart();
      } catch (e) {
        showToast(errorText(e));
      }
      return;
    }
    open = !open;
    if (open && p) {
      // Refleja lo que está vigente.
      keepIdx = p.keep_forever ? KEEPS.length - 1 : 0;
    }
  }

  async function choose(s: PresenceStatus) {
    try {
      p = await api.setPresence(s, KEEPS[keepIdx].keep);
    } catch (e) {
      showToast(errorText(e));
    }
  }

  async function pickKeep(i: number) {
    keepIdx = i;
    if (p?.manual) await choose(p.status);
  }

  async function auto() {
    p = await api.presenceAuto();
    keepIdx = 0;
  }

  function remaining(until: number): string {
    const m = Math.max(0, Math.round((until - now) / 60000));
    if (m < 60) return `${m} min`;
    return m % 60 ? `${Math.floor(m / 60)} h ${m % 60} min` : `${m / 60} h`;
  }

  const tone = $derived(!p || !p.logged_in || !p.connected ? "off" : p.status);
  const title = $derived(
    !p || !p.logged_in
      ? tr("Estado: sin sesión (tocá para iniciar sesión)", "Status: signed out (click to sign in)")
      : !p.connected
        ? tr(`Estado: ${label(p.status)} (conectando…)`, `Status: ${label(p.status)} (connecting…)`)
        : tr(`Estado: ${label(p.status)}`, `Status: ${label(p.status)}`),
  );
</script>

<svelte:window onclick={onDocClick} onkeydown={onKey} />

<div class="wrap" bind:this={root}>
  <button class="btn ghost trigger" onclick={toggle} aria-haspopup="dialog" aria-expanded={open} aria-label={title} {title}>
    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Zm-7 8c.6-3.4 3.4-5.5 7-5.5s6.4 2.1 7 5.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" /></svg>
    <span class="dot {tone}" aria-hidden="true"></span>
  </button>

  {#if open && p}
    <div class="menu" role="dialog" aria-label={tr("Tu estado en warframe.market", "Your warframe.market status")}>
      <p class="head">{tr("Tu estado", "Your status")}</p>
      <div class="opts" role="radiogroup" aria-label={tr("Estado", "Status")}>
        {#each OPTIONS as o}
          <button role="radio" aria-checked={p.status === o.value} class="opt" onclick={() => choose(o.value)}>
            <span class="dot {o.value}" aria-hidden="true"></span>
            {o.label}
            {#if p.status === o.value && !p.manual}<span class="auto">{tr("automático", "automatic")}</span>{/if}
          </button>
        {/each}
      </div>

      <p class="sub">{tr("Mantener estado por", "Keep status for")}</p>
      <div class="keeps" role="radiogroup" aria-label={tr("Mantener estado por", "Keep status for")}>
        {#each KEEPS as k, i}
          <button role="radio" aria-checked={keepIdx === i} class="keep" title={k.title} aria-label={k.title} onclick={() => pickKeep(i)}>
            {#if k.keep.kind === "Session"}
              <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M4.5 9.5a11 11 0 0 1 15 0M7.5 12.8a6.5 6.5 0 0 1 9 0M12 17h.01" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" /></svg>
            {:else if k.keep.kind === "Forever"}
              <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M12 12c-2-2.7-3.6-4-5.5-4a4 4 0 0 0 0 8c1.9 0 3.5-1.3 5.5-4Zm0 0c2 2.7 3.6 4 5.5 4a4 4 0 0 0 0-8c-1.9 0-3.5 1.3-5.5 4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" /></svg>
            {:else}{k.label}{/if}
          </button>
        {/each}
      </div>

      <p class="note">
        {#if p.manual}
          {#if p.keep_forever}{tr("Se mantiene hasta que lo cambies.", "Kept until you change it.")}
          {:else if p.keep_until}{tr(`Se mantiene ${remaining(p.keep_until)} más, aunque cierres Hexframe.`, `Kept for ${remaining(p.keep_until)} more, even if you close Hexframe.`)}
          {:else}{tr("Se mantiene hasta que cierres Hexframe.", "Kept until you close Hexframe.")}{/if}
          <button class="link" onclick={auto}>{tr("Volver a automático", "Back to automatic")}</button>
        {:else}
          {tr("Automático: En el juego mientras Warframe está abierto", "Automatic: In game while Warframe is open")}{#if p.game_running}{tr(" (abierto ahora)", " (open now)")}{/if}{tr(", si no En línea.", ", otherwise Online.")}
        {/if}
      </p>
      {#if !p.connected}<p class="note warn">{tr("Conectando con warframe.market…", "Connecting to warframe.market…")}</p>{/if}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .trigger {
    position: relative;
    width: 40px;
    height: 40px;
    padding: 0;
    justify-content: center;
    color: var(--muted);
  }
  .trigger:hover {
    color: var(--text);
  }
  .trigger .dot {
    position: absolute;
    right: 7px;
    bottom: 7px;
    width: 10px;
    height: 10px;
    border: 2px solid var(--void-solid);
    box-sizing: content-box;
  }
  .dot {
    display: inline-block;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    flex: none;
  }
  .dot.online {
    background: var(--online);
  }
  .dot.ingame {
    background: var(--ingame);
  }
  .dot.invisible,
  .dot.off {
    background: var(--offline);
  }
  .menu {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 50;
    width: 300px;
    padding: var(--s3);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    background: var(--raised);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.45);
  }
  .head,
  .sub {
    margin: 0 0 var(--s2);
    font: 600 var(--t-sm) / 1.2 var(--font-display);
  }
  .sub {
    margin-top: var(--s3);
    color: var(--muted);
    font-weight: 500;
  }
  .opts {
    display: grid;
    gap: 2px;
  }
  .opt {
    display: flex;
    align-items: center;
    gap: var(--s2);
    width: 100%;
    padding: 8px 10px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .opt:hover {
    background: var(--deep);
  }
  .opt[aria-checked="true"] {
    background: var(--deep);
    border-color: var(--line-strong);
  }
  .auto {
    margin-left: auto;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .keeps {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    border: 1px solid var(--line);
    border-radius: 8px;
    overflow: hidden;
  }
  .keep {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 32px;
    border: 0;
    border-left: 1px solid var(--line);
    background: none;
    color: var(--muted);
    font: 500 var(--t-xs) / 1 var(--font-body);
    cursor: pointer;
  }
  .keep:first-child {
    border-left: 0;
  }
  .keep:hover {
    color: var(--text);
  }
  .keep[aria-checked="true"] {
    background: var(--gold);
    color: var(--gold-ink);
  }
  .note {
    margin: var(--s3) 0 0;
    font-size: var(--t-xs);
    color: var(--muted);
    line-height: 1.5;
  }
  .warn {
    color: var(--gold);
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    color: var(--gold);
    font: inherit;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
</style>
