<script lang="ts">
  import { tr } from "../lib/i18n.svelte";
  import { onMount } from "svelte";
  import { go } from "../lib/nav.svelte";
  import { clock, rot, loadRotations, refreshIfDue, countdown, stateTone, shownFissures } from "../lib/rotations.svelte";
  const fissureCount = $derived(rot.data ? shownFissures(rot.data).length : 0);

  onMount(() => {
    loadRotations();
  });
  $effect(() => {
    clock.now;
    refreshIfDue();
  });
  const d = $derived(rot.data);
</script>

<section class="panel" aria-labelledby="rs-title">
  <div class="panel-head">
    <h2 id="rs-title">{tr("Rotaciones", "Rotations")}</h2>
    <button class="btn ghost small" onclick={() => go({ name: "rotations" })}>{tr("Ver todo", "See all")}</button>
  </div>
  {#if !d}
    <p class="muted">{rot.error ?? tr("Cargando rotaciones…", "Loading rotations…")}</p>
  {:else}
    <ul class="rows">
      {#each d.cycles as c (c.key)}
        <li style:--tone={stateTone(c.state)}>
          <span class="place">{c.place}</span>
          <span class="state"><span class="dot" aria-hidden="true"></span>{c.state}</span>
          <span class="num t">{countdown(c.expiry, clock.now)}</span>
        </li>
      {/each}
      {#if d.arbitration}
        <li>
          <span class="place">{tr("Arbitraje", "Arbitration")}</span>
          <span class="state plain" title="{d.arbitration.node}, {d.arbitration.mission}">{d.arbitration.node}</span>
          <span class="num t">{countdown(d.arbitration.end, clock.now)}</span>
        </li>
      {/if}
      <li>
        <span class="place">{rot.fissureMode === "steel" ? tr("Fisuras (Acero)", "Fissures (Steel Path)") : tr("Fisuras", "Fissures")}</span>
        <span class="state plain">{fissureCount ? tr(`${fissureCount} activas`, `${fissureCount} active`) : tr("Ninguna activa", "None active")}</span>
        <span class="num t"></span>
      </li>
      {#if d.baro}
        <li>
          <span class="place">Baro Ki'Teer</span>
          <span class="state plain">{d.baro.activation <= clock.now ? tr("Se va en", "Leaves in") : tr("Llega en", "Arrives in")}</span>
          <span class="num t gold">{countdown(d.baro.activation <= clock.now ? d.baro.expiry : d.baro.activation, clock.now)}</span>
        </li>
      {/if}
      <li>
        <span class="place">{tr("Reinicio diario", "Daily reset")}</span>
        <span class="state plain"></span>
        <span class="num t">{countdown(d.daily_reset, clock.now)}</span>
      </li>
      <li>
        <span class="place">{tr("Reinicio semanal", "Weekly reset")}</span>
        <span class="state plain"></span>
        <span class="num t">{countdown(d.weekly_reset, clock.now)}</span>
      </li>
    </ul>
  {/if}
</section>

<style>
  .panel {
    padding: var(--s4) var(--s5);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
  }
  .panel-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: var(--s2);
  }
  h2 {
    margin: 0;
    font: 600 var(--t-lg) / 1.3 var(--font-display);
  }
  .small {
    min-height: 28px;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .rows {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .rows li {
    display: grid;
    grid-template-columns: 160px minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--s3);
    padding: var(--s3) 0;
    border-top: 1px solid var(--line);
  }
  .place {
    color: var(--muted);
    font-size: var(--t-sm);
  }
  .state {
    display: flex;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
    font-weight: 600;
    color: var(--tone, var(--text));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .state.plain {
    display: block;
    font-weight: 500;
    color: var(--text);
  }
  .dot {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--tone);
  }
  .t {
    font-weight: 600;
    white-space: nowrap;
  }
  .gold {
    color: var(--gold);
  }
  .muted {
    margin: 0;
    color: var(--muted);
    font-size: var(--t-sm);
  }
</style>
