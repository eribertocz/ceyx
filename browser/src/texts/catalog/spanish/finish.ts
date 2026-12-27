/**
 * The Spanish texts of the finished screens of 0.4.0 (NAV-21) and of an identifier for machines
 * (DSG-11.6), in the subset of ICU MessageFormat of ENG-3.17.
 */
import type { ENGLISH_FINISH } from "../english/finish";

/** The Spanish texts of the finished screens of 0.4.0, with the keys of the English ones. */
export const SPANISH_FINISH: Readonly<Record<keyof typeof ENGLISH_FINISH, string>> = {
  "home.question": "¿Qué quiere encontrar?",
  "home.question.what": "Carpetas y tableros de {name}.",
  "folders.personal": "Carpeta personal",
  "folders.changed":
    "{count, plural, one {# cambio en esta carpeta} many {# cambios en esta carpeta} other {# cambios en esta carpeta}}",
  "folders.changed.unread": "Esta carpeta cambió",
  "folders.changed.show": "Ver",
  "folders.changed.added": "Nuevo",
  "folders.changed.edited": "Cambió",
  "admin.folders.who": "Quién tiene acceso",
  "admin.folders.level": "{group}: {level}",
  "admin.folders.depth": "Nivel {level}",
  "admin.folders.nobody": "Ningún grupo",
  "admin.health.well": "Todo funciona",
  "admin.health.attention":
    "{count, plural, one {# punto necesita atención} many {# puntos necesitan atención} other {# puntos necesitan atención}}",
  "activity.own.what": "Solo lo que hizo usted",
  "signin.panel": "Los datos de su empresa, en un solo lugar.",
  "signin.what": "Inicie sesión para ver sus tableros.",
  "common.copy": "Copiar {name}",
  "common.copied": "Copiado",
};
