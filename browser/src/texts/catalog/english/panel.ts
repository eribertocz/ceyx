/**
 * The English texts of the eight states of a panel (NAV-22.1, DSH-6.11).
 * A quotation mark is written `\u0022`, so that every text stands between double quotes, as the
 * check `texts` reads it.
 */
export const ENGLISH_PANEL = {
  "panel.loading": "Loading \u0022{title}\u0022",
  "panel.updating": "Updating",
  "panel.waited": "{count, plural, one {Waiting for # second} other {Waiting for # seconds}}",
  "panel.cancel": "Cancel the request",
  "panel.cancelled": "You cancelled this request.",
  "panel.no_results": "No data with these filters",
  "panel.no_results.filter": "{filter}: {value}",
  "panel.no_results.remove": "Remove the filter \u0022{filter}\u0022",
  "panel.no_results.none": "There is no data for this figure yet",
  "panel.waiting": "Choose \u0022{filter}\u0022 to see this panel",
  "panel.waiting.choose": "Choose",
  "panel.partial": "{part} could not be obtained",
  "panel.part.value": "The value",
  "panel.part.comparison": "The comparison",
  "panel.part.target": "The target",
  "panel.part.trend": "The trend",
  "panel.part.secondary": "A secondary value",
  "panel.part.ranking": "The ranking",
  "panel.not_current": "Not current",
  "panel.not_current.publication_gone":
    "The data of that moment is no longer kept. These figures stay until you update.",
  "panel.not_current.model_changed": "The model changed. These figures stay until you update.",
  "panel.not_current.past_only": "There is newer data. These figures stay until you update.",
  "panel.update": "Update",
  "panel.date.week": "W{week} {year}",
  "panel.date.quarter": "Q{quarter} {year}",
} as const;
