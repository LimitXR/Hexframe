import { locale } from "./i18n.svelte";
// Rotaciones del juego compartidas entre Inicio y la sección Rotaciones, con un reloj que late cada segundo.
import { api, errorText } from "./api";
import type { Rotations } from "./types";

export const clock = $state({ now: Date.now() });
// El reloj solo late con la ventana a la vista: oculta en la bandeja no gasta CPU.
let ticker: ReturnType<typeof setInterval> | null = null;
function syncTicker() {
  if (document.visibilityState === "visible") {
    clock.now = Date.now();
    ticker ??= setInterval(() => (clock.now = Date.now()), 1000);
  } else if (ticker) {
    clearInterval(ticker);
    ticker = null;
  }
}
document.addEventListener("visibilitychange", syncTicker);
syncTicker();

export type FissureMode = "normal" | "steel";

export const rot = $state<{ data: Rotations | null; error: string | null; fetchedAt: number; fissureMode: FissureMode }>({
  data: null,
  error: null,
  fetchedAt: 0,
  fissureMode: "steel",
});

/** Fisuras del tipo elegido (normal o Camino de Acero). */
export function shownFissures(d: Rotations) {
  const steel = rot.fissureMode === "steel";
  return d.fissures.filter((f) => f.steel === steel && f.expiry > clock.now);
}

/** Cambia el tipo de fisuras y lo guarda para siempre. */
export function setFissureMode(mode: FissureMode) {
  rot.fissureMode = mode;
  api.setFissureMode(mode).catch(() => {});
}

let inflight: Promise<void> | null = null;

export function loadRotations(force = false): Promise<void> {
  if (inflight) return inflight;
  const p = api
    .rotations(force)
    .then((d) => {
      rot.data = d;
      rot.error = d.error;
    })
    .catch((e) => {
      rot.error = errorText(e);
    })
    .finally(() => {
      rot.fetchedAt = Date.now();
      inflight = null;
    });
  inflight = p;
  return p;
}

/** Vuelve a pedir datos si algún contador llegó a cero (como mucho cada 30 s) o cada 5 minutos. */
export function refreshIfDue() {
  const d = rot.data;
  const since = clock.now - rot.fetchedAt;
  if (inflight || since < 30_000) return;
  const ended =
    !!d &&
    (d.cycles.some((c) => c.expiry <= clock.now) ||
      (d.arbitration !== null && d.arbitration.end <= clock.now) ||
      d.fissures.some((c) => c.expiry <= clock.now));
  if (ended || since > 5 * 60_000) loadRotations(true);
}

/** "1d 6h 58m", "1h 58m 58s" o "4m 51s". */
export function countdown(until: number, now: number): string {
  let s = Math.max(0, Math.floor((until - now) / 1000));
  const d = Math.floor(s / 86400);
  s -= d * 86400;
  const h = Math.floor(s / 3600);
  s -= h * 3600;
  const m = Math.floor(s / 60);
  s -= m * 60;
  if (d > 0) return `${d}d ${h}h ${m}m`;
  if (h > 0) return `${h}h ${m}m ${s}s`;
  return `${m}m ${s}s`;
}

/** Hora local: "07:00" si es hoy, "jue 25 dic 11:00" si no (en el idioma de la app). */
export function localTime(ms: number): string {
  const d = new Date(ms);
  const today = d.toDateString() === new Date().toDateString();
  const opts: Intl.DateTimeFormatOptions = today
    ? { hour: "2-digit", minute: "2-digit" }
    : { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" };
  return new Intl.DateTimeFormat(locale(), opts).format(d);
}

/** Color de acento para cada estado de ciclo. */
export function stateTone(state: string): string {
  switch (state) {
    case "Día": case "Day": return "#f2c14e";
    case "Noche": case "Night": return "#7ba7ff";
    case "Cálido": case "Warm": return "#f08a4b";
    case "Frío": case "Cold": return "#7fd3e8";
    case "Fass": return "#f06a5a";
    case "Vome": return "#8f7bff";
    case "Alegría": case "Joy": return "#3fd0b6";
    case "Ira": case "Anger": return "#f06a5a";
    case "Envidia": case "Envy": return "#8fd14f";
    case "Pena": case "Sorrow": return "#7ba7ff";
    case "Miedo": case "Fear": return "#b48cff";
    case "Corpus": return "#5fb4ff";
    case "Grineer": return "#d9a441";
    default: return "#dbe5f0";
  }
}
