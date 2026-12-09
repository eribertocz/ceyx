# 11.2 Dashboard, panel, intent

These three contracts are the heart of parity (PRI-24): the editor, a program and an assistant
all write them, and nothing an author can do lives outside them.

## CON-2 `ceyx.dashboard`

- **CON-2.1.** One document holds the whole dashboard. It names catalog items; it never holds
  a query, a result or a number that is data.
- **CON-2.2.** Normal form. Before storing, the server removes every field that equals its
  default and orders nothing by itself (lists keep the author's order). Two dashboards that
  look and behave the same have the same bytes and the same identity (CON-1.5).
- **CON-2.3.** Defaults belong to a numbered set, `design_defaults`, named in the document. A
  release that changes a default adds a new set; a stored dashboard keeps looking as it did
  until an author moves it to the new set, as one undoable step.

| Field | Required | Type | Detail |
|---|---|---|---|
| `contract`, `contract_version` | Yes | string | `ceyx.dashboard` |
| `id` | Yes | string | Stable identifier of the dashboard |
| `kind` | No | string | `dashboard` (default) or `pattern` (panels may have empty places, each with a hint of what fits) |
| `name`, `description` | Yes, No | string | Shown in lists and search |
| `language` | Yes | string | Language of the author's texts |
| `design_defaults` | Yes | integer | CON-2.3 |
| `look` | No | object | Theme (`light`, `dark`, `reader`), density, palette, typeface, width (`full`, or `centered` with a maximum), colors by member |
| `navigation` | No | object | Layout (`tabs`, `side_bar`, `pages`, `long_page`) and whether the reader may change it (10.4) |
| `structure` | Yes | array | The tree: tab groups (`id`, `name`, optional icon, optional own tab, children) and references to tabs; at most three levels (NAV-3) |
| `tabs` | Yes | array | Each tab: `id`, `name`, `description`, placements, containers, `fit_to_screen`, `detail` (a detail tab, outside the navigation, with the fields it receives), `visible_when`, `screens` |
| `panels` | Yes | array | Each one a `ceyx.panel` body, or a link to a library panel: entry, version and `linked` |
| `filters` | No | array | CON-2.6 |
| `choices` | No | array | Choices for the reader (10.8): kind (`metric`, `field`, `date_level`, `panel_type`), options, default, the panels they act on, where the control sits |
| `interactions` | No | object | Cross-filter relations that differ from the default (10.9), the cross-filter mode readers start in, and the sets of panels that drill together (10.7) |
| `default_view` | No | object | A `ceyx.view_state`: what the reader finds on opening and what "Reset" returns to |
| `screen_mode` | No | object | Seconds per tab and the tabs it shows (10.4) |

- **CON-2.4.** Placement. A panel's place in a tab is `column`, `row`, `columns`, `rows` on
  the 24-column grid (10.2), its height mode (`fixed`, `automatic` with a maximum, `fill`) and
  `locked`. Two placements of one tab never overlap; a document that overlaps is rejected. A
  container is a panel with its own inner grid and placements.
- **CON-2.5.** Screens. `screens` holds, for `tablet` and `phone`, only what the author
  changed: the order and the hidden panels. Absent means automatic (10.2).
- **CON-2.6.** A filter: `id`; the field (CON-3.2), or one equivalent field per dataset when
  the same filter must reach panels of datasets that share no path (the author states the
  equivalence; the values offered come from the first); the control (`list`, `dates`, `range`,
  `yes_no`, or a model parameter); `scope` (`dashboard`, a tab group, a tab or a panel) with the
  panels added to it or taken out; `required`; `locked`; one value or several, and whether "all
  except" is offered; the parent in a cascade; its label (DSH-2). Its default value lives in
  `default_view`, not in the filter.
- **CON-2.7.** A condition (`visible_when`) is a list of tests joined by "and", each chosen
  from: a filter has a value, has none, has exactly one; a choice has a given option; the
  screen is `computer`, `tablet` or `phone`. No other test exists.
- **CON-2.8.** Every identifier a dashboard uses must resolve inside it (CON-1.14): a
  placement to a panel, a scope to a tab, a choice to its panels. A panel placed in no tab is
  a finding of the check, not an error.
- **CON-2.9.** Portable. A dashboard holds nothing of one installation or of one person: no
  folder, owner, permission, name or e-mail of anyone (those live in `ceyx.entry` and in the
  history). A dashboard exported from one Ceyx imports into another unchanged; what the other
  lacks (a panel type, a palette, a catalog item) is named one by one in the check, never
  dropped in silence.
- **CON-2.10.** One schema per panel type. The schema of `panels` is a choice by `type`, so
  an error names the exact option of the exact type, and a program can read from the schema
  alone what each type accepts.

## CON-3 `ceyx.panel`

- **CON-3.1.** A panel has four parts: what it is (`type`, titles), `data`, `look`,
  `behavior`. The types, the places each type has and the options each accepts are listed in
  `ceyx.capabilities`; a place or option the type does not have is rejected.
- **CON-3.2.** A catalog item is named by `reference` (the model's name, as Menura's query
  takes it) and, when the model declares it, `id`. Ceyx resolves by `id` first, so a renamed
  item keeps working; without `id`, a rename is a broken reference (10.8).

| Part | Field | Detail |
|---|---|---|
| Identity | `id`, `type`, `title`, `subtitle`, `description` | `description` is what a screen reader says; the check asks for it |
| Data | `places` | For each place of the type, its items in order. An item is a metric or a field, with optional date level, label, short format (`thousands`, `millions`, decimals shown) |
| Data | `calculations` | Only the four of PRI-2: `difference`, `percent_difference`, `percent_of`, `rank`, each naming the items it uses. No formula field exists |
| Data | `comparison` | `previous_period`, `same_period_last_year` or `target`; a target is a metric, or a constant marked "author's reference" |
| Data | `filters`, `date_range` | The panel's own filters (CON-3.6). Relative dates as unit, count and "include current" |
| Data | `order`, `limit` | Order by any item; top N with or without "Other" (10.7) |
| Data | `reference_values` | A metric, or a typed constant with its label (10.6) |
| Data | `paths` | The author's answer when the model offers more than one path between datasets |
| Look | options of the type | Legend, axes, labels, size mode, what hides first when small; only what differs from the default (CON-2.2) |
| Look | `empty_text` | The author's sentence for "no results" (10.5), instead of the standard one |
| Look | `format_rules` | Ranges on the value, on the percentage of the target or on the change; each with a status, a color of the palette, an icon and a text |
| Behavior | `cross_filter` | Whether it sends and whether it receives (10.9) |
| Behavior | `drill` | The path of fields, the way it opens (`in_place`, `beside`, `detail_tab`, `dashboard`), the detail tab or the other dashboard, whether one click drills, whether the drill filters the whole dashboard (TBL-9, TBL-10) |
| Behavior | `detail_window` | Up to three more values and one small panel (10.8) |
| Behavior | `visible_when` | CON-2.7 |
| Notes | `notes` | Each: `id`, the anchor (a date, a range, a point) and its text |

- **CON-3.3.** Panels without data use the same contract: `text` (blocks of heading,
  paragraph and list; runs of text with bold, italic and link; and live values, each a metric
  with its filters, never a typed figure), `image` (a file of the dashboard and a required
  description), `button` (one action from the list of 10.8 and its target). A link in a text or
  a button holds only an `https` address or a `ceyx.reference` (CON-25); it opens in a new
  browser tab and tells the other site nothing about where it came from. An image is PNG, JPEG
  or WebP, checked by its content when it is stored and served with that fixed type; a format
  that can carry scripts (SVG) is refused.
- **CON-3.4.** A color is always a slot of the palette or a status, never a free color code,
  so that themes, contrast and color-blind safety hold for every dashboard.
- **CON-3.5.** A panel never refers to a place on the screen or to another dashboard, so the
  same panel body can be a library panel.
- **CON-3.6.** A filter is structure, never text: a field, one operator of a closed list and
  typed values. Operators: `is`, `is_not`, `one_of`, `none_of`, `between`, `greater_than`,
  `at_least`, `less_than`, `at_most`, `contains`, `starts_with`, `ends_with`, `is_empty`,
  `is_not_empty`; each is offered only for the field types it fits. Filters of a panel are
  joined by "and". Values are typed by the catalog: text, number (decimal string), date,
  instant, boolean.
- **CON-3.7.** One writer. Menura's query takes its filter as text in its expression
  language. Only the planner writes that text, from the structure of CON-3.6, quoting every
  name and every value by Menura's rules. No value an author, a reader or a program gives is
  ever joined to that text by any other code. A test suite of hostile values (quotes,
  comment marks, control characters, very long text) proves that each one arrives as the same
  value and changes nothing else in the query.
- **CON-3.8.** A linked library panel is used as it is: the dashboard may change only its
  title and its place. Any other change is made in the library panel, or after unlinking.

## CON-4 `ceyx.intent`

- **CON-4.1.** An intent says only what is asked: `purpose` (one of `figure`, `trend`,
  `comparison`, `breakdown`, `share`, `ranking`, `relationship`, `table`, `map`), `metrics`,
  `by`, `split_by`, and optionally `date_range`, `comparison`, `top` and `title`.
- **CON-4.2.** Ceyx completes it into a full `ceyx.panel` by the suggestion rules of 10.8.
  The rules carry a version, listed in capabilities: the same intent, rules version and
  catalog always give the same panel, byte for byte.
- **CON-4.3.** The answer is the completed panel and the list of what Ceyx decided, each with
  its reason, so that a program can explain or change it. An intent is never stored: what is
  stored is the panel.
- **CON-4.4.** An intent that cannot be satisfied (items that cannot be combined, a purpose
  the items do not fit) is an error that says which part and what would fit; Ceyx never
  swaps an item for another.
- **CON-4.5.** An intent is accepted wherever a panel body is: in the edit operation that
  adds a panel, and in the empty places of a pattern. A program can so build a whole dashboard
  from a pattern and a list of intents, and Ceyx lays it out.

## Limits [Default]

| What | Limit |
|---|---|
| Size of a dashboard document | 2 MB |
| Tabs per dashboard; panels per tab | 100; 60 |
| Filters; choices per dashboard | 50; 20 |
| Items per place; notes per panel | 20; 50 |
| Length of a name; of a text block | 200; 10 000 characters |
| Images per dashboard; size of one image | 50; 2 MB |

## Example (shortened)

```json
{
  "contract": "ceyx.dashboard",
  "contract_version": "1.0.0",
  "id": "d_7k2m",
  "name": "Sales 2026",
  "language": "es",
  "design_defaults": 1,
  "structure": [{ "tab": "t_summary" }],
  "tabs": [{
    "id": "t_summary",
    "name": "Summary",
    "placements": [{ "panel": "p_region", "column": 1, "row": 1, "columns": 12, "rows": 20 }]
  }],
  "panels": [{
    "id": "p_region",
    "type": "bar",
    "title": "Sales by region",
    "data": {
      "places": {
        "value": [{ "metric": { "reference": "SALES" } }],
        "by": [{ "field": { "reference": "STORE.REGION" } }]
      },
      "order": [{ "by": "value", "direction": "descending" }]
    }
  }],
  "filters": [{
    "id": "f_region",
    "field": { "reference": "STORE.REGION" },
    "control": "list",
    "scope": { "level": "dashboard" }
  }]
}
```

## Verification

Menura's specification, read 2026-12-09:

- The wide-table `filter` is a text in Menura's expression language (closed subset of Apache
  Ossie's). It accepts comparison, `IN`, `BETWEEN`, `LIKE`, `ILIKE`, `IS NULL`, `AND`, `OR`,
  `NOT`; text literals escape `'` as `''`. Every operator of CON-3.6 maps to it.
- A filter may not span datasets (`E_CROSS_DATASET_FILTER`): the reason for the equivalent
  fields of CON-2.6.
- Out of Menura's version 1: filters on the value of a metric. So "only regions with sales
  over X" waits for the model; the check says so.
- Stable `id` of model items comes with Menura 1.4.0; until then a rename breaks references
  and the editor offers the replacement by search (10.8).

## To verify

- Whether `LIKE` in Menura accepts an escape character, needed by `contains` when the value
  itself holds `%` or `_`.
- A structured form of filter in the query, with values apart from the text (RDM-5.8).
