/**
 * The English texts of the KPI card and of the short form of a figure (NAV-22.1, DSG-4.5).
 * A quotation mark is written `\u0022`, so that every text stands between double quotes, as the
 * check `texts` reads it.
 */
export const ENGLISH_KPI = {
  "kpi.no_value": "no value",
  "kpi.no_basis": "no basis for comparison",
  "kpi.negative_base": "No percentage: the value compared with is negative",
  "kpi.in_progress": "in progress",
  "kpi.other_unit": "reference in another unit",
  "kpi.vs.previous_period": "vs previous period",
  "kpi.vs.last_year": "vs same period last year",
  "kpi.vs.target": "vs target",
  "kpi.vs.metric": "vs \u0022{name}\u0022",
  "kpi.vs.period": "vs {period}",
  "kpi.vs.ranges": "{now} against {then}",
  "kpi.points": "{value} pp",
  "kpi.target": "{percentage} of the target",
  "kpi.target.author": "author's reference",
  "kpi.trend.range":
    "{period, select, day {{count, plural, one {last day} other {last # days}}} week {{count, plural, one {last week} other {last # weeks}}} month {{count, plural, one {last month} other {last # months}}} quarter {{count, plural, one {last quarter} other {last # quarters}}} other {{count, plural, one {last year} other {last # years}}}}",
  "kpi.trend.lowest": "Lowest",
  "kpi.trend.highest": "Highest",
  "kpi.trend.last": "Latest",
  "kpi.short.thousand": "{value} K",
  "kpi.short.million": "{value} M",
  "kpi.short.billion": "{value} B",
  "kpi.negative": "minus {value}",
  "kpi.copy_value": "Copy value",
  "kpi.read.value": "{title}: {value}.",
  "kpi.read.no_value": "{title}: no value.",
  "kpi.read.change":
    "{direction, select, up {Up {change}} down {Down {change}} other {No change}} {label}.",
  "kpi.read.no_basis": "No basis for comparison {label}.",
  "kpi.read.target": "{percentage} of target {value}.",
  "kpi.read.status": "Status: {status}.",
  "kpi.read.trend":
    "Trend over {period, select, day {{count, plural, one {# day} other {# days}}} week {{count, plural, one {# week} other {# weeks}}} month {{count, plural, one {# month} other {# months}}} quarter {{count, plural, one {# quarter} other {# quarters}}} other {{count, plural, one {# year} other {# years}}}}: from {first} to {last}; lowest {lowest}, highest {highest}.",
  "kpi.read.data_as_of": "Data as of {instant}.",
  "kpi.overflow": "The change is too large to calculate",
  "kpi.status.good": "Good",
  "kpi.status.warning": "Attention",
  "kpi.status.bad": "Bad",
  "kpi.status.neutral": "Neutral",
} as const;
