/**
 * The Spanish texts the base components of 0.3.0 draw themselves (DSG-10.3), in the subset of
 * ICU MessageFormat of ENG-3.17.
 */
import type { ENGLISH_COMPONENTS } from "../english/components";

/** The Spanish texts of the base components of 0.3.0, with the keys of the English ones. */
export const SPANISH_COMPONENTS: Readonly<Record<keyof typeof ENGLISH_COMPONENTS, string>> = {
  "component.text_field.limit": "{count} de {limit} caracteres",
  "component.load_more": "Cargar {count} más",
  "component.load_more.done":
    "{count, plural, one {# más cargado} many {# más cargados} other {# más cargados}}",
  "component.breadcrumb": "Ruta de la carpeta",
  "component.file.choose": "Elegir un archivo",
  "component.file.drop": "o suéltelo aquí",
  "component.file.accepts": "{kinds}, hasta {size}",
  "component.file.remove": "Quitar {name}",
  "component.file.wrong_kind": "Este tipo de archivo no se puede usar. Use {kinds}, hasta {size}.",
  "component.file.too_large": "Este archivo supera {size}.",
};
