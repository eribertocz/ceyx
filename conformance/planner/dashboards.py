"""Calls over any model: every kind of panel, comparison, range, filter and list the planner plans,
made from the fields and the metrics of its catalog.
"""
SESSIONS = (
    {"reference_time": "2028-02-29T12:00:00Z", "time_zone": "America/La_Paz"},
    {"reference_time": "2026-12-31T23:30:00Z", "time_zone": "Europe/Madrid"},
)
IDENTITY = "sha256:" + "0" * 64
LEVELS = ("day", "week", "month", "quarter", "year")
# The operators of CON-3.23 by the kind of the field, with values that fit it.
OF_TEXT = {"is": ["O'Brien"], "is_not": ["a"], "one_of": ["a", "b"], "none_of": ["a", "b"],
           "contains": ["50%"], "starts_with": ["_"], "ends_with": ["\\"]}
OF_ORDER = ("greater_than", "at_least", "less_than", "at_most")
OF_NUMBER = {"is": ["12.50"], "is_not": ["-1"], "one_of": ["1", "2.5"], "none_of": ["0"],
             "between": ["-10", "99999999999999999999.99"],
             **{operator: ["7"] for operator in OF_ORDER}}
OF_DATE = {"is": ["2026-02-28"], "is_not": ["2026-02-28"], "one_of": ["2026-02-28"],
           "none_of": ["2026-02-28"], "between": ["2026-01-01", "2026-01-31"],
           **{operator: ["2028-02-29"] for operator in OF_ORDER}}
OF_INSTANT = {"between": ["2026-01-01", "2026-01-31"],
              **{operator: ["2028-02-29"] for operator in OF_ORDER}}
OPERATORS = {"text": OF_TEXT, "integer": OF_NUMBER, "decimal": OF_NUMBER, "float": OF_NUMBER,
             "date": OF_DATE, "timestamp": OF_INSTANT,
             "boolean": {"is": [True], "is_not": [False]}}


def named(entry):
    """The name of the item `entry` in a definition."""
    return {"reference": entry["reference"]}


def metric(entry):
    """The item of a place that is the metric `entry`."""
    return {"metric": named(entry)}


def field(entry, level=None):
    """The item of a place that is the field `entry`, its dates at `level`."""
    return {"field": named(entry), **({"date_level": level} if level else {})}


def relative(entry, unit, count, include_current=True):
    """A range of dates on the field `entry`."""
    return {"field": named(entry),
            "relative": {"unit": unit, "count": count, "include_current": include_current}}


def call(catalog, session, panels, filters=(), view=None, asks=None):
    """The call that asks for the values of `panels`, each its type and its data, or for `asks`."""
    ids = [f"p{position}" for position in range(len(panels))]
    placements = [{"panel": panel, "column": 1, "columns": 24, "row": row, "rows": 1}
                  for row, panel in enumerate(ids[:60], start=1)]
    return {
        "catalog": catalog,
        "session": session,
        "definition": {
            "contract": "ceyx.dashboard", "contract_version": "1.0.0", "id": "d1", "name": "D",
            "language": "en", "design_defaults": 1, "structure": [{"tab": "t1"}],
            "tabs": [{"id": "t1", "name": "T", "placements": placements}],
            "panels": [{"contract": "ceyx.panel", "contract_version": "1.0.0", "id": panel,
                        "type": kind, "data": data}
                       for panel, (kind, data) in zip(ids, panels)],
            **({"filters": list(filters)} if filters else {}),
        },
        "view": {"contract": "ceyx.view_state", "contract_version": "1.0.0", "form": "complete",
                 "dashboard": "d1", "made_on": IDENTITY, **({"filters": view} if view else {})},
        "request": {
            "contract": "ceyx.panel_request", "contract_version": "1.0.0", "open": "o1",
            "dashboard": "d1", "version": IDENTITY, "view": {"stored": "s1"},
            "screen": "computer",
            "asks": asks or [{"ask": panel, "part": "values", "panel": panel, "sequence": 0}
                             for panel in ids],
        },
    }


def in_calls(catalog, session, panels):
    """`panels` in calls of at most 60, the most a tab has."""
    return [call(catalog, session, panels[start:start + 60])
            for start in range(0, len(panels), 60)]


# A metric made from one of another period needs its dates in the query (Menura CTX-3.1), as that one
# does, and its kind in the catalog is only `derived`.
MADE_FROM_ANOTHER_PERIOD = ("SALES_CHANGE_ON_YEAR",)


class Parts:
    """The fields and the metrics of a catalog that can be asked together."""

    def __init__(self, catalog):
        self.fields = [entry for dataset in catalog["datasets"] for entry in dataset["fields"]]
        self.context = [entry for entry in catalog["metrics"] if entry["kind"] == "context"]
        self.metrics = [entry for entry in catalog["metrics"] if entry["kind"] != "context"
                        and entry["reference"] not in MADE_FROM_ANOTHER_PERIOD]
        self.dates = [entry for entry in self.fields if entry["is_time"]]

    def fields_of(self, entry, kinds=("text",)):
        """The fields of `kinds` that the metric `entry` can be asked by."""
        return [other for other in self.fields if other["type"]["kind"] in kinds
                and other["reference"].split(".")[0] in entry["reachable_datasets"]]

    def dates_of(self, entry):
        """The fields of dates that the metric `entry` can be asked by."""
        return [date for date in self.fields_of(entry, ("date", "timestamp")) if date["is_time"]]


def cards(parts):
    """The cards of every metric over every field of dates it reaches."""
    panels = []
    for entry in parts.metrics:
        others = [other for other in parts.metrics if set(entry["reachable_datasets"])
                  <= set(other["reachable_datasets"])]
        texts = parts.fields_of(entry)
        for date in parts.dates_of(entry):
            comparisons = [{"id": "c1", "kind": "previous_period"},
                           {"id": "c2", "kind": "same_period_last_year"},
                           {"id": "c3", "kind": "target", "metric": named(others[-1])}]
            places = {"value": [metric(entry)], "trend_by": [field(date, "week")],
                      "secondary": [metric(other) for other in others[:3]],
                      "ranking_by": [field(texts[0])]}
            data = {"places": places, "comparisons": comparisons,
                    "date_range": relative(date, "month", 1)}
            panels.append(("kpi", data))
            repeated = {**places, "repeat_by": [field(texts[-1])]}
            panels.append(("kpi", {**data, "places": repeated}))
    for entry in parts.context:
        # The author picks a metric of the field of dates of the range; the catalog does not say which
        # one it is of. In these models the ones of an instant end so.
        kind = "timestamp" if entry["reference"].endswith("_AT") else "date"
        date = next(date for date in parts.dates_of(entry) if date["type"]["kind"] == kind)
        context = {"id": "c1", "kind": "previous_period", "context_metric": named(entry)}
        panels.append(("kpi", {"places": {"value": [metric(parts.metrics[0])]},
                               "comparisons": [context],
                               "date_range": relative(date, "month", 1)}))
    return panels


def charts(parts):
    """The charts and the tables of every metric, by dates at every level and by texts."""
    panels = []
    for entry in parts.metrics:
        texts = parts.fields_of(entry)
        by_text = {"value": [metric(entry)], "by": [field(texts[0])]}
        panels += [("bar", {"places": by_text, "parts_of_whole": True}),
                   ("pie", {"places": by_text}),
                   ("bar", {"places": {**by_text, "split_by": [field(texts[-1])]},
                            "reference_values": [
                                {"id": "r1", "metric": named(entry)},
                                {"id": "r2", "metric": named(entry), "per_category": True}]}),
                   ("table", {"places": {"columns": [field(other) for other in parts.fields_of(
                       entry, tuple(OPERATORS))], "values": [metric(entry)]},
                       "limit": {"count": 50, "by": {"place": "values"}}})]
        for date in parts.dates_of(entry):
            for level in LEVELS:
                places = {"value": [metric(entry)], "by": [field(date, level)],
                          "split_by": [field(texts[0])]}
                comparisons = [{"id": "c1", "kind": "same_period_last_year"}]
                panels.append(("line", {"places": places, "comparisons": comparisons,
                                        "date_range": relative(date, "year", 2, False)}))
    return panels


def filtered(parts, more=None):
    """A card for each field and each operator of its kind, or with the values `more` of texts."""
    panels = []
    for entry in parts.fields:
        with_metric = next(found for found in parts.metrics if entry["reference"].split(".")[0]
                           in found["reachable_datasets"])
        kind = entry["type"]["kind"]
        operators = {**OPERATORS[kind], "is_empty": [], "is_not_empty": []}
        asked = [(operator, values) for operator, values in operators.items()]
        if more is not None:
            asked = [(operator, [value]) for value in more for operator in
                     ("is", "contains", "starts_with", "ends_with")] if kind == "text" else []
        panels += [("kpi", {"places": {"value": [metric(with_metric)]},
                            "filters": [{"field": named(entry), "operator": operator,
                                         "values": values}]})
                   for operator, values in asked]
    return panels


def lists(catalog, session, parts, cascade):
    """The lists of the filters on every field, with a search and the other filters; `cascade` is the
    field of a filter and that of its parent, whose dataset the first one reaches."""
    entries = parts.fields[:50]
    filters = [{"id": f"f{position}", "fields": [named(entry)], "control": "list",
                "scope": {"level": "dashboard"}} for position, entry in enumerate(entries)]
    texts = [position for position, entry in enumerate(entries)
             if entry["type"]["kind"] == "text"]
    positions = {entry["reference"]: position for position, entry in enumerate(entries)}
    if cascade:
        child, parent = (positions[reference] for reference in cascade)
        filters[child]["parent"] = f"f{parent}"
    view = {f"f{position}": {"form": "values", "values": ["O'Brien", "x"]} for position in texts}
    asks = [{"ask": f"a{position}", "part": "members", "filter": f"f{position}", "sequence": 0,
             "params": {"with_data": True, **({"search": "50%_'"} if position in texts else {})}}
            for position in range(len(entries))]
    return call(catalog, session, [], filters, view, asks)
