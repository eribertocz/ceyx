# 10.10 Model explorer

A read-only screen where a signed-in person sees what they may ask: the datasets, fields and
metrics of their catalog. Creating and changing the model is not part of 1.0 (4.2).

## MDL-1 Rules

- **MDL-1.1.** It shows only the person's own catalog, as Accipiter gives it for their identity
  (`accipiter.catalog`). What the person may not ask does not appear, with no count and no
  trace (PRI-8). The public never has it.
- **MDL-1.2.** Read-only. Nothing in it changes the model, a dashboard or data.
- **MDL-1.3.** Three lists: metrics, fields and datasets. Search by name, description and synonym, with
  the same rules and order as the editor's catalog (EDT-4.1), since both use one component.
- **MDL-1.4.** An item shows what the catalog carries: name, kind, description, unit and format, synonyms,
  owner, certification mark, the datasets it belongs to and, for a date, its levels. A value
  the catalog does not give is absent, never invented.
- **MDL-1.5.** "Can be combined with": for a metric, the fields that fit it, as Accipiter answers
  (DIS-3.2), in the item's own page.
- **MDL-1.6.** "Sample of values": for a field, the first members Accipiter gives for the person's
  permissions (DIS-5), asked only when the person opens that part.
- **MDL-1.7.** "Where it is used": the dashboards and library panels the person may see that use the item
  (CON-16.5), each a link. An author also gets "create a dashboard from this metric" (EDT-3.3).
- **MDL-1.8.** Freshness: for a dataset, the moment of its data and whether it is stale, as Accipiter
  states it. The explorer shows no figure of the business.
- **MDL-1.9.** Every item has its own address, by the model's stable identifier when it has one
  (CON-3.2), and is a `ceyx.reference` of kind `metric`, `field` or `dataset` (CON-25).
- **MDL-1.10.** When the model changes, the explorer shows the current catalog. What changed between two
  versions of the model is said only as Accipiter says it (its news of the model).
- **MDL-1.11.** The states of DSG-6 apply: loading, empty search, error; and it is fully usable by
  keyboard and by a screen reader, as a list with a detail.
