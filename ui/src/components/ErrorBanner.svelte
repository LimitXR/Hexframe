<script lang="ts">
  let { text, action, onaction }: { text: string; action?: string; onaction?: () => void } = $props();
</script>

<div class="banner" role="alert">
  <span>{text}</span>
  {#if action && onaction}
    <button class="btn" onclick={onaction}>{action}</button>
  {/if}
</div>

<style>
  .banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s3);
    padding: var(--s2) var(--s4);
    border-bottom: 1px solid var(--line);
    background: rgb(240 122 106 / 0.1);
    color: var(--text);
    font-size: var(--t-sm);
  }
</style>
