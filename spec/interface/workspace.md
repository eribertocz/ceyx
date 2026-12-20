# 10.11 Workspace

The one screen where a project is written: its dashboards, its semantic model and, when Mergus
is mounted, its transformations. It applies PRI-25 and PRI-26 and section 6.9: every screen is
Ceyx's, and each part keeps one owner. Ceyx draws the workspace; Menura alone reads and checks
the model, reached through Accipiter (6.9); Mergus alone reads, checks and runs its
transformations, inside its own piece (11.7). The workspace enters in 0.19.0 (RDM-2), the
first version in which each kind it opens has its editor.

## WSP-1 Rules

- **WSP-1.1.** **One place to write.** The workspace has four areas, always in the same places:
  the explorer on the left, the editors in the center, the panel of problems and output at the
  bottom, and the status bar. Each area can be resized, collapsed and reached by the keyboard
  (DSG-5.9); the widths of the side areas are kept in the person's preferences (`editor`,
  CON-19.6). It is drawn
  with the design system (10.1) and follows the theme, the density and the reduced motion of
  the person.
- **WSP-1.2.** **The explorer.** A tree with three roots, in this order: Dashboards (the folders
  and entries of the library, CON-16, CON-17), Model (the files of the OSSIE model) and
  Transformations (the tree of Mergus's piece, present only when Mergus is mounted and the
  person holds the permission its manifest declares, CON-20.5). What the person may not see is
  absent, with no count and no trace (PRI-8). The tree has a filter by name (matching by
  CNV-4) and opens an item with Enter, a click or a tap.
- **WSP-1.3.** **Editors in tabs.** Opening an item opens its editor in a tab of the center
  area; the same item is never open twice. Tabs can be reordered, closed, kept open and split
  into two groups side by side. A tab shows the name of its item and its draft state
  ("Saved", "Saving", "Not saved: no connection", EDT-2.1). Closing the last tab of an unsaved
  draft never loses an edit: drafts are saved as STO-6 says.
- **WSP-1.4.** **Each kind has its editor.** A dashboard opens the editor of 10.8 from the version
  that brings it (0.10.0, RDM-2); before it, as a reader sees it. A file of the
  model opens the model editor (WSP-1.5, WSP-1.6). A transformation opens Mergus's piece in the
  tab, under the rules of hosting (CON-20 to CON-22): Ceyx never reads, checks or runs a
  transformation, and the piece draws only inside its tab.
- **WSP-1.5.** **The model as text.** A file of the model opens in a text editor with line
  numbers, colors by syntax, folding, find and replace, and completion of the names the model
  and the person's catalog hold. The diagnostics shown are Menura's, each at its place, with
  its code and message, after each saved edit; Ceyx computes no diagnostic of its own and has
  no parser of the language (PRI-26).
- **WSP-1.6.** **The model as a diagram.** The same file opens, at the person's choice, as a
  diagram of its datasets, fields, metrics and relationships. A change made in the diagram is
  written as a change of the text, and the two views always show the same draft. Every move in
  the diagram has a keyboard and a click alternative (DSG-5.9).
- **WSP-1.7.** **Problems.** The bottom panel lists the diagnostics of every open draft, by
  file and then by place, with their counts in the status bar. Choosing one opens its file at
  its place. A draft with an error of Menura cannot be published; a warning can, and is shown
  in the review (WSP-1.8).
- **WSP-1.8.** **Review before publishing.** Publishing a draft of the model first shows the
  difference with the published version as Menura gives it (its semantic diff): the list of
  what is added, changed and removed, and the two texts side by side. Publishing registers
  the version in Accipiter as section 6.9 says; it is an act of the activity log (CON-15).
- **WSP-1.9.** **Data only from what is published.** Values of data are shown only for the
  published model, through Accipiter, with the person's permissions (PRI-8, section 6.2). A
  draft of the model shows its diagnostics and its difference, never data.
- **WSP-1.10.** **Find anything.** "Go to file" opens any item of the explorer by its name, and
  the command palette (NAV-10) carries every command of the workspace. Search in files finds a
  text in the model and in the dashboards the person may see, and lists each place.
- **WSP-1.11.** **Parity.** Everything the workspace does on a dashboard or on the model is an
  act or an edit that a program can do through the program door (PRI-24); the workspace has no
  private function.
- **WSP-1.12.** **Open points.** Settled before 0.19.0, in the chapter of the model editor
  written before it starts (RDM-2.2): the action of ROL-2.5 that lets a person write the
  model; the form of a draft of the model in storage; the acts and the contracts of the
  editor; the answers of Accipiter to RDM-5.32.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The workspace at the computer, tablet and phone sizes; each area collapsed and resized by keyboard | Four areas in their places; the widths kept after signing in again | WSP-1.1 |
| 2 | A person without the permission of Mergus's piece | No Transformations root, no count | WSP-1.2 |
| 3 | The same dashboard opened from the explorer and from "Go to file" | One tab | WSP-1.3, WSP-1.10 |
| 4 | A tab of a draft closed while "Saving" | The edit is in the draft when it is opened again | WSP-1.3 |
| 5 | A model file with a reference to a missing field | Menura's diagnostic at its line, in the editor and in Problems; no diagnostic of Ceyx's own | WSP-1.5, WSP-1.7 |
| 6 | A metric renamed in the diagram | The text shows the new name; the two views show the same draft | WSP-1.6 |
| 7 | Publish a model draft with an error; with a warning | Refused; the review shows the warning and publishing goes on | WSP-1.7, WSP-1.8 |
| 8 | A draft of the model, asked for a sample of values | No data; the published model gives the sample | WSP-1.9 |
| 9 | A transformation opened | Mergus's piece in the tab; no request of Ceyx reads the file | WSP-1.4 |
| 10 | Each command of the workspace through the program door | The same result | WSP-1.11 |
