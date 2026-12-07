# 7. Glossary (approved 2026-12-07)

## Purpose
The fixed meaning of the terms of this specification. A term is always written the same way; a
synonym is a defect of the specification.

## Terms of Ceyx
| Term | Meaning | Stated in |
|---|---|---|
| **Activity log** | The record of who did what and when in Ceyx (publish, restore, move, delete, permissions, public links). It holds no business data | 2.7 |
| **Administrator** | The Ceyx role that organizes folders and permissions, creates public links and reassigns personal folders. It grants no data | 2.2 |
| **Author** | The Ceyx role that creates and edits dashboards, on a computer | 2.2 |
| **Base map** | The map resource drawn under a map: one PMTiles file served by Ceyx | 4.1 |
| **Breakdown** | To split a chart by another field while exploring | SC-5 |
| **Chart** | One visual element of a dashboard that shows the result of one or more queries | SC-2 |
| **Chart catalog** | The closed list of chart types Ceyx offers | 4.1 |
| **Check** | Asking Accipiter, before a chart is saved, whether its query is valid and how heavy it is | SC-7 |
| **Cross-filter** | A filter set by clicking an element of a chart, applied to the other charts | SC-3 |
| **Dashboard** | A named set of charts, filters, texts and tabs, stored as a dashboard definition | 1 |
| **Dashboard definition** | The document that describes a dashboard: layout, charts, the catalog elements they use, filters, texts. It holds no data | 1; 2.5 |
| **Dashboard file** | A dashboard definition exported as a file, to import it in another installation | 4.1; 6.4 |
| **Dashboard receipt** | One signed document with the receipts of every chart of a dashboard (the session summary of Accipiter) | SC-6 |
| **"Data as of"** | The moment of the data a dashboard shows, always visible in its header | SC-2 |
| **Dependent filter** | A filter whose list of values is narrowed by another filter | SC-3 |
| **Draft** | The version of a dashboard an author is editing, seen by nobody else | 2.5 |
| **Drill** | To open the detail of one value of a chart while exploring | SC-5 |
| **Edit conflict** | Two authors saving the same dashboard; the second receives a notice | 2.5 |
| **Explore** | To change a chart temporarily (table view, date level, breakdown, drill, sort, chart type) without changing the dashboard | SC-5 |
| **Export** | To download the result of a chart or table as CSV, Excel or Parquet, with its receipt | SC-9 |
| **Filter** | A condition that narrows what the charts of a dashboard show | SC-3 |
| **Filter scope** | The charts a filter affects, chosen by the author | SC-3 |
| **Folder** | A container of dashboards and subfolders, on which permissions are granted to groups | 2.3 |
| **Group** | A group of people of the identity provider, declared in the Ceyx configuration | 2.1 |
| **Home** | The first screen after sign-in: favorites, recent, folders and search | SC-1 |
| **Installation** | One running Ceyx with its storage, working with exactly one Accipiter | 6.4 |
| **Map resource** | A file a map needs that is not business data: a base map or region boundaries | 4.1 |
| **New data notice** | The notice "New data available", shown when there is a newer publication than the one the dashboard uses | SC-4 |
| **Past data** | A dashboard opened over an earlier publication ("See as of <date>"), marked visibly | SC-4 |
| **Permission level** | View, Edit or Manage, granted to a group on a folder | 2.3 |
| **Person** | A human who signs in to Ceyx. Never called "user" in this specification | 2.1 |
| **Personal folder** | The private folder of each author | 2.3 |
| **Personal view** | A saved set of filter values of one person over a dashboard | 2.2 |
| **Public identity** | The machine identity with which Ceyx queries Accipiter for public visitors. It is not a person | 2.6 |
| **Public link** | An address that shows a pinned published version of a dashboard to anyone, without an account, with optional expiry and password | 2.6 |
| **Public visitor** | Someone who opens a public link | SC-11 |
| **Published version** | A version of a dashboard that readers see; every one stays in the history | 2.5 |
| **Reader** | The Ceyx role that views, filters, explores and exports | 2.2 |
| **Region boundaries** | The map resource with the shapes of regions, matched to the values of a field | 4.1 |
| **Role** | Reader, Author or Administrator: what a person may do in Ceyx, given by their groups | 2.1 |
| **Screen mode** | A display of a dashboard for a wall screen, which updates by itself when there is new data | SC-4 |
| **Stale data** | Data older than the target Mergus declared for it; marked in the dashboard header | SC-2 |
| **Storage** | Where Ceyx keeps definitions, map resources, the activity log and minimal data about people: object storage or a local folder | 6.2 |
| **Tab** | One page of a dashboard | SC-7 |
| **Trash bin** | Where deleted dashboards and folders wait 30 days before they are removed | 2.5 |

## Terms of Accipiter, as Ceyx uses them
They keep the meaning of the Accipiter glossary.

| Term | In Ceyx |
|---|---|
| **Access token** | The credential Ceyx presents to Accipiter for a person or for the public identity |
| **Catalog** | What a person may ask: datasets, fields and metrics; the only source of the editor and of exploration |
| **Metric**, **field**, **dataset** | Elements of the catalog, defined in Menura |
| **Publication** | One data publication of Mergus; a dashboard uses one at a time |
| **Receipt** | The signed proof that comes with every result; shown per chart |
| **Session** | What pins model, publication, "today" and time zone; one per open dashboard |

## Words not used
| Not used | Use |
|---|---|
| Report, workbook, board | Dashboard |
| Widget, tile, visual, panel (for a chart) | Chart |
| Page (of a dashboard) | Tab |
| User | Person, public visitor |
| Workspace, project, space | Folder |
| Snapshot (of a dashboard) | Published version |
