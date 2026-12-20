<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { clock, rot, loadRotations, refreshIfDue, countdown, localTime, stateTone, shownFissures, setFissureMode } from "../lib/rotations.svelte";
  const fissures = $derived(rot.data ? shownFissures(rot.data) : []);
  import ErrorBanner from "../components/ErrorBanner.svelte";

  onMount(() => {
    loadRotations();
  });
  $effect(() => {
    clock.now;
    refreshIfDue();
  });

  const NEXT: Record<string, string> = {
    Día: "Noche", Noche: "Día", Cálido: "Frío", Frío: "Cálido", Fass: "Vome", Vome: "Fass",
    Corpus: "Grineer", Grineer: "Corpus",
    Alegría: "Ira", Ira: "Envidia", Envidia: "Pena", Pena: "Miedo", Miedo: "Alegría",
    Day: "Night", Night: "Day", Warm: "Cold", Cold: "Warm",
    Joy: "Anger", Anger: "Envy", Envy: "Sorrow", Sorrow: "Fear", Fear: "Joy",
  };
  const d = $derived(rot.data);
  let refreshing = $state(false);
  async function refresh() {
    refreshing = true;
    await loadRotations(true);
    refreshing = false;
  }
</script>

<section class="page" aria-labelledby="rot-title">
  <div class="head">
    <h1 id="rot-title">{tr("Rotaciones", "Rotations")}</h1>
    <button class="btn ghost" onclick={refresh} disabled={refreshing}>
      <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" /></svg>
      {refreshing ? tr("Actualizando…", "Refreshing…") : tr("Actualizar", "Refresh")}
    </button>
  </div>

  {#if rot.error}
    <ErrorBanner text={rot.error} action={tr("Reintentar", "Retry")} onaction={refresh} />
  {/if}

  {#if !d}
    <div class="row3">{#each Array(3) as _}<div class="sk tall"></div>{/each}</div>
  {:else}
    <div class="row3">
      <article class="card">
        <h2>{tr("Reinicios y Baro", "Resets and Baro")}</h2>
        <dl class="timers">
          <div><dt>{tr("Reinicio diario", "Daily reset")}</dt><dd class="num">{countdown(d.daily_reset, clock.now)}</dd></div>
          <div><dt>{tr("Reinicio semanal", "Weekly reset")}</dt><dd class="num">{countdown(d.weekly_reset, clock.now)}</dd></div>
          {#if d.baro}
            {#if d.baro.active || d.baro.activation <= clock.now}
              <div><dt>{tr("Baro Ki'Teer se va en", "Baro Ki'Teer leaves in")}</dt><dd class="num gold">{countdown(d.baro.expiry, clock.now)}</dd></div>
              <p class="note">{tr(`Está en ${d.baro.location}.`, `At ${d.baro.location}.`)}</p>
            {:else}
              <div><dt>{tr("Baro Ki'Teer llega en", "Baro Ki'Teer arrives in")}</dt><dd class="num gold">{countdown(d.baro.activation, clock.now)}</dd></div>
              <p class="note">{localTime(d.baro.activation)}{tr(" en ", " at ")}{d.baro.location}.</p>
            {/if}
          {/if}
        </dl>
      </article>

      <article class="card">
        <h2>{tr("Arbitraje", "Arbitration")}</h2>
        {#if d.arbitration}
          <p class="node">{d.arbitration.node}</p>
          <p class="sub">{d.arbitration.mission}{d.arbitration.faction ? `, ${d.arbitration.faction}` : ""}</p>
          <p class="ends">{tr("Termina en", "Ends in")} <span class="num">{countdown(d.arbitration.end, clock.now)}</span></p>
        {:else}
          <p class="muted">{tr("No pude cargar el calendario de arbitrajes.", "Couldn't load the arbitration schedule.")}</p>
        {/if}
        {#if d.next_arbitrations.length}
          <h3>{tr("Próximos", "Next")}</h3>
          <ul class="list">
            {#each d.next_arbitrations as a (a.start)}
              <li><span class="when num">{localTime(a.start)}</span><span class="what">{a.node}</span><span class="muted">{a.mission}</span></li>
            {/each}
          </ul>
        {/if}
      </article>

      <article class="card">
        <div class="fhead">
          <h2>{tr("Fisuras del Vacío", "Void Fissures")}</h2>
          <div class="fmode" role="radiogroup" aria-label={tr("Tipo de fisuras", "Fissure type")}>
            <button role="radio" aria-checked={rot.fissureMode === "normal"} onclick={() => setFissureMode("normal")}>{tr("Normal", "Normal")}</button>
            <button role="radio" class="steel" aria-checked={rot.fissureMode === "steel"} onclick={() => setFissureMode("steel")}>{tr("Camino de Acero", "Steel Path")}</button>
          </div>
        </div>
        {#if fissures.length}
          <ul class="list fissures">
            {#each fissures as f (f.node + f.tier + f.expiry)}
              <li>
                <span class="tag">{f.tier}</span>
                <span class="what" title="{f.mission}, {f.node}"><strong>{f.mission}</strong> <span class="muted-i">{f.node}</span></span>
                <span class="num">{countdown(f.expiry, clock.now)}</span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="muted">
            {rot.fissureMode === "steel"
              ? tr("No hay fisuras del Camino de Acero activas ahora.", "No Steel Path fissures active right now.")
              : tr("No hay fisuras normales activas ahora.", "No normal fissures active right now.")}
          </p>
        {/if}
      </article>
    </div>

    <h2 class="section">{tr("Mundos abiertos", "Open worlds")}</h2>
    <div class="cycles">
      {#each d.cycles as c (c.key)}
        <article class="cycle" style:--tone={stateTone(c.state)}>
          <p class="place">{c.place}</p>
          <p class="state"><span class="dot" aria-hidden="true"></span>{c.state}</p>
          <p class="left">{tr("Termina en", "Ends in")}</p>
          <p class="big num">{countdown(c.expiry, clock.now)}</p>
          {#if NEXT[c.state]}<p class="after">{tr("Después", "Next")}: {NEXT[c.state]}</p>{/if}
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .page {
    padding: var(--s5) var(--s6) var(--s6);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: var(--s4);
  }
  h1 {
    margin: 0;
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  h2 {
    margin: 0 0 var(--s3);
    font: 600 var(--t-md) / 1.3 var(--font-display);
  }
  h2.section {
    margin: var(--s6) 0 var(--s3);
    font-size: var(--t-lg);
  }
  h3 {
    margin: var(--s4) 0 var(--s2);
    font: 500 var(--t-sm) / 1.3 var(--font-body);
    color: var(--muted);
  }
  .row3 {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--s4);
  }
  .card {
    padding: var(--s4) var(--s5);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
  }
  .timers {
    margin: 0;
    display: grid;
    gap: var(--s3);
  }
  .timers div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--s3);
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    font: 600 var(--t-md) / 1.2 var(--font-display);
  }
  .gold {
    color: var(--gold);
  }
  .note {
    margin: calc(-1 * var(--s2)) 0 0;
    font-size: var(--t-sm);
    color: var(--muted);
  }
  .node {
    margin: 0;
    font: 600 var(--t-lg) / 1.2 var(--font-display);
  }
  .sub {
    margin: var(--s1) 0 0;
    color: var(--platinum);
  }
  .ends {
    margin: var(--s2) 0 0;
    color: var(--muted);
  }
  .ends .num {
    color: var(--text);
    font-weight: 600;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .list li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: baseline;
    gap: var(--s3);
    padding: var(--s2) 0;
    border-top: 1px solid var(--line);
    font-size: var(--t-sm);
  }
  .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .when {
    color: var(--muted);
  }
  .tag {
    padding: 1px var(--s2);
    border-radius: var(--r-sm);
    border: 1px solid var(--line-strong);
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .fhead {
    margin-bottom: var(--s3);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    flex-wrap: wrap;
  }
  .fhead h2 {
    margin: 0;
  }
  .fmode {
    display: inline-flex;
    padding: 2px;
    gap: 2px;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
  }
  .fmode button {
    border: 0;
    background: transparent;
    color: var(--muted);
    padding: 4px 10px;
    border-radius: 4px;
    font: 500 var(--t-xs) / 1.2 var(--font-body);
    cursor: pointer;
  }
  .fmode button:hover {
    color: var(--text);
  }
  .fmode button[aria-checked="true"] {
    background: var(--raised);
    color: var(--text);
  }
  .fmode button.steel[aria-checked="true"] {
    color: var(--danger);
  }
  .fmode button:focus-visible {
    outline: 2px solid var(--gold);
    outline-offset: 1px;
  }
  .tag {
    min-width: 64px;
    text-align: center;
  }
  .fissures {
    max-height: 300px;
    overflow-y: auto;
    padding-right: var(--s3);
    margin-right: calc(-1 * var(--s2));
    scrollbar-gutter: stable;
  }
  .what strong {
    font-weight: 600;
  }
  .muted-i {
    color: var(--muted);
  }
  .muted {
    margin: 0;
    color: var(--muted);
    font-size: var(--t-sm);
  }
  .cycles {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: var(--s4);
  }
  .cycle {
    position: relative;
    padding: var(--s4) var(--s5) var(--s5);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: linear-gradient(180deg, color-mix(in srgb, var(--tone) 10%, var(--deep)), var(--deep) 70%);
    overflow: hidden;
  }
  .cycle::before {
    content: "";
    position: absolute;
    inset: 0 0 auto;
    height: 3px;
    background: var(--tone);
  }
  .cycle p {
    margin: 0;
  }
  .place {
    color: var(--muted);
    font-size: var(--t-sm);
  }
  .state {
    display: flex;
    align-items: center;
    gap: var(--s2);
    margin-top: var(--s1) !important;
    font: 600 var(--t-xl) / 1.2 var(--font-display);
    color: var(--tone);
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--tone);
    box-shadow: 0 0 10px var(--tone);
  }
  .left {
    margin-top: var(--s4) !important;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .big {
    font: 600 var(--t-xl) / 1.2 var(--font-display);
  }
  .after {
    margin-top: var(--s2) !important;
    font-size: var(--t-sm);
    color: var(--muted);
  }
  .sk {
    border-radius: var(--r-md);
    background: linear-gradient(90deg, var(--deep), var(--raised), var(--deep));
    background-size: 200% 100%;
    animation: shimmer 1.2s linear infinite;
  }
  .sk.tall {
    height: 220px;
  }
  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
  @media (max-width: 1100px) {
    .row3 {
      grid-template-columns: 1fr;
    }
    .cycles {
      grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    }
  }
</style>
