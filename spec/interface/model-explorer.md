# 10.10 Model explorer

A read-only screen where a signed-in person sees what they may ask: the datasets, fields and
metrics of their catalog. Creating and changing the model is not part of 1.0 (4.2, RDM-6).

## MDL-1 Rules

- **MDL-1.1.** It shows only the person's own catalog, as Accipiter gives it for their identity
  (`accipiter.catalog`). What the person may not ask does not appear, with no count and no
  trace (PRI-8). The public never has it; it needs `model_explorer` (ROL-2.5).
- **MDL-1.2.** Read-only. Nothing in it changes the model, a dashboard or data.
- **MDL-1.3.** Three lists: metrics, fields and datasets. Search by name, description and
  synonym, with the same rules and order as the editor's catalog (EDT-4.1; matching by CNV-4),
  since both use one component.
- **MDL-1.4.** An item shows only what the catalog carries, and each value only when it is
  present:

| Item | Shown | From `accipiter.catalog` |
|---|---|---|
| Dataset | Name, description, its fields | `label`, `description`, `fields` |
| Field | Name, description, type, whether it is a date and its levels, the datasets it belongs to | `label`, `description`, `type`, `is_time`, `grains` |
| Metric | Name, description, type, the datasets it reaches | `reference` (a metric has no `label` today), `description`, `type`, `reachable_datasets` |
| Any of the three, when the model declares it (Menura 1.4.0, RDM-5.2) | Unit, synonyms, owner, certification mark and its date | `business`: `unit`, `synonyms`, `owner`, `certification` |

  The catalog carries no format and no number of decimals: the explorer shows none. It does
  not show or use the metric's `class` (RDM-5). A value the catalog does not give is absent,
  never invented (PRI-5).
- **MDL-1.5.** "Can be combined with": for a metric, the datasets it reaches and their visible
  fields, as Accipiter answers (Accipiter DIS-3.2), in the item's own page.
- **MDL-1.6.** "Sample of values": for a field, the values Accipiter gives for the person's
  permissions (Accipiter DIS-5), asked only when the person opens that part: at most 1 000, the
  default of Accipiter DIS-5.3, in the order Accipiter gives them, with "there are
  more" when Accipiter says so. Typing narrows the list by a text the value must contain, asked
  to Accipiter 250 ms after the last key; Ceyx never pages it and never counts it. Each ask is
  a query with a receipt that counts in the person's limits (CON-9.3). The part is absent when
  the person's capabilities lack the function (Accipiter DIS-5.2). Values stay in the memory of
  the browser tab (PRI-14).
- **MDL-1.7.** "Where it is used": the dashboards and library panels the person may see that use
  the item (CON-16.5), each a link. An author also gets "create a dashboard from this metric"
  (EDT-3.3).
- **MDL-1.8.** Freshness: for a dataset, as Accipiter states it for the publication in force
  (Accipiter DIS-6.1): its `data_as_of`, whether it meets its target, and its health (`healthy`,
  `stale`, `degraded`). The explorer shows no figure of the business.
- **MDL-1.9.** Every item has its own address, by the model's stable identifier when it has one
  (CON-3.2), else by its reference, and is a `ceyx.reference` of kind `metric`, `field` or
  `dataset` (CON-25). An address whose item is not in the person's catalog opens the notice
  screen of NAV-1.3 (`CYX_MDL_ITEM_NOT_FOUND`).
- **MDL-1.10.** When the model changes, the explorer shows the current catalog. "What is new" is
  only Accipiter's news of the model (Accipiter DIS-8.2): the items added, removed and changed
  since the previous active model, for this person's catalog; never between two versions the
  person picks. A renamed item is shown as renamed only when the model gives it a stable
  identifier; otherwise as one removed and one added (Accipiter DIS-2.7). A removed item gets
  no reason: gone and no longer allowed look the same (Accipiter DIS-8.4, PRI-8).
- **MDL-1.11.** The states of DSG-6.3 apply: loading, empty search ("No item matches", with
  "clear the search"), error. It is fully usable by keyboard and by a screen reader, as three
  lists and a detail: each list a `listbox` reached by one tab stop, the detail a `region` named
  after the item (NAV-6.6).
- **MDL-1.12.** The explorer reads the catalog, "can be combined with", the sample of values,
  freshness and news through the same routes of the web door and the program door (CON-26),
  under the person's token; it calls nothing else. The catalog is the one kept for Delivery
  (PRF-3.7): opening the explorer makes at most one catalog request, and none when it is held.
- **MDL-1.13.** Names and descriptions are shown as the catalog gives them, asked in the
  interface language (DSG-9.4); they carry the `lang` of NAV-6.5 and are never executed or
  read as markup (PRI-16).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_MDL_ITEM_NOT_FOUND` | The address names an item that is not in the person's catalog: it does not exist or the person may not ask it | `not_found` | Not found. | MDL-1.9 |

Errors of Accipiter pass as ERR-3 says.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Two people with different permissions open the explorer | Each sees only their catalog; no count of the rest | MDL-1.1 |
| 2 | A public visitor opens the address of the explorer | The notice screen; no catalog request | MDL-1.1 |
| 3 | A metric in a model without `business` | Reference as name, description, type, datasets; no unit, no owner, no format, no empty labels | MDL-1.4 |
| 4 | A field with `is_time` and `grains` day, month, year | Shown as a date with those three levels | MDL-1.4 |
| 5 | "Can be combined with" for a metric | The datasets and fields of Accipiter's answer, nothing added | MDL-1.5 |
| 6 | Sample of a field with 5 000 values | 1 000 values and "there are more"; one query, with its receipt, only after the part is opened | MDL-1.6 |
| 7 | Typing "nor" in that sample | One ask, 250 ms after the last key; values that contain "nor" | MDL-1.6 |
| 8 | A person whose capabilities lack values | The part "Sample of values" is absent | MDL-1.6 |
| 9 | "Where it is used" for a metric used by a dashboard the person may not see | That dashboard is not listed | MDL-1.7 |
| 10 | A dataset whose health is `stale` | Its `data_as_of` and "stale"; no business figure | MDL-1.8 |
| 11 | The address of a metric the person may not ask; of one that does not exist | `CYX_MDL_ITEM_NOT_FOUND` and the same screen in both | MDL-1.9 |
| 12 | A metric renamed in a model without stable identifiers | "What is new": one removed, one added | MDL-1.10 |
| 13 | A person who lost access to a metric | It appears as removed, with no reason | MDL-1.10 |
| 14 | Search with no match | "No item matches" and "clear the search"; not drawn as an error | MDL-1.11 |
| 15 | The explorer opened right after a dashboard | No new catalog request | MDL-1.12 |

## To verify

- The name shown for a metric: `accipiter.catalog` has no `label` for metrics although Menura's
  description has one (need in RDM-5). Until Accipiter delivers it, the name is the reference.
