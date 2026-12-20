<script lang="ts">
  import { toast } from "../lib/nav.svelte";
</script>

<div class="toast-region" role="status" aria-live="polite">
  {#if toast.text}
    <div class="toast">{toast.text}</div>
  {/if}
</div>

<style>
  .toast-region {
    position: absolute;
    left: 50%;
    bottom: var(--s5);
    transform: translateX(-50%);
    pointer-events: none;
  }
  .toast {
    padding: var(--s2) var(--s4);
    border-radius: var(--r-md);
    background: var(--platinum);
    color: #141827;
    font-weight: 600;
    font-size: var(--t-sm);
    animation: rise var(--dur) var(--ease);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
</style>
