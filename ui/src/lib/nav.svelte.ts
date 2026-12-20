// Navegación interna y avisos breves.
export type View =
  | { name: "search" }
  | { name: "item"; slug: string }
  | { name: "favorites" }
  | { name: "cart" }
  | { name: "rotations" }
  | { name: "orders" }
  | { name: "settings" };

export const nav = $state<{ view: View; history: View[] }>({ view: { name: "search" }, history: [] });

export function go(view: View) {
  nav.history.push(nav.view);
  nav.view = view;
}

export function back() {
  nav.view = nav.history.pop() ?? { name: "search" };
}

export const toast = $state<{ text: string | null; pending: string | null }>({ text: null, pending: null });
let timer: ReturnType<typeof setTimeout> | undefined;

export function showToast(text: string) {
  toast.text = text;
  clearTimeout(timer);
  timer = setTimeout(() => (toast.text = null), 2600);
}

/** Aviso para mostrar la próxima vez que la ventana vuelva a aparecer (p. ej. tras copiar y ocultarse). */
export function toastOnNextShow(text: string) {
  toast.pending = text;
}

export const focusSearch = $state({ tick: 0 });

export const searchState = $state({ query: "" });

/** Cantidad de artículos en el carrito, para el contador del menú. */
export const cartState = $state({ count: 0 });

export async function refreshCartCount(count?: number) {
  const { api } = await import("./api");
  cartState.count = count ?? (await api.cartCount());
}

/** Filtros de vendedores que se mantienen mientras la app esté abierta. */
export const orderFilters = $state<{ status: import("./types").StatusFilter; kind: "sell" | "buy"; min: number | null; max: number | null }>({
  status: "all",
  kind: "sell",
  min: null,
  max: null,
});

/** Sesión de warframe.market (para mostrar Vender / Mis órdenes). */
export const accountState = $state<{ account: import("./types").Account | null }>({ account: null });

export async function refreshAccount() {
  const { api } = await import("./api");
  try {
    accountState.account = await api.account();
  } catch {
    accountState.account = null;
  }
}
