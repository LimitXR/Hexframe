<script lang="ts">
  import { fmt } from "../lib/api";
  let { value, size = "md" }: { value: number | null; size?: "md" | "lg" } = $props();
</script>

<span class="price {size}">
  {#if value === null}<span class="none">—</span>{:else}{fmt(value)}<span class="unit">p</span>{/if}
</span>

<style>
  .price {
    font-family: var(--font-display);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    color: var(--platinum);
    letter-spacing: 0.01em;
    white-space: nowrap;
  }
  .md {
    font-size: var(--t-lg);
  }
  .lg {
    font-size: var(--t-2xl);
    line-height: 1;
  }
  .unit {
    margin-left: 2px;
    font-size: 0.6em;
    font-weight: 500;
    color: var(--muted);
  }
  .none {
    color: var(--muted);
  }
</style>
