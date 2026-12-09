# 7. Glossary

## Purpose
The fixed meaning of the terms of this specification. A term is always written the same way; a
synonym is a defect of the specification.

## Terms of Ceyx
| Term | Meaning | Stated in |
|---|---|---|
| **Activity log** | The chained record of who did what and when in Ceyx: publications, permissions, public links, sign-in, exports, imports, what a program did. It holds no business data | ROL-7; CON-15 |
| **Administrator** | The Ceyx role that organizes folders and permissions, creates public links and reassigns personal folders. It grants no data | 2.2 |
| **Author** | The Ceyx role that creates and edits dashboards, on a computer | 2.2 |
| **Base map** | The map resource drawn under a map: one PMTiles file served by Ceyx | 4.1 |
| **Breakdown** | To split a chart by another field while exploring | SC-5 |
| **Calculated in Ceyx** | One of the four values Ceyx may compute from values it shows with their receipt: difference, percentage difference, percentage of one over another, rank | PRI-2 |
| **Chart** | A panel that draws data: one type of the chart catalog | 14 |
| **Chart catalog** | The closed list of chart types Ceyx offers | 4.1 |
| **Check** | Reading a draft or a version against the rules of form, catalog, quality, accessibility and speed; it answers a check report (`ceyx.check_report`) | CON-6 |
| **Choice** | A control the author gives the reader to change a metric, a field, a date level or a panel type without editing | EDT-12 |
| **Cross-filter** | What a selection does to the other panels, in one of three modes: filter, highlight or compare | 10.9 |
| **Dashboard** | A named set of panels, filters and tabs, stored as a dashboard definition | 1 |
| **Dashboard definition** | The document that describes a dashboard: structure, layout, panels, the catalog items they use, filters, texts (`ceyx.dashboard`). It holds no data | CON-2 |
| **Dashboard file** | A dashboard definition exported as a file, to import it in another installation | 4.1; 6.4 |
| **Dashboard receipt** | One signed document with the receipts of every chart of a dashboard (the session summary of Accipiter) | SC-6 |
| **"Data as of"** | The moment of the data a dashboard shows, always visible in its header | SC-2 |
| **Dependent filter** | A filter whose list of values is narrowed by another filter | SC-3 |
| **Detail tab** | A tab kept out of the navigation, reached only by a drill or a link from a panel | NAV-3 |
| **Draft** | The version of a dashboard an author is editing, seen by nobody else | 2.5 |
| **Drill** | To go from a value to the level below it: in place, beside, or to a detail tab or another dashboard | TBL-9; TBL-10 |
| **Edit** | A list of edit operations applied to a draft, all or none (`ceyx.edit`) | CON-5 |
| **Edit conflict** | Two authors saving the same dashboard; the second receives a notice | 2.5 |
| **Entry** | What the library knows of one item (a dashboard, a pattern, a library panel, a personal view): where it is, its state, its versions (`ceyx.entry`) | CON-16 |
| **Explore** | To change a chart temporarily (table view, date level, breakdown, drill, sort, chart type) without changing the dashboard | SC-5 |
| **Export** | To download the result of a chart or table as CSV, Excel or Parquet, with its receipt | SC-9 |
| **Filter** | A condition that narrows what the charts of a dashboard show | SC-3 |
| **Filter scope** | What a filter reaches: the whole dashboard, a tab group, a tab or one panel, with the panels the author adds or takes out | DSH-2 |
| **Folder** | A container of dashboards and subfolders, on which permissions are granted to groups | 2.3 |
| **Group** | A group of people of the identity provider, declared in the Ceyx configuration. The groups of tabs of a dashboard are always written "tab group" | ROL-1 |
| **Home** | The first screen after sign-in: favorites, recent, folders and search | SC-1 |
| **Host** | Ceyx as the owner of the frame, sign-in, navigation, search and theme of the platform | 11.7 |
| **Installation** | One running Ceyx with its storage, working with exactly one Accipiter | 6.4 |
| **Intent** | The short form of a panel: only what is asked; Ceyx completes it (`ceyx.intent`) | CON-4 |
| **Library panel** | A panel saved in a folder, with its own versions, that dashboards use linked or as a copy | EDT-6 |
| **Map resource** | A file a map needs that is not business data: a base map or region boundaries | 4.1 |
| **Module** | Another product of the platform (Mergus first) whose pieces Ceyx hosts | 11.7 |
| **Navigation layout** | One of the four ways to show a dashboard's structure: tabs on top, side bar, pages, one long page | NAV-3 |
| **New data notice** | The notice "New data available", shown when there is a newer publication than the one the dashboard uses | SC-4 |
| **Panel** | One element placed on a dashboard: a chart, a KPI card, a table or pivot table, a map, a text, an image, a button, a filter control or a container. Stored as `ceyx.panel` | 10.2; CON-3 |
| **Past data** | A dashboard opened over an earlier publication ("See as of <date>"), marked visibly | SC-4 |
| **Pattern** | A dashboard definition with empty places, used as a starting point | EDT-3 |
| **Permission level** | View, Edit or Manage, granted to a group on a folder | 2.3 |
| **Person** | A human who signs in to Ceyx. Never called "user" in this specification | 2.1 |
| **Personal folder** | The private folder of each author | 2.3 |
| **Personal view** | A saved set of filter values of one person over a dashboard | 2.2 |
| **Piece** | A screen, a side panel or a set of commands another module contributes to the frame, mounted isolated | CON-21 |
| **Presentation** | A dashboard shown without the application frame, one tab at a time, moved by the person | NAV-2 |
| **Program** | Software that acts for a signed-in person through the program door, with that person's token. An assistant is a program | SGN-8 |
| **Program door** | The HTTP interface for programs: the same contracts, roles and limits as the browser; it never publishes, shares or creates links | 8.5; SGN-8 |
| **Public identity** | The machine identity with which Ceyx queries Accipiter for public visitors. It is not a person | 2.6 |
| **Public link** | An address that shows a pinned published version of a dashboard to anyone, without an account, with optional expiry and password | 2.6 |
| **Public visitor** | Someone who opens a public link | SC-11 |
| **Published version** | A version of a dashboard that readers see; every one stays in the history | 2.5 |
| **Reader** | The Ceyx role that views, filters, explores and exports | 2.2 |
| **Region boundaries** | The map resource with the shapes of regions, matched to the values of a field | 4.1 |
| **Role** | Reader, Author or Administrator: what a person may do in Ceyx, given by their groups | 2.1 |
| **Screen mode** | A presentation for a wall screen: it advances and updates by itself when there is new data | SC-4; NAV-3 |
| **Selection** | Marks or cells a person chose on a panel; it cross-filters the other panels | 10.9 |
| **Stale data** | Data older than the target Mergus declared for it; marked in the dashboard header | SC-2 |
| **Starter pack** | An optional file published with each release: a world base map and country and region boundaries | 16 |
| **Storage** | Where Ceyx keeps everything of STO-2: S3-compatible object storage or a local folder | 6.2; 13 |
| **Tab** | One page of a dashboard | SC-7 |
| **Tab group** | A named node of a dashboard's structure that holds tabs or other tab groups; at most three levels | NAV-3 |
| **Trash bin** | Where deleted dashboards and folders wait 30 days before they are removed | 2.5 |
| **View state** | What a reader has set on a dashboard: tab, filters, choices, selections, drill. Held by the address and by a personal view (`ceyx.view_state`) | CON-8 |

## Terms of Accipiter, as Ceyx uses them
They keep the meaning of the Accipiter glossary.

| Term | In Ceyx |
|---|---|
| **Access token** | The credential Ceyx presents to Accipiter for a person or for the public identity |
| **Catalog** | What a person may ask: datasets, fields and metrics; the only source of the editor and of exploration |
| **Metric**, **field**, **dataset** | Elements of the catalog, defined in Menura |
| **Publication** | One data publication of Mergus; a dashboard uses one at a time |
| **Receipt** | The signed proof that comes with every result; shown per panel |
| **Session** | What pins model, publication, "today" and time zone; one per open dashboard |

## Words not used
| Not used | Use |
|---|---|
| Report, workbook, board | Dashboard |
| Widget, tile, visual | Panel; chart when it draws data |
| Page (of a dashboard) | Tab |
| User | Person, public visitor |
| Workspace, project, space | Folder |
| Snapshot (of a dashboard) | Published version |
