<script lang="ts">
  import type { StatusFilter } from "../lib/types";
  let { value, onchange }: { value: StatusFilter; onchange: (v: StatusFilter) => void } = $props();
  import { tr } from "../lib/i18n.svelte";
  const options = $derived<{ v: StatusFilter; label: string; dot: string }[]>([
    { v: "all", label: tr("Todos", "All"), dot: "all" },
    { v: "online", label: tr("Conectado", "Online"), dot: "online" },
    { v: "ingame", label: tr("En el juego", "In game"), dot: "ingame" },
  ]);
</script>

<div class="seg" role="radiogroup" aria-label={tr("Estado", "Status")}>
  {#each options as o}
    <button role="radio" aria-checked={value === o.v} class={["opt", { on: value === o.v }]} onclick={() => onchange(o.v)}>
      <span class="dot {o.dot}" aria-hidden="true"></span>{o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-md);
    background: var(--void-solid);
  }
  .opt {
    display: inline-flex;
    align-items: center;
    gap: var(--s2);
    height: 30px;
    padding: 0 var(--s3);
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--muted);
    font-size: var(--t-sm);
    font-weight: 500;
  }
  .opt:hover {
    color: var(--text);
  }
  .opt.on {
    background: var(--raised);
    color: var(--text);
    box-shadow: inset 0 0 0 1px var(--line-strong);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--muted);
  }
  .dot.online {
    background: var(--online);
  }
  .dot.ingame {
    background: var(--ingame);
  }
  .dot.all {
    background: transparent;
    box-shadow: inset 0 0 0 1.5px var(--muted);
  }
</style>
