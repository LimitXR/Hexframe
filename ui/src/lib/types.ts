// Espejo de los DTO de Rust (src-tauri/src/commands.rs y wfm-core).
export type UserStatus = "ingame" | "online" | "offline" | "invisible";
export type RankMode = "Lowest" | "Max";

export interface CatalogStatus {
  source: "Loading" | "Fresh" | "Cache" | "CacheStale" | "Error";
  error: string | null;
}

export interface SearchResult {
  slug: string;
  name: string;
  other_name: string | null;
  thumb_url: string | null;
}

export interface SetMember {
  slug: string;
  name: string;
  thumb_url: string | null;
  quantity: number;
}

export interface Item {
  id: string;
  slug: string;
  name: string;
  name_en: string;
  name_es: string | null;
  icon_url: string | null;
  thumb_url: string | null;
  wiki_link: string | null;
  trading_tax: number;
  ducats: number | null;
  vaulted: boolean | null;
  max_rank: number | null;
  set_root: boolean;
  quantity_in_set: number;
  is_ranked: boolean;
  /** Efecto en inglés por rango, desde el 0, y carta de la wiki (solo mods). */
  effect: { card: string | null; ranks: string[][] } | null;
  /** Set al que pertenece (o el propio set) y sus partes; null y vacío si no es de un set. */
  set: SetMember | null;
  parts: SetMember[];
}

export interface OrderRow {
  order_id: string;
  seller: string;
  status: UserStatus;
  platinum: number;
  quantity: number;
  reputation: number;
  rank: number | null;
}

export type StatusFilter = "all" | "connected" | "online" | "ingame";

export interface PartPrice {
  slug: string;
  name_en: string;
  quantity: number;
  unit_price: number | null;
}

export type SetVerdict =
  | { kind: "BuySet"; saves: number }
  | { kind: "BuyParts"; saves: number }
  | { kind: "Same" }
  | { kind: "MissingParts"; slugs: string[] }
  | { kind: "NoSetSellers" };

export interface SetComparison {
  set_price: number | null;
  parts: PartPrice[];
  parts_total: number | null;
  verdict: SetVerdict;
}

export interface Favorite {
  slug: string;
  rank_mode: RankMode | null;
  target_price: number | null;
  name: string;
  thumb_url: string | null;
  lowest_price: number | null;
}

export interface CartLine {
  id: string;
  slug: string;
  item_name_en: string;
  seller: string;
  order_id: string;
  platinum: number;
  quantity: number;
  rank: number | null;
  trading_tax: number;
  unavailable: boolean;
}

export interface Cart {
  lines: CartLine[];
  total_platinum: number;
  total_tax: number;
}

export interface Settings {
  hotkey: string;
  language: string;
  welcome_done: boolean;
  fissure_mode: "normal" | "steel";
  autostart: boolean;
  first_run_done: boolean;
  hotkey_error?: string | null;
}

export interface CycleView {
  key: "cetus" | "vallis" | "cambion" | "duviri" | "zariman";
  place: string;
  state: string;
  expiry: number;
}
export interface ArbiView {
  node: string;
  mission: string;
  faction: string;
  start: number;
  end: number;
}
export interface Rotations {
  cycles: CycleView[];
  baro: { active: boolean; location: string; activation: number; expiry: number } | null;
  /** Fisuras del Vacío del Camino de Acero. */
  fissures: { node: string; steel: boolean; tier: string; mission: string; expiry: number }[];
  arbitration: ArbiView | null;
  next_arbitrations: ArbiView[];
  daily_reset: number;
  weekly_reset: number;
  error: string | null;
}

export interface Account {
  logged_in: boolean;
  name: string | null;
  slug: string | null;
  error: string | null;
}

export interface MyOrder {
  id: string;
  type: "sell" | "buy";
  platinum: number;
  quantity: number;
  rank: number | null;
  visible: boolean;
  slug: string;
  name: string;
  thumb_url: string | null;
  max_rank: number | null;
}

export type PresenceStatus = "online" | "ingame" | "invisible";
export type Keep = { kind: "Session" } | { kind: "Minutes"; minutes: number } | { kind: "Forever" };
export interface Presence {
  logged_in: boolean;
  status: PresenceStatus;
  manual: boolean;
  keep_until: number | null;
  keep_forever: boolean;
  game_running: boolean;
  connected: boolean;
}
