<script lang="ts">
  let {
    src,
    fallback = null,
    size = 40,
    alt = "",
  }: { src: string | null; fallback?: string | null; size?: number; alt?: string } = $props();
  // 0: src, 1: fallback, 2: ícono vacío
  let step = $state(0);
  const current = $derived(step === 0 && src ? src : step <= 1 ? fallback : null);
  function onerror() {
    step = step === 0 && src && fallback ? 1 : 2;
  }
</script>

<span class="thumb" style:width="{size}px" style:height="{size}px">
  {#if current}
    <img src={current} {alt} width={size} height={size} loading="lazy" {onerror} />
  {:else}
    <svg viewBox="0 0 24 24" width={size * 0.5} height={size * 0.5} aria-hidden="true">
      <path d="M12 3 21 12 12 21 3 12Z" fill="none" stroke="currentColor" stroke-width="1.5" />
    </svg>
  {/if}
</span>

<style>
  .thumb {
    display: inline-grid;
    place-items: center;
    flex: none;
    border-radius: var(--r-sm);
    background: var(--deep);
    color: var(--line-strong);
    overflow: hidden;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
