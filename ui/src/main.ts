import "./app.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { api } from "./lib/api";
import { i18n } from "./lib/i18n.svelte";

// El idioma se lee antes de mostrar la ventana, para no ver un parpadeo de textos.
api
  .settings()
  .then((s) => (i18n.lang = s.language === "es" ? "es" : "en"))
  .catch(() => {})
  .finally(() => mount(App, { target: document.getElementById("app")! }));
