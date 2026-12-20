<script lang="ts">
  import type { UserStatus } from "../lib/types";
  let { status }: { status: UserStatus } = $props();
  const label: Record<UserStatus, string> = { ingame: "En el juego", online: "Conectado", offline: "Desconectado", invisible: "Desconectado" };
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
