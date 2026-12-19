# 4. Scope of 1.0

## 4.1 What 1.0 delivers
| Area | Content | Source |
|---|---|---|
| Access | Sign-in with the identity provider; roles from groups; deny by default | 2.1 |
| Finding | Home with favorites, recent, shared with me and a dashboard search; folders; a read-only explorer of the model the person may ask (10.10) | SC-1 |
| Model editor | The screens that write the OSSIE model of the platform: the gold tables Mergus delivers, relations and metrics, with a view of the YAML; drafts, history and versions as for dashboards; every draft validated by Menura, through Accipiter; a published version registered in Accipiter and offered as a file for the project Mergus reads (6.9) | 6.9 |
| Host of the platform | Ceyx mounts the pieces of other modules (Mergus first) inside its frame, isolated, with common navigation, search, theme and sign-in; in 0.16.0 | 11.7 |
| Organization | Folders and subfolders, personal folder, group permissions View/Edit/Manage, trash bin | 2.3, 2.5 |
| Viewing | Dashboards with tabs, shown in a navigation layout chosen among four (tabs on top, a side bar, pages one at a time, one long page with a section per tab: 10.4), set by the author and changeable by each reader for themself; one Accipiter session per dashboard, "Data as of", stale data notice, empty result distinct from error | SC-2 |
| Filters | Dates (relative and fixed), lists with search, ranges, dependent filters, cross-filter, per-chart filter scope, filters kept in the address | SC-3 |
| Coherence | "New data available", renewal without surprises, screen mode, "See as of <date>", "past data" and "stale data" marks | SC-4, DSH-7 |
| What changed | On request, Ceyx marks the numbers that changed since the person's last visit and shows each difference: it opens an Accipiter session at the time of that visit, asks for the same values and compares them (PRI-2: both values with their receipt). For KPI cards, tables, pivot tables and the table view of any chart. If Accipiter no longer keeps data that far back, Ceyx says so. Ceyx keeps only the moments of each person's visits to their recent dashboards | 25 (CHG) |
| Exploration | Table view, date level, breakdown, drill, sort, change chart type, save as chart (authors) | SC-5, DSH-10 |
| Charts | Fixed catalog, defined in its own chapter | 14 |
| Maps | Regions colored by value; points and bubbles (latitude and longitude fields); density; flows between places. Self-hosted base map (one PMTiles file served by Ceyx, drawn with MapLibre GL JS): no third-party service, no data leaving. Region boundaries installed by the administrator and matched to a field's values; an optional starter pack published with each release | 16 |
| Receipt | Per chart and per dashboard, verified before showing, downloadable | SC-6 |
| Editor | Catalog search, suggested chart, grid, tabs, text blocks without HTML, typefaces for dashboard content from a set, plus a company typeface installed by the administrator, autosave, undo, check before saving, draft and publish, history and restore, edit conflict notice; library of panels (linked or copied), choices for the reader (metric, field, date level, type), show or hide by condition, button panels, detail window made by the author, "see the states", measured speed per panel, add by typing (catalog names matched by fixed rules, no assistant) | SC-7, 2.5, 10.8 |
| Notes on charts | The author marks a date, a range or a point of a chart and writes a short note; every reader sees a discreet mark and reads the note on it. Notes are part of the dashboard definition: history, export and import | VIS-7.7, EDT-19.4 |
| Ready for an assistant and for programs | Parity: everything the editor does is expressible in the public, versioned dashboard definition, and a CI test rejects an editor function the definition cannot express. A machine-readable list of capabilities per version. Two levels of detail: a program may give only the intent of a chart and Ceyx completes it with its design defaults, the same intent always giving the same result. The editor's edit operations, applied all or none. A check in stages (form, catalog, quality rules of good design, accessibility, speed), each finding with a code, its place and a suggested fix, plus the number of queries and their estimated cost. Professional dashboard patterns. A program door with the person's identity and permissions; what a program builds enters as a draft; publishing, sharing and public links need the person. A number written as plain text by a program is flagged: numbers in texts are live values with their receipt | Decision D-9 |
| Dashboard as a file | Export and import of a dashboard definition | Vision 7 |
| Personal views | A saved state of a dashboard (tab, filters, choices, selections, drill), one of them "my start", shareable among those who can already see the dashboard; and views named by the author inside the dashboard | 2.2, NAV-11 |
| Export | CSV, Excel and Parquet, each with its receipt; never truncated | SC-9 |
| Printing | The browser's own print (and its "Save as PDF") gives a layout made for paper: no chart cut between pages, no menus or buttons, always a light background, a header with the title, the active filters and "Data as of", the receipt reference at the foot of each panel and a closing list of receipts; one tab or all | LAY-2 |
| Alerts and subscriptions | Alerts on a KPI value and scheduled subscriptions to a dashboard or a view, by email through the company's mail service; every figure with its verified receipt; only to the person whose permissions ran it | RDM-2 (0.17.0) |
| Public | Public links with optional expiry, password and export; preview as public; list of links; "Public" mark. All public visitors are one identity for Accipiter, in its `external` lane, whose limits bound every link | 2.6, SC-11, CON-18 |
| Phone | Readers and public on a phone, stacked layout, touch | SC-10 |
| Administration | Activity log, inactive personal folders, reassignment, Accipiter version check | 2.7, 2.8, SC-12 |
| Company brand | The administrator sets the logo, the main color and the company typeface; Ceyx derives the scale by a fixed method, checks contrast and color blindness and refuses a color that fails, saying why. The magnitude scale and state colors stay Ceyx's own. Chart palettes: Ceyx's predefined ones, chosen per dashboard, and one palette of the company, accepted only when it passes the same checks | DSG-2.5, DSG-3.10, DSG-3.11, ADM-2 |
| Languages | Interface in Spanish and English; numbers and dates in the format of the chosen language; the texts an author writes in a dashboard are in one language; names of metrics and fields as the Menura model gives them; separators and date order from the person's chosen format (a locale) | DSG-9, DSG-4.5, NAV-6.5 |
| Speed | Measured on a reference machine with reference dashboards, as PRF-1 defines each target: first opening under 1.5 s on a computer and under 3 s on a phone over 4G; the Ceyx server adds under 50 ms per query of up to 500 rows (95th percentile); the screen answers a filter or a selection in under 100 ms and each chart appears as soon as its result arrives; 60 frames per second scrolling tables, pivot tables and maps; points on a map up to the limit of MAP-6 (250 000 on a computer by default, 1 000 000 at most). A tab holds up to 60 panels; the check warns over 25 panels or 50 queries in its default view | PRF-1, RDM-3 |
| Accessibility | WCAG 2.2 level AA, reflow at 400 % included; every chart readable as a table; keyboard use of every function; light, dark and high contrast; colors that work for color blindness | 9.5, 10 |
| Backup and upgrade | `ceyx backup` writes one consistent archive of everything Ceyx stores, without secrets; every content object is named by its checksum, verified at every read and by a periodic full check, damage reported to the administrator; `ceyx restore` checks an archive before applying it and refuses a damaged one or one from a newer version; backup and restore tested in CI. Upgrades never stop the service: a new version reads the old and the new format but writes the old one until every server runs it, then records a restore point and starts writing the new format; any Ceyx 1.x reads every earlier 1.x format; import accepts dashboard files from the same or an earlier version | 13 (STO-11), 19 (ADM-4.4, ADM-7) |
| Installation | Web application; one server executable for Linux, macOS and Windows, and an official container image | 19 (ADM-8) |

## 4.2 Later (after 1.0)
| Function | Why not now |
|---|---|
| Full themes: a theme per dashboard beyond light and dark | Risk to legibility and accessibility; the brand and the chart palettes cover 1.0 |
| Dashboard texts in several languages (the author adds translations; each reader sees their language, or the original when one is missing) | Most companies work in one language; adds work to the editor, tests and dashboard files |
| Comments between people on a dashboard or a chart (replies, mentions, resolved; each comment keeps the filters and the data time it was written on) | A whole function of its own (storage, permissions, notices, moderation); worth most together with email; author notes cover 1.0 |
| The assistant's panel: context of what is on screen, actions it may ask for, proposed changes accepted or rejected one by one, the assistant's part shown in the history | Waits for Nucifraga 1.0 |
| Embedding dashboards in other applications | A separate security design |
| Sharing with individual people; per-dashboard permissions | Decision 2.3: simplicity first |
| Export of a whole dashboard to PDF or image | Needs a server-side renderer |
| Several public identities | One is enough to start |
| Editing on a phone or tablet | Authors work on a computer |
| Custom chart types (plugins) | The fixed catalog comes first |
| Two authors editing the same draft at the same time | Cost; 1.0 shows who else has the draft open and compares versions on conflict |
| The optional MCP door | Programs use the program door in 1.0 |
| A diagram of where a number comes from | The receipt shows it as text in 1.0 |
| Narrative summaries of trends for screen readers | A sentence from a fixed template covers 1.0 (VIS-14.3) |
| Working without a connection | Figures must come from Accipiter with their receipt |

## 4.3 Never (by design)
| Function | Why |
|---|---|
| Metrics, calculated fields or joins defined in a dashboard | Every metric lives in the Menura model; otherwise the same question would give different numbers. Ceyx writes the model itself only through its model editor (6.9) |
| Free-form SQL | Ceyx does not expose it: every question is the Menura model's, through Accipiter |
| Uploading files (Excel, CSV) as data | Data enters only through Mergus |
| Writing data directly | Ceyx only reads. If the platform one day has a governed action service, Ceyx shows the proposal and hands the order to it; Ceyx itself never writes business data |
| Keeping copies of data (extracts) | The cache belongs to Accipiter |
| Seeing data with someone else's permissions, "view as" another person | Vision, promise 2 |
| Accounts or passwords of people | Vision; the identity provider does it |
| Showing a number without its valid receipt | Vision, promise 1 |

## 4.4 What each function needs from Accipiter
| Ceyx function | Accipiter function | From Accipiter |
|---|---|---|
| Sign-in; public identity | Identity; machine identities | 0.2.0 |
| A query with its receipt; CSV and Excel export within the limit of one answer | `/v1/query` with receipt | 0.3.0 |
| Coherent dashboard, renewal, "New data", "See as of <date>", "What changed" | Sessions, news, past sessions | 0.4.0 |
| Verify a receipt; receipt of the dashboard | Verify; session summary | 0.6.0 |
| Catalog, search, combinable fields, filter values, freshness, capabilities | Discover | 0.8.0 |
| Public traffic in its own lane | The `external` lane | 0.9.0 |
| Cost of a panel in the check; the queries of a dashboard as one batch; pivot tables by pages; long exports in the background | Check and estimate; batch; pages; background jobs | 0.11.0 |
| Folders, permissions, views, history, public links, maps | None: Ceyx's own | — |

- Every function above exists from Accipiter 0.11.0. Ceyx needs Accipiter 0.8.0 from its first
  version that shows data (RDM-4.4); what it does while Accipiter does not yet offer the calls of
  0.11.0 is RDM-4.3.

## 4.5 How Ceyx and Accipiter work together
- Ceyx is a consumer; Accipiter owns its contracts.
- Ceyx MAY ask for a need, described as a use case ("a reader must see X"), with the version of
  Ceyx that needs it and, as a suggestion only, a possible form.
- Ceyx MUST NOT ask Accipiter to break its principles: access without a token, cookies, partial or
  approximate results, results without a receipt, seeing data with someone else's permissions, or
  revealing what a person may not see. Those needs are solved in Ceyx or not at all.
- Accipiter decides: accepts (form and version), accepts with another form, or rejects with a
  reason. Ceyx adapts to its answer and never works around a rejection.
- Requests go through the maintainer to the Accipiter specification author, written in English.
- Ceyx builds and tests only against what Accipiter has published (specification, OpenAPI
  description, schemas and examples); it never writes examples of Accipiter's contracts itself.
- Ceyx 0.x follows Accipiter 0.x; Ceyx 1.0 is released only over Accipiter 1.0, whose contracts are
  frozen. Every Ceyx version declares the exact Accipiter versions it supports.
