/**
 * The Spanish texts of the reload offer (ADM-11.2), in the subset of ICU MessageFormat of
 * ENG-3.17.
 */
import type { ENGLISH_RELOAD } from "../english/reload";

/** The Spanish texts of the reload offer, with the keys of the English ones. */
export const SPANISH_RELOAD: Readonly<Record<keyof typeof ENGLISH_RELOAD, string>> = {
  "reload.offer": "Hay una nueva versión de Ceyx. Vuelva a cargar la página para usarla.",
  "reload.action": "Volver a cargar",
};
