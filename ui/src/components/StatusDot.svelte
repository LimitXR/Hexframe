<script lang="ts">
  import type { UserStatus } from "../lib/types";
  let { status }: { status: UserStatus } = $props();
  import { tr } from "../lib/i18n.svelte";
  const label = $derived<Record<UserStatus, string>>({
    ingame: tr("En el juego", "In game"),
    online: tr("Conectado", "Online"),
    offline: tr("Desconectado", "Offline"),
    invisible: tr("Desconectado", "Offline"),
  });
</script>

<span class="st {status}"><span class="dot" aria-hidden="true"></span>{label[status]}</span>

<style>
  .st {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: var(--t-xs);
    color: var(--muted);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--offline);
  }
  .ingame .dot {
    background: var(--ingame);
  }
  .online .dot {
    background: var(--online);
  }
  .ingame {
    color: var(--ingame);
  }
</style>
