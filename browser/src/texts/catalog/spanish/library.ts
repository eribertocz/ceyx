/**
 * The Spanish texts of the addresses, the bars and Home of 0.3.0 (NAV-16, NAV-17), in the subset
 * of ICU MessageFormat of ENG-3.17.
 */
import type { ENGLISH_LIBRARY } from "../english/library";

/**
 * The Spanish texts of the addresses, the bars and Home of 0.3.0, with the keys of the English
 * ones.
 */
export const SPANISH_LIBRARY: Readonly<Record<keyof typeof ENGLISH_LIBRARY, string>> = {
  "screen.folders": "Carpetas",
  "screen.trash": "Papelera",
  "frame.search": "Buscar",
  "frame.pinned": "Fijados",
  "frame.pinned.error": "No se pudieron cargar los elementos fijados.",
  "frame.retrying":
    "Demasiadas solicitudes a la vez. Se volverá a intentar en {seconds, plural, one {# segundo} many {# segundos} other {# segundos}}.",
  "home.favorites": "Favoritos",
  "home.favorites.empty":
    "Aún no tiene favoritos. Agregue uno desde el menú de una carpeta o de un tablero.",
  "search.label": "Buscar en la biblioteca",
  "search.results": "Resultados para «{text}»",
  "search.count":
    "{count, plural, one {# resultado mostrado} many {# resultados mostrados} other {# resultados mostrados}}",
  "search.empty": "Nada coincide con «{text}». Revise la ortografía o busque menos palabras.",
  "search.back": "Volver al inicio",
  "kind.folder": "Carpeta",
  "kind.dashboard": "Tablero",
  "kind.pattern": "Patrón",
  "kind.library_panel": "Panel de biblioteca",
};
