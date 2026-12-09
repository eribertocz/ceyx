# 7. Glossary

## Purpose
The fixed meaning of the terms of this specification. A term is always written the same way; a
synonym is a defect of the specification.

## Terms of Ceyx
| Term | Meaning | Stated in |
|---|---|---|
| **Accipiter** | The service of the platform that answers every question about data, with a receipt; Ceyx names it, never "the query service" | 6 |
| **Activity log** | The chained record of who did what and when in Ceyx: publications, permissions, public links, sign-in, exports, imports, what a program did. It holds no business data | ROL-7; CON-15 |
| **Administrator** | The Ceyx role that organizes folders and permissions, creates public links and reassigns personal folders. It grants no data | 2.2 |
| **Author** | The Ceyx role that creates and edits dashboards, on a computer | 2.2 |
| **Author's named view** | A view state the author names inside a dashboard, offered to every reader and applied by a button | NAV-11 |
| **Base map** | The map resource drawn under a map: one PMTiles file served by Ceyx | 4.1 |
| **Breakdown** | To split a chart by another field while exploring | SC-5 |
| **Calculated in Ceyx** | One of the four values Ceyx may compute from values it shows with their receipt: difference, percentage difference, percentage of one over another, rank | PRI-2 |
| **Chart** | A panel that draws data: one type of the chart catalog | 14 |
| **Chart catalog** | The closed list of chart types Ceyx offers | 4.1 |
| **Chip** | The small label that shows one filter, selection or drill level in force, with a way to remove it | DSH-4 |
| **Check** | Reading a draft or a version against the rules of form, catalog, quality, accessibility and speed; it answers a check report (`ceyx.check_report`) | CON-6 |
| **Choice** | A control the author gives the reader to change a metric, a field, a date level or a panel type without editing | EDT-12 |
| **Cross-filter** | What a selection does to the other panels, in one of three modes: filter, highlight or compare | 10.9 |
| **Dashboard** | A named set of panels, filters and tabs, stored as a dashboard definition | 1 |
| **Dashboard definition** | The document that describes a dashboard: structure, layout, panels, the catalog items they use, filters, texts (`ceyx.dashboard`). It holds no data | CON-2 |
| **Dashboard file** | A dashboard definition exported as a file, to import it in another installation | 4.1; 6.4 |
| **Dashboard receipt** | One file with Accipiter's signed summary of each session the person used on a dashboard and the receipts Ceyx still holds of what was shown | RCT-4.4 |
| **"Data as of"** | The moment of the data a dashboard shows (the oldest `data_as_of` of its results on screen), always visible in its header. Not the same as "today" of the session | DSH-7 |
| **Delivery** | The step that removes from any document derived from a definition every reference a person's catalog does not have, before it reaches that person | ROL-4.1; 8.5 |
| **Dependent filter** | A filter whose list of values is narrowed by another filter | SC-3 |
| **Detail window** | The window that opens on a mark, with its values and actions | VIS-8 |
| **Detail tab** | A tab kept out of the navigation, reached only by a drill or a link from a panel | NAV-3 |
| **Door** | The only place in Ceyx's code that may use a given library or protocol (9.2) | 8.5; 9.2 |
| **Draft** | The version of a dashboard an author is editing, seen by nobody else | 2.5 |
| **Drill** | To go from a value to the level below it: in place, beside, or to a detail tab or another dashboard | TBL-9; TBL-10 |
| **Edit** | A list of edit operations applied to a draft, all or none (`ceyx.edit`) | CON-5 |
| **Edit conflict** | Two authors saving the same draft; the second is told what the other changed and chooses (ROL-5.3) | ROL-5.3; CON-5.6 |
| **Entry** | What the library knows of one item (a dashboard, a pattern, a library panel, a personal view): where it is, its state, its versions (`ceyx.entry`) | CON-16 |
| **Explore** | To change a chart temporarily (date level, breakdown, chart type) without changing the dashboard. Table view, sort, selection and drill on the author's path are interaction, open to everyone | DSH-10 |
| **Export** | To download the result of a chart or table as CSV, Excel or Parquet, with its receipt. Downloading a dashboard definition is "Download definition", never "export" | SC-9; EXP |
| **Filter** | A condition that narrows what the charts of a dashboard show | SC-3 |
| **Filter scope** | What a filter reaches: the whole dashboard, a tab group, a tab or one panel, with the panels the author adds or takes out | DSH-2 |
| **Grant** | A permission level given to a group on a folder | ROL-3 |
| **Folder** | A container of dashboards and subfolders, on which permissions are granted to groups | 2.3 |
| **Group** | A group of people of the identity provider, declared in the Ceyx configuration. The groups of tabs of a dashboard are always written "tab group" | ROL-1 |
| **Home** | The first screen after sign-in: favorites, recent, shared with me and search | NAV-12 |
| **High contrast** | The third theme, with stronger contrast than light and dark, in a light and a dark form | DSG-1.5 |
| **Host** | Ceyx as the owner of the frame, sign-in, navigation, search and theme of the platform | 11.7 |
| **Installation** | One running Ceyx with its storage, working with exactly one Accipiter | 6.4 |
| **Intent** | The short form of a panel: only what is asked; Ceyx completes it (`ceyx.intent`) | CON-4 |
| **KPI card** | A panel that shows one figure, with optional comparisons, target, trend and status | 10.3 |
| **Library** | Everything Ceyx keeps about dashboards, folders and their entries; also the Administration area of that name | CON-16; ADM-3 |
| **Library panel** | A panel saved in a folder, with its own versions, that dashboards use linked or as a copy | EDT-6 |
| **Map resource** | A file a map needs that is not business data: a base map or region boundaries | 4.1 |
| **Module** | Another product of the platform (Mergus first) whose pieces Ceyx hosts. A part of Ceyx's own code is a "code module" (8.5, 8.6) | 11.7 |
| **Mark** | One drawn element of a chart that stands for one value: a bar, a point, a slice, a region | 10.6 |
| **Member** | One value of a field (one country, one month) | 10.9 |
| **Model** | The semantic model of Menura that defines datasets, fields and metrics; Ceyx only reads it | 6 |
| **Navigation layout** | One of the four ways to show a dashboard's structure: tabs on top, side bar, pages, one long page | NAV-3 |
| **Note** | A short text an author attaches to a date, a range or a point of a chart | VIS-7.7; EDT-19.4 |
| **New data notice** | The notice "New data available", shown when there is a newer publication than the one the dashboard uses | SC-4 |
| **Panel** | One element placed on a dashboard: a chart, a KPI card, a table or pivot table, a map, a text, an image, a button, a filter control or a container. Stored as `ceyx.panel` | 10.2; CON-3 |
| **Past data** | A dashboard opened over an earlier publication ("See as of <date>"), marked visibly | SC-4 |
| **Parts of a whole** | The author's or the catalog's statement that a metric adds up over a field, which allows stacked and part-of-whole charts | CHT-1.4 |
| **Pattern** | A dashboard definition with empty places, used as a starting point | EDT-3 |
| **Permission level** | View, Edit or Manage, granted to a group on a folder | 2.3 |
| **Person** | A human who signs in to Ceyx. Never called "user" in this specification | 2.1 |
| **Place** | A slot of a chart type that accepts catalog items (value, by, split by…) | CHT-3 |
| **Personal folder** | The private folder of each author | 2.3 |
| **Personal view** | A saved view state of one person over a dashboard: tab, filters, choices, selections, drill. One may be the person's "my start" | NAV-11; CON-8 |
| **Piece** | A screen, a side panel or a set of commands another module contributes to the frame, mounted isolated | CON-21 |
| **Presentation** | A dashboard shown without the application frame, one tab at a time, moved by the person | NAV-2.4 |
| **Program** | Software that acts for a signed-in person through the program door, with that person's token. An assistant is a program | SGN-8 |
| **Program door** | The HTTP interface for programs: the same contracts, roles and limits as the browser; it never publishes, shares or creates links | 8.5; SGN-8 |
| **Public identity** | The machine identity with which Ceyx queries Accipiter for public visitors. It is not a person | 2.6 |
| **Public link** | An address that shows a pinned published version of a dashboard to anyone, without an account, with optional expiry and password | 2.6 |
| **Public visitor** | Someone who opens a public link. For Accipiter all public visitors are one identity | SC-11; CON-18 |
| **Published version** | A version of a dashboard that readers see; every one stays in the history | 2.5 |
| **Reader** | The Ceyx role that views, filters, explores and exports | 2.2 |
| **Region boundaries** | The map resource with the shapes of regions, matched to the values of a field | 4.1 |
| **Role** | Reader, Author or Administrator: what a person may do in Ceyx, given by their groups | 2.1 |
| **Screen mode** | A dashboard shown alone on a wall screen: it advances and updates by itself, with no one at it. Not a presentation | SC-4; NAV-2.4; NAV-3.21 |
| **Selection** | Marks or cells a person chose on a panel; it cross-filters the other panels | 10.9 |
| **Stale data** | Data older than the target Mergus declared for it; marked in the dashboard header | SC-2 |
| **Starter pack** | An optional file published with each release: a world base map, country boundaries and first-level region boundaries | MAP-8 |
| **Storage** | Where Ceyx keeps everything of STO-2: S3-compatible object storage or a local folder | 6.2; 13 |
| **Tab** | One screen of a dashboard's content, reached from its navigation | SC-7; NAV-3 |
| **Tab group** | A named node of a dashboard's structure that holds tabs or other tab groups; at most three levels | NAV-3 |
| **Trash bin** | Where deleted dashboards and folders wait before they are removed: 30 days [Default] | ROL-5.4 |
| **Visit** | One opening of a dashboard by a person; the moments of the last two are kept for "What changed" | CHG-1.2; CON-19 |
| **View state** | What a reader has set on a dashboard: tab, filters, choices, selections, drill. Held by the address and by a personal view (`ceyx.view_state`) | CON-8 |

## Terms of Accipiter, as Ceyx uses them
They keep the meaning of the Accipiter glossary.

| Term | In Ceyx |
|---|---|
| **Access token** | The credential Ceyx presents to Accipiter for a person or for the public identity |
| **Catalog** | What a person may ask: datasets, fields and metrics; the only source of the editor and of exploration |
| **Metric**, **field**, **dataset** | Elements of the catalog, defined in Menura |
| **Publication** | One data publication of Mergus; a dashboard uses one at a time. Making a dashboard version visible to readers is "publishing a version", never "a publication" |
| **Receipt** | The signed proof that comes with every result; shown per panel |
| **Session** | Accipiter's session: what pins model, publication, "today" and time zone; one per open dashboard. A person's time signed in to Ceyx is the "Ceyx session" |

## Words not used
| Not used | Use |
|---|---|
| Report, workbook, board | Dashboard |
| Widget, tile, visual | Panel; chart when it draws data |
| Page (of a dashboard), except in the name of the navigation layout "Pages" | Tab |
| User | Person, public visitor |
| Workspace, project, space | Folder |
| Snapshot (of a dashboard) | Published version |
| The query service | Accipiter |
| Group (of tabs) | Tab group |
| Trash | Trash bin |
| Small panels | Small multiples |
| Agent (acting for a person) | Program |
