// Idioma de la interfaz. Inglés por defecto; español opcional.
export type UiLang = "en" | "es";

export const i18n = $state<{ lang: UiLang }>({ lang: "en" });

/** Texto en el idioma actual: `tr("Buscar", "Search")`. Reactivo al cambiar de idioma. */
export function tr(es: string, en: string): string {
  return i18n.lang === "es" ? es : en;
}

export function locale(): string {
  return i18n.lang === "es" ? "es-AR" : "en-US";
}
