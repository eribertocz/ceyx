# 10.8 The dashboard editor (continued): buttons, look, draft, check and publishing

The second part of 10.8, split from `interface/editor.md` only for length (CNV-1). Its rules
build on the first part; the identifiers continue.

## EDT-14 Buttons

- **EDT-14.1.** A button panel does one thing, chosen from this closed list: go to a tab; apply a
  view of the dashboard (EDT-14.3); set or clear filters; open a detail tab; open the receipt;
  export; open an address.
- **EDT-14.2.** A button says what it does in its text; it never runs code (PRI-16). Its target is
  stored in the dashboard, not in the panel body (CON-3.5).
- **EDT-14.3.** Views of the dashboard. The author saves the state on screen under a name as a view
  of the dashboard (`views` of CON-2: named, complete view states). They are shown first in the
  views menu of every reader (NAV-11). A button never applies a personal view: those belong to one
  person (CON-2.9).
- **EDT-14.4.** An address is `https` and its host must be in the list of link hosts the
  administrator allows (ADM-2.2; given in capabilities, CON-12). The editor offers only those hosts;
  an address of another host is refused by the edit and by the check (CON-3.3). The same holds for
  links in a text.

## EDT-15 Detail window made by the author

- **EDT-15.1.** Besides the standard detail window (VIS-8), the author may put in it up to three
  more values and one small panel (for example the trend of the member under the pointer).
- **EDT-15.2.** The small panel is one query (CHT-4.7 row 9), asked only after the pointer or the
  focus rests on the mark for `delay.rest` (DSG-5.10), with the state "updating".
- **EDT-15.3.** On touch and keyboard it opens as the standard one does, and it follows DSG-6.1.
- **EDT-15.4.** **Which panels have it.** The author's detail window is offered for every chart
  drawn with marks (VIS-8.1), for the map, and for the table and the pivot table. A chart and a
  map already have the standard window, and the author's values and small panel are added to
  it. A row of a table has no standard window, because its cells already show the exact
  values: there the window exists only when the author made one, it holds the author's values
  and small panel for the member of that row ("the sales by month of this customer"), and it
  opens beside the row on a click or on Enter, with the row selected (SEL-1.2), never on
  pointer over. Escape or a click outside closes it and the focus returns to the row. A KPI
  card has none: its figure, its comparisons and its trend are the card itself (KPI-1.22), so
  the card "Detail window" of the workshop is absent for it (EDT-27.11) and `detail_window` is
  not among its options (CON-3.1).

## EDT-16 Look of the whole dashboard

- **EDT-16.1.** **Theme:** light, dark or the reader's; density (comfortable, compact); the palette
  among the design system's own. A theme changes tokens, never the rules of 10.6. The person's
  choices win as DSG-1.8 says: a dashboard never turns off high contrast, and its density is only a
  default.
- **EDT-16.2.** **Colors by member** are set once for the dashboard: the author assigns palette
  colors to members and every panel uses them. The assignment and its limit follow DSG-3.7.
- **EDT-16.3.** **Format by value** has one rule editor for every panel type (KPI card, table,
  pivot, chart marks): ranges on the value, on the percentage of a target or on the change, each
  with color, icon and text, never color alone.

## EDT-17 Speed, measured

- **EDT-17.1.** "Speed" shows, for each panel of the tab: the time Ceyx waited for Accipiter, the
  time in the Ceyx server and the time drawing in the browser; the number of queries and which ones
  came from Accipiter's cache (the `cache` field of each receipt). Accipiter gives no timing of its
  own to a person; none is shown.
- **EDT-17.2.** It shows the opening time of the tab against the budget of PRF-1, orders panels from
  slowest and says what would make each lighter. Figures are measured in the author's visit, with
  the author's permissions, and are marked as such.

## EDT-18 Screens

- **EDT-18.1.** The screen preview shows the tab at computer, tablet and phone widths, with data.
- **EDT-18.2.** On tablet and phone the author may change the order, hide a panel and return to
  automatic. The canvas says "arranged by hand" when it is.
- **EDT-18.3.** The preview is the reader's code, not an imitation.

## EDT-19 Texts, images and notes

- **EDT-19.1.** Text blocks: headings, bold, italic, lists, links; no HTML (PRI-16). The author may
  type Markdown marks in the editor; the editor turns them into the structured form of CON-3.3, the
  only form the server accepts. Headings start one level under the panel's (NAV-6.8).
- **EDT-19.2.** **Live values in text:** a number in a text is inserted from the catalog and is a
  live value with its receipt; a number typed by hand that looks like a figure is flagged by the
  check (PRI-2).
- **EDT-19.3.** Images from the dashboard's own files, with a required description for screen
  readers. Formats and limits are those of CON-3.3.
- **EDT-19.4.** Notes on charts (VIS-7.7): the author selects a date, a range or a point and writes.

## EDT-20 Draft, undo, conflict

- **EDT-20.1.** **Saving.** Changes are saved to the draft by themselves; the bar says the state.
  The editor sends at most one edit document per 500 ms, joining the operations made
  meanwhile: the edit is still all or none (CON-5.3) and each operation stays one step of undo.
  Typing in a text is one operation per pause of 1 s; a drag is one operation, sent on release.
  Without connection the editor keeps working, says "Not saved", holds the edits in the memory of
  the window and sends them when the connection or the session returns (SGN-4.7); closing the
  browser tab with unsaved changes warns.
- **EDT-20.2.** **Undo and redo** of every operation, with no limit within the visit; undo sends the
  inverse edit (CON-5.7). The list of steps shows each one in words ("Moved Sales by region") and
  returns to any of them. An operation on many panels is one step.
- **EDT-20.3.** **Restore points.** The draft keeps the restore points of CON-5.18, and the editor names one more (`restore_point`, CON-5.18) before each of:
  `replace_item`, `use_design_defaults` and accepting a proposal. The author returns to one or
  names one; returning is an edit that can be undone.
- **EDT-20.4.** **Two authors:** the editor shows who else has the draft open. Whoever saves second
  gets the notice of ROL-5.3 with the three-version summary of CON-7.4 and chooses: keep mine as a
  copy, take theirs, or apply mine where the other did not touch (CON-5.6). Nothing is overwritten
  silently and nothing is merged by guessing. Editing together at the same time is not part of 1.0.
- **EDT-20.5.** **Leaving** never loses work: the draft stays, marked "with unpublished changes".

## EDT-21 Check

- **EDT-21.1.** "Check" runs the check of CON-6 on the draft, with every stage of CON-6.3 and the
  quality rules of `contracts/check-rules.md`, and lists the findings. Each finding shows its level
  (`blocks`, `warning`, `advice`), the place, the reason in plain words and, when there is one, a
  fix applied with one click (undone like any step).
- **EDT-21.2.** Choosing a finding takes the author to the panel and selects it.
- **EDT-21.3.** Also shown: queries and cost class per tab and per panel (the author's, EDT-5.6;
  this part of the report may differ between two runs), panels over the budget of PRF-1, and
  accessibility findings (missing title or description, color as the only sign, text contrast in
  author's colors).
- **EDT-21.4.** The check also runs by itself, per panel (CON-6.6), after each save. A panel with
  findings carries, in its header and in the structure, the status icon of the highest level with
  the number of findings as text (DSG-2.3); never color alone. Only `blocks` stops publishing.
- **EDT-21.5.** The size of a tab. The check warns, and never blocks, when the default view of a tab
  plans more than 50 queries (`CYX_CHECK_TAB_QUERIES`) or holds more than 25 panels
  (`CYX_CHECK_TAB_PANELS`); the editor shows the counts and suggests another tab. A tab holds at
  most 60 panels (CON-2.24): the edit that adds the 61st is refused.
- **EDT-21.6.** A warning may be accepted with a written reason (CON-6.5); the editor shows it as
  "accepted", with the reason, and who accepted it comes from the history.

## EDT-22 View as reader, publish

- **EDT-22.1.** **View as reader** shows the draft without tools, with the author's own identity and
  permissions. The editor reminds the author that other people may see other data by their
  permissions (2.4). Ceyx does not show data "as another person": identity is never borrowed.
- **EDT-22.2.** **Publish** opens a summary: the changes since the published version in plain words
  (panels added, removed, changed; filters; structure; changes of `figures` first, CON-7.3), the
  result of the check, and an optional note for the history. Publishing needs the person (PRI-24).
- **EDT-22.3.** After publishing, readers with it open get the notice "new version" (NAV-5).
- **EDT-22.4.** **History:** every published version with who, when and the note; any two are
  compared with the same summary; an earlier one is restored as a new draft.

## EDT-23 The definition and the proposals of a program

- **EDT-23.1.** "View definition" shows the dashboard definition as text, read-only, to copy or
  download; "Import" creates a draft from a definition after the check (EXP-7).
- **EDT-23.2.** When a program proposes changes (CON-5.10), the editor shows them as a list of
  operations in plain words, each one previewed on the canvas and accepted or rejected one by one or
  all together; accepted changes are steps of undo and the history says who proposed them.

## EDT-24 Never in the editor

- **EDT-24.1.** Formulas typed by the author, free SQL, HTML or scripts (PRI-2, PRI-16).
- **EDT-24.2.** Sample or invented data.
- **EDT-24.3.** An option that exists only in the editor and not in the definition (PRI-24).
- **EDT-24.4.** Seeing data with another person's identity.

## EDT-25 The operation or act behind each feature

- **EDT-25.1.** Each feature of the editor is carried by the operations of CON-5 or the acts of
  CON-16.11 and CON-16.12 of this table, and by nothing else. A CI test walks the editor and fails
  on a change of the draft that is not one of them (EDT-24.3).

  | Feature | Rule | Operation of `ceyx.edit` or act on the entry |
  |---|---|---|
  | New empty dashboard; from a pattern; from a metric | EDT-3.1 to EDT-3.3 | Acts `empty`, `from_pattern`, `from_metric` (CON-16.11) |
  | Duplicate a dashboard; "keep mine as a copy" | EDT-3.4, EDT-20.4 | Acts `duplicate`, `copy_on_conflict` (CON-16.11) |
  | Add a panel (drag, Enter, type first, typing, paste, library) | EDT-4.5, EDT-5.1, EDT-7.5 | `add_panel` (a panel body, an intent or a library panel) |
  | Fill a place; change the type | EDT-5.2, EDT-5.4 | `set_place`; `set_panel_type` |
  | Calculations, comparisons, order, limit, reference values, panel filters, parts of a whole; short format | EDT-5.7 to EDT-5.11 | `set_data`; `set_place` |
  | Replace an item in the whole dashboard | EDT-5.10 | `replace_item` |
  | Save as library panel; delete it | EDT-6.1, EDT-6.5 | Acts `save_library_panel` (CON-16.11); `delete` (CON-16.12) |
  | Place linked or as a copy; unlink | EDT-6.2, EDT-6.3 | `link_library_panel`, `add_panel`; `unlink_library_panel` |
  | Titles, texts, axis names; text blocks | EDT-7.2, EDT-19.1 | `set_text` |
  | Move, resize, lock, full width, move to a tab, insert between | EDT-7.3 to EDT-7.9 | `place_panel` |
  | Duplicate; delete; copy look | EDT-7.4, EDT-7.5, EDT-7.8 | `duplicate_panel`; `remove_panel`; `copy_look` |
  | Options of Look; accept a warning | EDT-8, EDT-21.6 | `set_option`; `accept_finding`, `withdraw_acceptance` |
  | Format by value | EDT-16.3 | `set_format_rules` |
  | Take an existing panel; the same one in both; "Make them one" | EDT-28.4, EDT-28.5, EDT-28.9 | `add_panel` (a panel body); act `save_library_panel` (CON-16.11) and `link_library_panel` |
  | Take the change of the original; keep mine; forget the origin | EDT-28.7 | `set_panel`; `set_origin` (the addition `interface/editor-way.md` lists) |
  | Arrange | EDT-29 | `place_panel` |
  | Next question | EDT-30 | `add_panel` (an intent), `set_data` |
  | Tabs and tab groups: add, remove, rename, reorder | EDT-9.1 | `add_tab`, `remove_tab`, `add_tab_group`, `remove_tab_group`, `rename`, `move_in_structure` |
  | Properties of a tab; containers | EDT-9.5 | `set_tab`; `add_panel` with a container type, `set_option` |
  | Name, description, language, look, navigation, screen mode | EDT-9.2, EDT-16.1, EDT-16.2 | `set_dashboard`; `use_design_defaults` |
  | Filters: add, remove, set, scope, order in the bar | EDT-10 | `add_filter`, `remove_filter`, `set_filter`, `set_scope`, `move_filter` |
  | Default view; views of the dashboard | EDT-10.3, EDT-14.3 | `set_default_view`; `add_view`, `set_view`, `remove_view`, `move_view` |
  | Cross-filter, drill, starting mode, linked scales, "Apply" | EDT-11 | `set_cross_filter`, `set_drill`; `set_interactions` |
  | Choices | EDT-12 | `add_choice`, `remove_choice`, `set_choice`, `move_choice` |
  | Conditions; buttons; detail window | EDT-13, EDT-14, EDT-15 | `set_condition`; `set_button`; `set_detail_window` |
  | Tablet and phone arrangement | EDT-18.2 | `set_screen_order`, `hide_on_screen`, `return_to_automatic` |
  | Images; notes | EDT-19.3, EDT-19.4 | `add_image`, `remove_image`; `add_note`, `set_note`, `remove_note` |
  | Undo, redo, return to a step | EDT-20.2 | The inverse edit (CON-5.7) |
  | Restore points: name, return | EDT-20.3 | The field `restore_point` of an edit; `return_to_version` (CON-5.18) |
  | Apply a fix of the check; accept a proposal | EDT-21.1, EDT-23.2 | The `ceyx.edit` of the fix (CON-6.4); a normal edit by the person (CON-5.10) |
  | Publish; restore a version; import | EDT-22.2, EDT-22.4, EDT-23.1 | Acts `publish` (a person only), `restore` (CON-16.12); `import` (CON-16.11) |

- **EDT-25.2.** These change nothing in the draft and need no operation: selection, zoom, the workshop (EDT-27), the
  proposals of "Arrange" before one is accepted, widths of the side areas, "see the states", "Speed", screen preview, "View as reader", "View definition".

## Errors

The editor defines no error code. A refusal it shows is the answer of an edit (11.3), of an act on
an entry (11.6), of a contract limit (11.2, 11.10) or of the check, with their code (ERR-5).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A button "apply view", the list offered | Views of the dashboard only; no personal view | EDT-14.3 |
| 2 | A button to a host outside the allowed list | Not offered; refused by the edit and the check | EDT-14.4 |
| 3 | Twenty arrow presses in 2 s; 200 characters typed without a pause of 1 s | At most 5 edit documents and twenty undo steps; one `set_text` operation | EDT-20.1 |
| 4 | Connection lost, three changes, connection back | "Not saved", then all three saved in order | EDT-20.1 |
| 5 | `replace_item` applied | A restore point exists from before it | EDT-20.3 |
| 6 | A second author saves on a changed base | Three-version summary; three choices; nothing overwritten | EDT-20.4 |
| 7 | A tab planning 51 queries; one with 26 panels; a 61st panel | A warning with the counts, publishing allowed; the 61st refused | EDT-21.5 |
| 8 | Check run twice while the cache changes | Same findings; only the cost part may differ | EDT-21.3 |
| 9 | A typed "1 250 000" in a text block | Flagged by the check | EDT-19.2 |
| 10 | Markdown typed in a text block | Stored as the structured form; no Markdown text reaches the server | EDT-19.1 |
| 11 | "Speed" opened | Ceyx's waiting time for Accipiter, cache hits from receipts; marked as the author's | EDT-17.1 |
| 12 | The workshop of a bar, a map, a table and a KPI card; `set_detail_window` on the KPI card | The card "Detail window" in the first three only; the edit is refused (`CYX_CON_PLACE_UNKNOWN`) | EDT-15.4 |
| 13 | A table of customers with a small panel of sales by month; pointer over a row; a click on it; Escape. The same table without a detail window, a click | Nothing; the row selected and the window beside it, with one query for that customer and its receipt; closed, focus on the row. Only the selection | EDT-15.4, EDT-15.2 |
