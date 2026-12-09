# 11.3 Edit operations, check report, change summary

## CON-5 `ceyx.edit`

- **CON-5.1.** An edit is the only way a draft changes. The editor, a program and an
  assistant send the same document; the editor has no other path (PRI-24).
- **CON-5.2.** Operations have meaning. An operation says what is done ("move this panel to
  that tab"), not which bytes change. The list is closed and is in `ceyx.capabilities`; an
  unknown operation is rejected.
- **CON-5.3.** All or none. The operations of one edit apply in order on the draft named by
  `base`; if one fails, nothing is saved and the error names the operation by its position
  and gives the reason.

| Field | Required | Detail |
|---|---|---|
| `contract`, `contract_version` | Yes | `ceyx.edit` |
| `dashboard` | Yes | The dashboard whose draft changes |
| `base` | Yes | Identity of the draft version the edit was made on (CON-1.5) |
| `operations` | Yes | At least one, at most 500 [Default] |
| `mode` | No | `apply` (default), `try` or `propose` (CON-5.9, CON-5.10) |
| `if_changed` | No | `fail` (default) or `apply_if_untouched` (CON-5.6) |
| `key` | No | Repeating the same edit with the same key gives the first answer and changes nothing again |
| `note` | No | A sentence for the history |
| `program` | No | The name the program gives itself, shown in the history. Who acts is always the signed-in person of the token, never a field of the document |

Operations, by family:

| Family | Operations |
|---|---|
| Dashboard | `set_dashboard` (name, description, look, navigation, screen mode), `set_default_view`, `use_design_defaults` |
| Structure | `add_tab`, `remove_tab`, `add_group`, `remove_group`, `rename`, `move_in_structure` |
| Panels | `add_panel` (a panel body, an intent or a library panel), `remove_panel`, `duplicate_panel`, `place_panel` (tab, position, size, height mode, lock), `set_panel_type`, `set_place`, `set_option`, `set_text`, `copy_look`, `link_library_panel`, `unlink_library_panel` |
| Data of many panels | `replace_item` (one metric or field by another in the whole dashboard) |
| Filters and choices | `add_filter`, `remove_filter`, `set_filter`, `set_scope`, `add_choice`, `remove_choice`, `set_choice` |
| Behavior | `set_cross_filter`, `set_drill`, `set_condition`, `set_detail_window`, `set_button` |
| Screens | `set_screen_order`, `hide_on_screen`, `return_to_automatic` |
| Notes | `add_note`, `set_note`, `remove_note` |

- **CON-5.4.** Places by themselves. `add_panel` and `duplicate_panel` without a position put
  the panel in the first free gap in reading order, at the suggested size of its type (10.2);
  the same draft and edit always give the same place. No operation can leave two panels
  overlapping.
- **CON-5.5.** The answer of an applied edit: the identity of the new draft version; the
  identifiers given to new items, in order; the **inverse edit**, which returns the draft to
  `base`; the findings of the check on what changed; and the words of each operation as data
  (operation, item names), from which the interface writes the list of steps (10.8).
- **CON-5.6.** Someone saved first. When `base` is no longer the last version: with `fail`
  the edit is refused with the identity of the last version and the `ceyx.change_summary`
  between the two; with `apply_if_untouched` it is applied on the last version only if none
  of the items it reads or changes was changed since `base`, and refused the same way
  otherwise. Nothing is ever merged by guessing.
- **CON-5.7.** Undo is an edit. The editor undoes by sending the inverse edit, so undo and
  redo follow every rule of this contract and stay in the history. An inverse is exact: the
  draft after it has the same identity as before the edit.
- **CON-5.8.** An edit may leave the draft unfinished (a panel that still lacks a metric):
  that is a finding, not an error. It is refused only when the result would not be a valid
  `ceyx.dashboard`.
- **CON-5.9.** `try` applies nothing: it answers what `apply` would answer, plus the
  `ceyx.change_summary`. A program uses it to check before acting.
- **CON-5.10.** `propose` saves the edit beside the draft, not in it. The person sees each
  operation on the canvas and accepts or rejects (10.8). An operation that needs another (it
  places a panel that another one adds) is accepted or rejected with it; the answer of
  `propose` says which go together. Accepted operations become a normal edit by that person,
  with the proposer named in the history. A proposal made on a `base` that has changed is
  shown as "out of date" and must be asked again.
- **CON-5.11.** There is no operation to publish, share, give permissions or create a public
  link: those are acts of a person in the interface (PRI-24), outside this contract.
- **CON-5.12.** Every applied edit is kept in the draft's history with the person, the door
  it came through, the declared program, the instant (clock port) and its note. The history
  of a draft is the list of its edits; replaying them from an empty dashboard gives the same
  draft, and a test proves it.

## CON-6 `ceyx.check_report`

- **CON-6.1.** The check reads a draft or a published version and answers a report. It runs
  no query on data: it reads the definition and the person's catalog, and asks Accipiter only
  "check and estimate" (Accipiter JOB-7).
- **CON-6.2.** Same input, same report: the same definition, catalog version and rules
  version give the same findings in the same order (tab, then panel in reading order, then
  code).

| Field | Detail |
|---|---|
| `dashboard`, `version` | What was checked (identity) |
| `catalog_version`, `rules_version` | Against which catalog and which set of rules |
| `publishable` | `false` when a finding blocks |
| `findings` | CON-6.3 |
| `queries` | Per tab and per panel: number of queries, cost class as Accipiter gives it (`light`, `medium`, `heavy`, `unknown`), and how many are already cached |
| `needs` | What the definition uses that this Ceyx or this catalog lacks, one by one (CON-2.9) |

- **CON-6.3.** A finding: `level` (`blocks`, `warning`, `advice`); `stage` (`form`, `catalog`,
  `quality`, `accessibility`, `speed`); `code` of the registry; `place` (tab, panel and the
  exact field as a JSON Pointer); `reason` as a code with its values, which the interface
  writes in the reader's language; `rule` (the rule of this specification it comes from); and
  `fixes`.
- **CON-6.4.** A fix is a `ceyx.edit`, applied like any other and undone the same way. Each
  says whether it is `safe` (the figures asked do not change) or a `choice` (they do, or there
  are several ways); a `choice` is never applied without the person choosing.
- **CON-6.5.** Levels are fixed by the rule, not by the author. A `warning` may be accepted by
  an author with a written reason; the acceptance is an edit (`set_option` on the item), is
  kept in the history and shows in the report as "accepted by" with the reason. A `blocks`
  finding cannot be accepted.
- **CON-6.6.** The check can be asked for the whole dashboard, one tab or one panel; the
  editor asks per panel while the author works (10.8).
- **CON-6.7.** Every quality rule has a stable code, the section it enforces (10.2 to 10.8)
  and a test case that triggers it and one that does not. A release that adds or changes a
  rule raises `rules_version`; a published dashboard is never unpublished by a new rule: the
  finding appears at the next edit.

## CON-7 `ceyx.change_summary`

- **CON-7.1.** The differences between two versions of a dashboard, as data. The interface
  writes the words; a program reads the same document.

| Field | Detail |
|---|---|
| `from`, `to` | The two versions (identities) |
| `changes` | Each: `kind` (`added`, `removed`, `changed`, `moved`, `renamed`), the item (its type, `id` and name), the fields that differ with the value before and after, and `effect` |
| `counts` | Number of changes per kind and per effect |
| `conflicts` | Only when comparing three versions (CON-7.4) |

- **CON-7.2.** Items are matched by their stable `id` (CON-1.6): a panel that moved and was
  renamed is one change of the same panel, never "one removed, one added".
- **CON-7.3.** `effect` says what the change touches: `figures` (the queries planned for the
  item differ, so the numbers a reader sees may change), `look`, `structure` or `behavior`.
  `figures` is decided by planning both versions and comparing the queries (8.3: planning is
  a pure function), not by guessing from the field name. The publish summary shows `figures`
  changes first.
- **CON-7.4.** Three versions. Given a common `base` and two versions made from it, the
  summary also lists `conflicts`: the items both changed, with both values. It is what the
  second author sees on an edit conflict (2.5, 10.8) and what CON-5.6 answers.
- **CON-7.5.** A summary holds definition content only: names, options, identifiers. It can
  hold no figure, because a definition holds none (CON-2.1).
- **CON-7.6.** Same pair of versions, same summary, same order (the order of the newer
  version, removed items last).

## Example (shortened)

```json
{
  "contract": "ceyx.edit",
  "contract_version": "1.0.0",
  "dashboard": "d_7k2m",
  "base": "sha256:9f2c…",
  "program": "assistant",
  "mode": "propose",
  "operations": [
    { "do": "add_panel", "tab": "t_summary",
      "intent": { "purpose": "trend", "metrics": [{ "reference": "SALES" }],
                  "by": [{ "reference": "CALENDAR.DATE", "date_level": "month" }] } },
    { "do": "set_scope", "filter": "f_region", "add": ["$1"] }
  ]
}
```

`$1` names the item the first operation creates, so that later operations of the same edit
can use it before it has an identifier.

## Verification

- Accipiter's "check and estimate" (JOB-7.5) counts toward requests per minute and consumes no
  daily quota. So the check asks it once per distinct query and keeps the answer for the visit
  while the query does not change.
