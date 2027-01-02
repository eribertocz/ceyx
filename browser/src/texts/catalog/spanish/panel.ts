/** The Spanish texts of the eight states of a panel (NAV-22.1, DSH-6.11). */
export const SPANISH_PANEL = {
  "panel.loading": "Cargando «{title}»",
  "panel.updating": "Actualizando",
  "panel.waited":
    "{count, plural, one {Esperando desde hace # segundo} many {Esperando desde hace # segundos} other {Esperando desde hace # segundos}}",
  "panel.cancel": "Cancelar la consulta",
  "panel.cancelled": "Usted canceló esta consulta.",
  "panel.no_results": "No hay datos con estos filtros",
  "panel.no_results.filter": "{filter}: {value}",
  "panel.no_results.remove": "Quitar el filtro «{filter}»",
  "panel.no_results.none": "Todavía no hay datos para esta cifra",
  "panel.waiting": "Elija «{filter}» para ver este panel",
  "panel.waiting.choose": "Elegir",
  "panel.partial": "No se pudo obtener: {part}",
  "panel.part.value": "el valor",
  "panel.part.comparison": "la comparación",
  "panel.part.target": "el objetivo",
  "panel.part.trend": "la tendencia",
  "panel.part.secondary": "un valor secundario",
  "panel.part.ranking": "la clasificación",
  "panel.not_current": "No actual",
  "panel.not_current.publication_gone":
    "Los datos de ese momento ya no se guardan. Estas cifras quedan hasta que actualice.",
  "panel.not_current.model_changed": "El modelo cambió. Estas cifras quedan hasta que actualice.",
  "panel.not_current.past_only":
    "Hay datos más recientes. Estas cifras quedan hasta que actualice.",
  "panel.update": "Actualizar",
  "panel.date.week": "S{week} {year}",
  "panel.date.quarter": "T{quarter} {year}",
} as const;
