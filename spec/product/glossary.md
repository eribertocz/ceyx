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
| **Block** | The rows and columns of a pivot table brought by one ask | PVT-2.7 |
| **Boundary set** | A file of region shapes, uploaded as a map resource, that a region layer matches its members to | MAP-4.1 |
| **Breakdown** | To split a chart by another field while exploring | SC-5 |
| **Calculated in Ceyx** | One of the four values Ceyx may compute from values it shows with their receipt: difference, percentage difference, percentage of one over another, rank | PRI-2 |
| **Chart** | A panel that draws data: one type of the chart catalog | 14 |
| **Chart catalog** | The closed list of chart types Ceyx offers | 4.1 |
| **Check** | Reading a draft or a version against the rules of form, catalog, quality, accessibility and speed; it answers a check report (`ceyx.check_report`) | CON-6 |
| **Chip** | The small label that shows one filter, selection or drill level in force, with a way to remove it | DSH-4 |
| **Choice** | A control the author gives the reader to change a metric, a field, a date level or a panel type without editing | EDT-12 |
| **Container** | A panel that holds other panels on its own inner grid: plain, section, tabs or accordion. A container never holds a container | LAY-1.6; CON-3 |
| **Cross-filter** | What a selection does to the other panels, in one of three modes: filter, highlight or compare | 10.9 |
| **Dashboard** | A named set of panels, filters and tabs, stored as a dashboard definition | 1 |
| **Dashboard definition** | The document that describes a dashboard: structure, layout, panels, the catalog items they use, filters, texts (`ceyx.dashboard`). It holds no data | CON-2 |
| **Dashboard file** | A dashboard definition exported as a file, to import it in another installation | 4.1; 6.4 |
| **Dashboard receipt** | One file with Accipiter's signed summary of each session the person used on a dashboard and the receipts Ceyx still holds of what was shown | RCT-4.4 |
| **"Data as of"** | The moment of the data a dashboard shows (the oldest `data_as_of` of its results on screen), always visible in its header. Not the same as "today" of the session | DSH-7 |
| **Delivery** | The step that removes from any document derived from a definition every reference a person's catalog does not have, before it reaches that person | ROL-4.1; 8.5 |
| **Dependent filter** | A filter whose list of values is narrowed by another filter | SC-3 |
| **Detail tab** | A tab kept out of the navigation, reached only by a drill or a link from a panel | NAV-3 |
| **Detail window** | The window that opens on a mark, with its values and actions | VIS-8 |
| **Display cap** | How many members a chart shows at most, a limit of the drawing; unlike the author's limit, it never changes the query | CHT-4.2 |
| **Door** | The only place in Ceyx's code that may use a given library or protocol (9.2) | 8.5; 9.2 |
| **Draft** | The version of a dashboard an author is editing, seen by nobody else | 2.5 |
| **Drill** | To go from a value to the level below it: in place, beside, or to a detail tab or another dashboard | TBL-9; TBL-10 |
| **Edit** | A list of edit operations applied to a draft, all or none (`ceyx.edit`) | CON-5 |
| **Edit conflict** | Two authors saving the same draft; the second is told what the other changed and chooses (ROL-5.3) | ROL-5.3; CON-5.6 |
| **Entry** | What the library knows of one item (a dashboard, a pattern, a library panel, a personal view): where it is, its state, its versions (`ceyx.entry`) | CON-16 |
| **Explore** | To change a chart temporarily (date level, breakdown, chart type) without changing the dashboard. Table view, sort, selection and drill on the author's path are interaction, open to everyone | DSH-10 |
| **Export** | To download the result of a chart or table as CSV, Excel or Parquet, with its receipt. Downloading a dashboard definition is "Download definition", never "export" | SC-9; EXP |
| **Feed** | The sequence in storage where one server writes its records, notices and signs of life, in order | STO-5.1 |
| **Filter** | A condition that narrows what the charts of a dashboard show | SC-3 |
| **Filter scope** | What a filter reaches: the whole dashboard, a tab group, a tab or one panel, with the panels the author adds or takes out | DSH-2 |
| **Finding** | One result of the check: a code of CON-36, its stage and its level (`blocks`, `warning`, `advice`) | CON-6.3; CON-36 |
| **Folder** | A container of dashboards and subfolders, on which permissions are granted to groups | 2.3 |
| **Forced colors** | The operating system's own colors imposed on the page; Ceyx keeps every meaning without its own colors | DSG-1.7 |
| **Grant** | A permission level given to a group on a folder | ROL-3 |
| **Group** | A group of people of the identity provider, declared in the Ceyx configuration. The groups of tabs of a dashboard are always written "tab group" | ROL-1 |
| **High contrast** | The third theme, with stronger contrast than light and dark, in a light and a dark form | DSG-1.5 |
| **Home** | The first screen after sign-in: favorites, recent, shared with me and search | NAV-12 |
| **Honest form** | A chart form that cannot mislead for its data: no part-of-whole form without parts of a whole, a zero line where length is read | CHT-1.9 |
| **Host** | Ceyx as the owner of the frame, sign-in, navigation, search and theme of the platform | 11.7 |
| **Host statement** | The signed statement Ceyx sends with each request it relays to a module, naming the person or program and its permissions | CON-22.3 |
| **In progress** | A period that ends after the `data_as_of` of its result; it is marked, and no difference or percentage is shown for it | CHT-4.4; KPI-1.2 |
| **Installation** | One running Ceyx with its storage, working with exactly one Accipiter | 6.4 |
| **Intent** | The short form of a panel: only what is asked; Ceyx completes it (`ceyx.intent`) | CON-4 |
| **KPI card** | A panel that shows one figure, with optional comparisons, target, trend and status | 10.3 |
| **Layer** | One drawing of a map: points, density, regions or flows | MAP-2.3 |
| **Library** | Everything Ceyx keeps about dashboards, folders and their entries; also the Administration area of that name | CON-16; ADM-3 |
| **Library panel** | A panel saved in a folder, with its own versions, that dashboards use linked or as a copy | EDT-6 |
| **Long export** | An export that runs as a background job of Accipiter; the person is told when it is ready | EXP-6.3 |
| **Map resource** | A file a map needs that is not business data: a base map or region boundaries | 4.1 |
| **Mark** | One drawn element of a chart that stands for one value: a bar, a point, a slice, a region | 10.6 |
| **Member** | One value of a field (one country, one month) | 10.9 |
| **Model** | The semantic model of Menura that defines datasets, fields and metrics; Ceyx only reads it | 6 |
| **Module** | Another product of the platform (Mergus first) whose pieces Ceyx hosts. A part of Ceyx's own code is a "code module" (8.5, 8.6) | 11.7 |
| **Mount address** | The unguessable address, valid 60 seconds, under which the files of one piece are served to one session | CON-20.11 |
| **Name claim** | The step in storage that reserves a name in a folder before an item takes it, so two items never share it | STO-3.12 |
| **Navigation layout** | One of the four ways to show a dashboard's structure: tabs on top, side bar, pages, one long page | NAV-3 |
| **New data notice** | The notice "New data available", shown when there is a newer publication than the one the dashboard uses | SC-4 |
| **Not current** | The state of a panel whose figures belong to a moment that can no longer be answered; the person reloads | DSH-6.11 |
| **Note** | A short text an author attaches to a date, a range or a point of a chart | VIS-7.7; EDT-19.4 |
| **Opening** | One opening of a dashboard by one person or program, with its time zone, "today" and publication | CON-9.10 |
| **Panel** | One element placed on a dashboard: a chart, a KPI card, a table or pivot table, a map, a text, an image, a button, a filter control or a container. Stored as `ceyx.panel` | 10.2; CON-3 |
| **Parts of a whole** | The author's or the catalog's statement that a metric adds up over a field, which allows stacked and part-of-whole charts | CHT-1.4 |
| **Past data** | A dashboard opened over an earlier publication ("See as of <date>"), marked visibly | SC-4 |
| **Pattern** | A dashboard definition with empty places, used as a starting point | EDT-3 |
| **Pending export** | What Ceyx remembers of a long export: the job identifier, never data | EXP-6.8 |
| **Permission level** | View, Edit or Manage, granted to a group on a folder | 2.3 |
| **Person** | A human who signs in to Ceyx. Never called "user" in this specification | 2.1 |
| **Personal folder** | The private folder of each author | 2.3 |
| **Personal view** | A saved complete view state of one person over a dashboard: tab, filters, choices, selections, drill, order. Never a moment of the past nor full screen. One may be the person's "my start" | NAV-11; CON-8; CON-16.19 |
| **Piece** | A screen, a side panel or a set of commands another module contributes to the frame, mounted in a sandboxed frame with an opaque origin | CON-20.2; CON-21 |
| **Place** | A slot of a chart type that accepts catalog items (value, by, split by…) | CHT-3 |
| **Presentation** | A dashboard shown without the application frame, one tab at a time, moved by the person | NAV-2.4 |
| **Program** | Software that acts for a signed-in person through the program door, with that person's token. An assistant is a program | SGN-8 |
| **Program door** | The HTTP interface for programs: the same contracts, roles and limits as the browser; it never publishes, shares or creates links | 8.5; SGN-8 |
| **Public identity** | The machine identity with which Ceyx queries Accipiter for public visitors. It is not a person; for Accipiter it is one identity, and every public link shares its limits | 2.6; SGN-9.4 |
| **Public link** | An address that shows a pinned published version of a dashboard to anyone, without an account, with optional expiry and password | 2.6 |
| **Public visitor** | Someone who opens a public link. For Accipiter all public visitors are one identity | SC-11; CON-18 |
| **Published version** | A version of a dashboard that readers see; every one stays in the history | 2.5 |
| **Read-only mode** | The state in which a server serves dashboards but refuses every change, because storage cannot be written safely | ADM-6.6 |
| **Reader** | The Ceyx role that views, filters, explores and exports | 2.2 |
| **Reference image** | An image of the repository that shows exactly how a screen must look; the authority for appearance | FLU-6.5 |
| **Reference machine** | The computer, phone profile and server on which speed budgets are measured | PRF-2 |
| **Region boundaries** | The map resource with the shapes of regions, matched to the values of a field | 4.1 |
| **Restore point** | A named state of a draft the author can return to; made by the editor before large changes | CON-5.18; EDT-20.3 |
| **Review link** | A link to a mockup for discussion; it is never an authority | FLU-6.5 |
| **Role** | Reader, Author or Administrator: what a person may do in Ceyx, given by their groups | 2.1 |
| **Screen mode** | A dashboard shown alone on a wall screen: it advances and updates by itself, with no one at it, in a session of kind `screen`. Not a presentation | SC-4; NAV-3.22; NAV-3.28; SGN-4.9 |
| **Selection** | Marks or cells a person chose on a panel; it cross-filters the other panels | 10.9 |
| **Sequence** | An ordered list of steps in storage, each created once at the next number and never changed | STO-3 |
| **Size class** | How large a panel is drawn: `large`, `medium`, `small` or `very_small`, from its own box | LAY-1.12 |
| **Stale data** | Data older than the target Mergus declared for it; marked in the dashboard header | SC-2 |
| **Starter pack** | An optional file published with each release: a world base map, country boundaries and first-level region boundaries | MAP-8 |
| **Statement of an export** | What every exported file says about itself: what, from where, when, filtered how, with which receipts | EXP-2.7 |
| **Storage** | Where Ceyx keeps everything of STO-2: S3-compatible object storage or a local folder | 6.2; 13 |
| **Tab** | One screen of a dashboard's content, reached from its navigation | SC-7; NAV-3 |
| **Tab group** | A named node of a dashboard's structure that holds tabs, never another tab group: two levels at most | NAV-3 |
| **Then** | The publication of the person's last visit on another publication, or a moment the person names; the "before" of What changed | CHG-1.2 |
| **Thumbnail** | A small drawing of a dashboard made from its definition, never from data | NAV-12.4 |
| **To repair** | The list, for those who may edit, of dashboards whose references the model broke | NAV-12.5 |
| **Trash bin** | Where deleted dashboards and folders wait before they are removed: 30 days [Default] | ROL-5.4 |
| **Unplaced item** | An item a panel keeps after a change of type although the new type has no place for it; never queried | EDT-5.4 |
| **Use** | A request caused by an act of the person; only it moves the idle time of a session | SGN-4.8 |
| **View state** | What a reader has set on a dashboard: tab, filters, choices, selections, drill. Held by the address and by a personal view (`ceyx.view_state`) | CON-8 |
| **Visit** | One opening of a dashboard by a person; the moments of the last two are kept for "What changed" | CHG-1.2; CON-19 |
| **Void step** | A step written at an announced number that was never settled, so that a late writer cannot take it | STO-3.11 |
| **Wall display** | A person of a group the configuration names as such; their sessions are of kind `screen`, Reader only | SGN-4.9 |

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
