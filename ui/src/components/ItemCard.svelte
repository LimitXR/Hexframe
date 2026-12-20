<script lang="ts">
  import Thumb from "./Thumb.svelte";
  import type { SearchResult } from "../lib/types";
  let { r, active = false, onopen }: { r: SearchResult; active?: boolean; onopen: () => void } = $props();
</script>

<button class={["card", { active }]} onclick={onopen}>
  <Thumb src={r.thumb_url} size={56} />
  <span class="names">
    <span class="name">{r.name}</span>
    {#if r.other_name}<span class="other">{r.other_name}</span>{/if}
  </span>
</button>

<style>
  .card {
    display: flex;
    align-items: center;
    gap: var(--s3);
    width: 100%;
    padding: var(--s3);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
    text-align: left;
    transition: border-color var(--dur) var(--ease), background var(--dur) var(--ease);
  }
  .card:hover,
  .card.active {
    border-color: var(--line-strong);
    background: var(--raised);
  }
  .card.active {
    border-color: var(--gold);
  }
  .names {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .other {
    color: var(--muted);
    font-size: var(--t-sm);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
