// Wrappers tipados de los comandos de Tauri.
import { invoke } from "@tauri-apps/api/core";
import { locale, tr } from "./i18n.svelte";
import type { Account, MyOrder, Presence, Keep, PresenceStatus, Rotations, Cart, CatalogStatus, Favorite, Item, OrderRow, RankMode, SearchResult, SetComparison, Settings, StatusFilter } from "./types";

export const api = {
  catalogStatus: () => invoke<CatalogStatus>("catalog_status"),
  retryCatalog: () => invoke<void>("retry_catalog"),
  search: (query: string) => invoke<SearchResult[]>("search_items", { query }),
  item: (slug: string) => invoke<Item>("get_item", { slug }),
  orders: (slug: string, status: StatusFilter, minPrice: number | null, maxPrice: number | null, force = false, kind: "sell" | "buy" = "sell") =>
    invoke<OrderRow[]>("get_orders", { slug, status, minPrice, maxPrice, force, kind }),
  getOnlyMaxed: () => invoke<boolean>("get_only_maxed"),
  setOnlyMaxed: (v: boolean) => invoke<void>("set_only_maxed", { v }),
  copyWhisper: (slug: string, orderId: string) => invoke<boolean>("copy_whisper", { slug, orderId }),
  compareSet: (slug: string) => invoke<SetComparison>("compare_set", { slug }),
  recents: () => invoke<SearchResult[]>("recents"),
  pushRecent: (slug: string) => invoke<void>("push_recent", { slug }),
  favorites: () => invoke<Favorite[]>("favorites"),
  isFavorite: (slug: string, rankMode: RankMode | null) => invoke<boolean>("is_favorite", { slug, rankMode }),
  toggleFavorite: (slug: string, rankMode: RankMode | null) => invoke<boolean>("toggle_favorite", { slug, rankMode }),
  cart: () => invoke<Cart>("cart"),
  cartCount: () => invoke<number>("cart_count"),
  cartAdd: (slug: string, orderId: string, quantity: number) => invoke<Cart>("cart_add", { slug, orderId, quantity }),
  cartRemove: (id: string) => invoke<Cart>("cart_remove", { id }),
  cartSetQuantity: (id: string, quantity: number) => invoke<Cart>("cart_set_quantity", { id, quantity }),
  cartRefresh: () => invoke<Cart>("cart_refresh"),
  cartCopyWhisper: (id: string) => invoke<boolean>("cart_copy_whisper", { id }),
  settings: () => invoke<Settings>("settings"),
  saveSettings: (s: Settings) => invoke<Settings>("save_settings", { s }),
  hide: () => invoke<void>("hide_window"),
  minimize: () => invoke<void>("minimize_window"),
  windowMode: () => invoke<"overlay" | "window">("window_mode"),
  rotations: (force: boolean) => invoke<Rotations>("rotations", { force }),
  setLanguage: (language: "en" | "es") => invoke<Settings>("set_language", { language }),
  finishWelcome: () => invoke<Settings>("finish_welcome"),
  setFissureMode: (mode: "normal" | "steel") => invoke<Settings>("set_fissure_mode", { mode }),
  account: () => invoke<Account>("account_status"),
  loginStart: () => invoke<void>("login_start"),
  logout: () => invoke<Account>("logout"),
  presence: () => invoke<Presence>("presence_get"),
  setPresence: (status: PresenceStatus, keep: Keep) => invoke<Presence>("presence_set", { status, keep }),
  presenceAuto: () => invoke<Presence>("presence_auto"),
  myOrders: () => invoke<MyOrder[]>("my_orders"),
  suggestPrice: (slug: string, rank: number | null, kind: "sell" | "buy" = "sell") => invoke<number | null>("suggest_price", { slug, rank, kind }),
  createOrder: (slug: string, kind: "sell" | "buy", platinum: number, quantity: number, rank: number | null, visible: boolean) =>
    invoke<MyOrder>("create_order", { slug, kind, platinum, quantity, rank, visible }),
  updateMyOrder: (id: string, slug: string, changes: { platinum?: number; quantity?: number; visible?: boolean }) =>
    invoke<MyOrder>("update_my_order", { id, slug, platinum: changes.platinum ?? null, quantity: changes.quantity ?? null, visible: changes.visible ?? null }),
  closeMyOrder: (id: string, slug: string) => invoke<void>("close_my_order", { id, slug }),
  deleteMyOrder: (id: string, slug: string) => invoke<void>("delete_my_order", { id, slug }),
};

/** Texto legible de un error devuelto por un comando. */
export function errorText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : tr("Algo falló. Probá de nuevo.", "Something went wrong. Try again.");
}

export const fmt = (n: number) => new Intl.NumberFormat(locale()).format(n);
