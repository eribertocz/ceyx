# 18. Export

The files Ceyx gives: the data of a panel or a tab as CSV, Excel or Parquet, and a dashboard
as a file. The contract of the request is CON-11. It builds on SC-9, D-3 (the server builds
exports), PVT-7 and RCT-5.3.

## EXP-1 Principles

- **EXP-1.1.** What I see, as a file: same filters, same choices, same "today", same
  figures (CON-11.2), within EXP-2.2. For a session with `has_live_tables` (Accipiter
  SES-8.1) the figures of the file may differ from the screen, and the statement of the
  export (EXP-2.7) says so.
- **EXP-1.2.** Never cut, never rounded. A file has every row and every digit Accipiter
  delivered, or it is not delivered (CON-11.3, PRI-1).
- **EXP-1.3.** Every file carries its receipts (CON-11.4).
- **EXP-1.4.** The server stores nothing of an export, not even a temporary file (PRI-14).
  CSV and Parquet are written as the rows arrive, and the memory of the server does not
  grow with the size of the file (PRF-3). Excel is the one exception: it is built in memory
  under the cap of EXP-4.5.
- **EXP-1.5.** A file never carries anything that runs: no formula, no macro, no link that
  the author or the data wrote (PRI-16).
- **EXP-1.6.** Who may export is ROL-2; on a public link, only when the link allows it
  (CON-18); never from a wall display (ROL-2.6). Every export is an activity record: who, which panel of which version, format,
  receipt identifiers; never the data (CON-15.2).

## EXP-2 What is exported

- **EXP-2.1.** A panel: its values as a table, one row per combination, columns named by
  their labels (in Parquet, EXP-5.4). Columns calculated in Ceyx come after the others,
  marked in the header, and may be left out (`options`, CON-11.1).
- **EXP-2.2.** Limits of a chart are of two kinds. A `limit` the author set ("top 10
  customers") is part of the question: screen, export and receipt all carry it. A limit of
  what fits the drawing (CHT-6) is not: by default the file has every member, and the
  dialog offers "only the N on screen" (`options.only_shown`). The statement of the export
  says which of the two the file holds.
- **EXP-2.3.** A pivot table: with its structure in Excel, or flat (PVT-7).
- **EXP-2.4.** A tab, Excel only: one sheet per panel that has data, in reading order, and
  one sheet of receipts (EXP-4.4).
- **EXP-2.5.** A map exports the table behind it, with the values that had no place on the
  map (MAP-4.4).
- **EXP-2.6.** Not in 1.0 (4.2): a whole dashboard as PDF or image. Printing uses the
  browser's own print, under the rules of LAY-2.
- **EXP-2.7.** The statement of an export. Every file says what it holds: dashboard, tab and
  panel by name, version, the filters in force, "data as of", "today" and its time zone, the
  author's limit when there is one, "all members" or "only the N on screen" (EXP-2.2), and,
  when they apply, "includes live data" (EXP-1.1) and "the data may differ from the screen"
  (EXP-6.1). It is written above the table in Excel, in the receipts file in CSV, and under
  the metadata key `ceyx.export` in Parquet.
- **EXP-2.8.** An export made while "What changed" is on (`compare_to`, CON-11.1) follows
  CHG-1.9.

## EXP-3 CSV

- **EXP-3.1.** UTF-8; the first line is the header; fields are quoted when they hold a
  comma, a quote or a line break (RFC 4180); lines end in CRLF.
- **EXP-3.2.** CSV is never localized. Numbers are as Accipiter wrote them: point as decimal
  mark, no grouping, every digit. Dates are `YYYY-MM-DD`; instants are RFC 3339. A missing
  value is empty. The language of the export changes only the column names (DSG-4.5). The
  dialog says "To open in a spreadsheet, choose Excel".
- **EXP-3.3.** A text that begins with `=`, `+`, `-`, `@`, a tab or a line break is preceded
  by an apostrophe, so that a spreadsheet does not run it. The rule covers the cells of text
  columns, the header labels and every text of the receipts file. Values of number columns
  are never changed by it.
- **EXP-3.4.** Option `byte_order_mark`: a byte order mark at the start, on by default, so
  that spreadsheets read accents.
- **EXP-3.5.** The receipts go in a second file, with the statement (EXP-2.7); both come in
  one ZIP download, and the receipts file is the last member of the archive (EXP-6.4).
- **EXP-3.6.** Option `semicolon_and_decimal_comma`, off by default: fields are separated by
  `;` and the decimal mark of numbers is a comma. Nothing else changes: no grouping, every
  digit, the same dates. The statement says the option was used.

## EXP-4 Excel

- **EXP-4.1.** One sheet per panel; header row frozen; column widths by content; the
  statement (EXP-2.7) written above the table.
- **EXP-4.2.** A number is written as a number when it keeps every digit in a spreadsheet
  (15 significant digits); otherwise as text, with a note on the column, so no digit is lost
  in silence. Its number format (decimals, unit) is the one of the screen (DSG-4.5); the
  value underneath is complete.
- **EXP-4.3.** Dates are spreadsheet dates. Texts are always text cells, never formulas.
  Totals are values (10.7).
- **EXP-4.4.** A sheet "Receipts", the last of the workbook, with each receipt in plain
  words (RCT-3.5) and its signed text.
- **EXP-4.5.** Limits [Default]: at most 200 000 rows per sheet and 1 000 000 cells per
  workbook, and never more than the 16 384 columns of the format. Every row of a sheet
  counts: the statement, the header levels and the data. The workbook is built in memory,
  at most 256 MiB per export [Default] and 2 workbooks at once per server [Default]; it is
  never written to a temporary file (PRI-14). An export over a limit is refused with
  `CYX_EXP_TOO_LARGE`, which states the number of data rows that fit, and CSV or Parquet is
  offered. The refusal comes before any query runs when the estimate (EXP-6.2) already
  shows it.
- **EXP-4.6.** A workbook leaves the server only when it is whole, so an Excel export is
  always asked, announced and then downloaded (EXP-6.7), never a download that stays silent
  while it is built.

## EXP-5 Parquet

- **EXP-5.1.** The types of the result are kept exactly: decimals as decimals with their
  precision and scale, dates and instants as such.
- **EXP-5.2.** Receipts in the metadata of the file. A file that is the unchanged result of
  one query (EXP-5.4) carries Accipiter's signed receipt under the metadata key Accipiter
  fixes for exported files (Accipiter RCP-7.1); until Accipiter fixes the exact field
  (Accipiter RCP-7.3, RDM-5.10), also such a file uses Ceyx's key. Every other file carries
  all its signed receipts, each with its role, under Ceyx's own key `ceyx.receipts`, and
  its statement says "verify by receipt identifier". This is the only rule on the key; the
  others cite it.
- **EXP-5.3.** One file per panel; a tab is not offered in Parquet (`CYX_EXP_FORMAT`).
- **EXP-5.4.** Columns keep the names of the result; the label of each goes in the metadata
  of its column. Ceyx checks the fingerprint before it writes (RCT-2.3). Anyone can compute
  it again from the file only when the file is the unchanged result of one query: a panel
  fed by one query, exported without calculated columns. Accipiter's fingerprint covers
  names, types and rows (Accipiter RCP-3.1), so a file with calculated columns or with the
  results of several queries does not give it.

## EXP-6 Running an export

- **EXP-6.1.** The server plans the export like the panel and runs it in the open session.
  When the session has ended, the export follows DSH-7.4: the session is opened again on the
  same publication with the same "today" and time zone. When that is not possible, or the
  model changed, the statement says "the data may differ from the screen" (CON-11.2).
- **EXP-6.2.** Limits. An export that runs at once obeys the limits of the person's lane in
  Accipiter (`accipiter.capabilities.limits`); a background one runs in Accipiter's
  `background` lane (Accipiter JOB-1.1). Before starting, Ceyx asks "check and estimate"
  (Accipiter JOB-7), which counts as one request of the person. An export that cannot fit
  the limits of the lane it would run in is refused with `CYX_EXP_TOO_LARGE`, the limit and
  what would fit.
- **EXP-6.3.** A long export. An export is long when the estimate gives the cost class
  `heavy`, or more rows than the `max_rows` of the person's lane, or when it reaches the
  time limit of that lane while running. A long export runs as a background job of
  Accipiter (Accipiter JOB-4): Ceyx sends `allow_background = true` only for exports, and
  for nothing else. A job that starts after the time limit starts again from the beginning
  (Accipiter JOB-4.3), with the same pinned state. It needs the scope
  `accipiter:background` (SGN-2); when the person's token lacks it, or the visitor came by
  a public link, a long export is refused with `CYX_EXP_TOO_LARGE`. Ceyx does not use
  Accipiter's own export and never asks for `accipiter:export`: the server builds every file.
- **EXP-6.4.** A failed export never looks complete. Three guards, all required:
  1. The file. Each format ends with a part without which it does not open: the directory
     of the ZIP (CSV and Excel) and the footer of Parquet. The server writes that part only
     after the verdict `verified` of RCT-2.3, and the receipts are the last member before
     it.
  2. The transport. A failure, a failed verdict, the end of the person's session
     (SGN-4.3) or a server stop ends the answer with an aborted stream, never with a clean
     end.
  3. The browser. The Export part of the application receives the file and hands it to the
     person only after the clean end. It holds the file in the memory of the window up to
     the bound of PRF-3 for a buffered stream. Above the bound it writes to a place the
     person chooses first, through the browser's file-writing interface that commits only
     on close, and discards on failure. In a browser without that interface, a file above
     the bound goes through the browser's own download, from a one-use address (CON-34.2),
     protected by guards 1 and 2.

  A failed export shows `CYX_EXP_FAILED`, or `CYX_RCT_INVALID` for a failed verdict.
- **EXP-6.5.** File name: dashboard name, panel title and data time. Of the NFC text it
  keeps letters, digits, space, `-` and `_`; control characters and direction marks are
  removed; every other character becomes `_`; a reserved device name gets the prefix `_`;
  at most 120 characters before the extension. `Content-Disposition` is `attachment` with
  the name as RFC 6266 `filename*` (UTF-8) and an ASCII `filename`. The same rule names the
  members of a ZIP. The name is the same on every platform.
  From 0.8.0 a letter also keeps the combining marks NFC leaves apart, as some scripts need.
- **EXP-6.6.** Every answer of an export carries `Cache-Control: no-store`: no cache keeps
  it.
- **EXP-6.7.** Asked, announced, downloaded. An Excel export and a background export answer
  at once with an export identifier. The person keeps working and is told by `export_ready`
  (CON-14) when the file can be downloaded. Accipiter notifies nobody (Accipiter JOB-1.3):
  the server that holds the person's event stream reads the status of the job, one call at
  a time per job, waiting with `Prefer: wait` up to 30 seconds (Accipiter JOB-2.5), only
  while the person's session lives. An export can be cancelled; the job is then cancelled in
  Accipiter.
- **EXP-6.8.** What Ceyx remembers of a background export is a "pending export" (STO-2): the
  person, the identifier of the job, the export request and the instant. No data. It is
  removed when the person cancels and when the result ends, 24 hours after the job ended
  (Accipiter JOB-3.4). The result itself stays in Accipiter. Only the person who asked
  collects it, with a token valid at that moment (Accipiter JOB-3.1); any other person gets
  `CYX_EXP_NOT_FOUND`. Each download is a collection with its own receipt (RCT-2.4). When
  Accipiter answers that the permissions changed (`ACC_JOB_PERMISSIONS_CHANGED`), the export
  ends with `CYX_EXP_PERMISSIONS_CHANGED`; when the result has expired, with
  `CYX_EXP_EXPIRED`. A refusal for the person's job quota (`ACC_JOB_USER_QUOTA`) shows the
  quota text of ERR-3.5 and is not tried again by Ceyx.
- **EXP-6.9.** Caps. A person has at most 2 exports running and 3 waiting [Default]; one
  more is refused with `CYX_EXP_TOO_MANY`. A waiting export says its place in the order.
  Each server runs exports on their own pool of workers, half its cores, so that an export
  never delays the checks of panels (RCT-2.6); new exports are shed as PRF-6 says.
- **EXP-6.10.** A server that stops (ADM-8.6) does not wait for running exports: it ends
  them as EXP-6.4 says, and the person is told "The export was interrupted. Ask for it
  again." A background job is not touched: it lives in Accipiter and its pending export in
  storage.

## EXP-7 A dashboard as a file

- **EXP-7.1.** "Download definition" gives the `ceyx.dashboard` document, with the library
  panels it links written inside as copies and its images beside it, in one ZIP. It holds no
  data and nothing of the installation (CON-2.9).
- **EXP-7.2.** "Import" (an act of CON-16.9) reads such a file, runs the check, and creates
  a draft in the folder the person names, or in their personal folder when they name none
  (EXP-7.9). What this installation lacks is listed one by one
  (CON-6, `needs`); nothing is dropped in silence and nothing is published by importing.
- **EXP-7.3.** Importing the same file twice creates two dashboards; identifiers are given
  anew, and the links between them (detail tabs) are kept inside each.
- **EXP-7.4.** An import file is untrusted. Limits (constants, so that every dashboard Ceyx
  exports can be imported): 20 MB compressed; 24 MB expanded; 2 000 files; images 16 MB in
  total, each at most 4 096 × 4 096 pixels. The limits count the bytes really expanded, and
  reading stops at the limit. Only the names the format defines are read. Refused with
  `CYX_EXP_IMPORT_INVALID`: a name with a path outside the archive, a link, two members
  with the same name, an encrypted member, a member that is itself an archive, a declared
  size that differs from the real one. Over a limit: `CYX_EXP_IMPORT_TOO_LARGE`. The whole
  file is checked before anything is written. Images are decoded one at a time and stored
  again (CON-3.3).
- **EXP-7.5.** An import uses at most 96 MiB of memory. At most 1 import at once per person
  and 2 per server [Default]; one more is refused with `CYX_EXP_IMPORT_BUSY`.
- **EXP-7.6.** A dashboard at every limit of its contract (CON-2), downloaded as a file, is
  imported without a refusal; a test proves it.
- **EXP-7.7.** **The members of the file.** A ZIP whose members are `dashboard.json`, the
  `ceyx.dashboard` (CON-2); `panels/<id>.json`, one `ceyx.panel` for each library panel the
  dashboard links, `<id>` its `id`; and `images/<name>`, each image the documents name, `<name>`
  as they name it. Any other member counts toward the limits of EXP-7.4 and is not read. A file
  without `dashboard.json` is `CYX_EXP_IMPORT_INVALID`. In 0.3.0 the import creates no library
  panel entry: each link of the dashboard to a library panel (CON-2.15) is replaced in the draft
  by a copy of its `panels/<id>.json`, checked as EXP-7.10 says, with a new `id` (EXP-7.3).
- **EXP-7.8.** **How the file is sent.** `POST /entries` with the way `import` takes the file
  itself as its body, of type `application/zip`, with `way=import` and, when given, `folder`
  as parameters of the address (CON-31.5). Its limit is the 20 MB of EXP-7.4, not the 4 MiB of
  CON-26.3; over it the answer is `CYX_EXP_IMPORT_TOO_LARGE`, before the body is read further.
- **EXP-7.9.** **Where the draft goes, and its name.** Into `folder`, where the person needs
  `create` (`CYX_LIB_NOT_ALLOWED`; ROL-9.2); without `folder`, into their personal folder. Its
  name is the `name` of `dashboard.json`; when that name is taken in the folder (CON-16.3), the
  draft takes the name followed by a space and the smallest number from 2 in parentheses that
  is free (`Sales (2)`), so importing the same file twice gives two drafts (EXP-7.3).
- **EXP-7.10.** **What an import checks before the check of CON-6 exists.** Until the
  complete check enters (0.10.0), an import checks each document against its contract (CON-1.19) and its own
  references: every library panel the dashboard links is in `panels/`, every image named is in
  `images/`, and every link between tabs and panels names one of the file. Nothing of the model
  is checked. A finding answers `CYX_EXP_IMPORT_INVALID` with `location.pointer` inside the
  member, prefixed by the member's name as one token of the pointer (`/panels~1p_a1.json/name`,
  RFC 6901), and nothing is written (EXP-7.4). An accepted import answers 201 with the
  `ceyx.entry` of the draft.
- **EXP-7.11.** **How the file is given.** `download_definition` answers 200 with the ZIP of
  EXP-7.7 as `application/zip`, with `Cache-Control: no-store` (EXP-6.6). Its name is that of the
  entry and `.zip`, by the rule of EXP-6.5. Every document in it is in its canonical form
  (CON-1.5) and has passed Delivery with the catalog of the person who asks (CON-1.25): the file
  never tells what the screen would not. The same version, person and catalog give the same bytes.
  Only a person whose catalog has every item gets the whole definition; imported, it gives a
  dashboard equal to the one downloaded but for its new identifiers (EXP-7.3) and the `hash` of its
  JPEG images, which an import writes again (EXP-7.4).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_EXP_NOT_ALLOWED` | The role or the public link does not allow exporting | `not_allowed` | Exporting is not allowed here. | EXP-1.6 |
| `CYX_EXP_TOO_LARGE` | Over a limit of the lane or of the format, or a long export without the means to run it | `limit` | The export is larger than a limit allows. | EXP-4.5, EXP-6.2, EXP-6.3 |
| `CYX_EXP_FORMAT` | A format not offered for that request (a tab in CSV or Parquet) | `invalid_document` | This format is not offered for what was asked. | EXP-2.4, EXP-5.3 |
| `CYX_EXP_FAILED` | The export broke while running, or the server stopped | `unavailable` | The export was interrupted. | EXP-6.4, EXP-6.10 |
| `CYX_EXP_TOO_MANY` | The person already has the allowed exports running and waiting | `too_many_requests` | Too many exports at once. | EXP-6.9 |
| `CYX_EXP_NOT_FOUND` | An export identifier that does not exist or is someone else's | `not_found` | Export not found. | EXP-6.8 |
| `CYX_EXP_PERMISSIONS_CHANGED` | The permissions of the person changed before the result was collected | `not_allowed` | Your permissions changed since this export was asked. | EXP-6.8 |
| `CYX_EXP_EXPIRED` | The result of a background export is no longer kept, or it is collected by a session that is not its owner's (CON-11.8) | `not_found` | The result of this export is no longer kept. | EXP-6.8 |
| `CYX_EXP_IMPORT_INVALID` | An imported file is not a valid definition or breaks a rule of the archive | `invalid_document` | The file is not a valid dashboard file. | EXP-7.2, EXP-7.4 |
| `CYX_EXP_IMPORT_TOO_LARGE` | An imported file is over a limit | `limit` | The file is larger than a limit allows. | EXP-7.4 |
| `CYX_EXP_IMPORT_BUSY` | Another import of the person, or the allowed imports of the server, are running | `too_many_requests` | Another import is running. | EXP-7.5 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Export of a filtered panel over versioned data (no live tables) | Same figures as the screen; same receipt fingerprint | EXP-1.1 |
| 2 | A decimal of 30 digits to Excel | Written as text with a note; every digit kept | EXP-4.2 |
| 3 | A text value `=HYPERLINK(...)` to CSV and Excel; a column label that begins with `@` | Arrive as text; nothing runs | EXP-1.5, EXP-3.3, EXP-4.3 |
| 4 | A negative number to CSV | Unchanged | EXP-3.3 |
| 5 | A bar chart drawing 12 of 300 members, no author limit | The file has 300 and says "all members"; with `only_shown`, 12 and says so | EXP-2.2 |
| 6 | Export over the lane's row limit, no background scope | `CYX_EXP_TOO_LARGE` before starting, with the limit | EXP-6.2, EXP-6.3 |
| 7 | The connection breaks halfway | The download fails; nothing handed to the person; any part left does not open | EXP-6.4 |
| 8 | A tab to Excel | One sheet per panel; "Receipts" is the last sheet | EXP-2.4, EXP-4.4 |
| 9 | Parquet of a panel fed by one query, with a decimal column | Same precision and scale; result names kept; fingerprint computed from the file equals the receipt's | EXP-5.1, EXP-5.4 |
| 10 | A public link without export | `CYX_EXP_NOT_ALLOWED`; nothing reveals more | EXP-1.6 |
| 11 | Server memory during a background CSV export of 5 000 000 rows | Within PRF-3; no file on the server's disk | EXP-1.4 |
| 12 | Definition downloaded and imported into another Ceyx | A draft; what is missing listed | EXP-7.1, EXP-7.2 |
| 13 | An export | One activity record without data | EXP-1.6 |
| 14 | A bar chart with the author's limit 10 | Screen, file and receipt have 10; the statement names the limit | EXP-2.2 |
| 15 | CSV in Spanish, default options | Spanish column names; point decimals; `,` separator | EXP-3.2 |
| 16 | CSV with `semicolon_and_decimal_comma` | `;` separator; comma decimals; no grouping; the statement says so | EXP-3.6 |
| 17 | The ZIP of a CSV export | The receipts file is its last member and holds the statement | EXP-3.5, EXP-2.7 |
| 18 | Excel of 250 000 rows | `CYX_EXP_TOO_LARGE` with the data rows that fit; CSV and Parquet offered; no temporary file | EXP-4.5 |
| 19 | Parquet of a panel with a calculated column | Receipts under `ceyx.receipts`; the statement says "verify by receipt identifier" | EXP-5.2 |
| 20 | An export in a session with live tables | The statement says "includes live data" | EXP-1.1, EXP-2.7 |
| 21 | An export after the session ended and the model changed | The statement says the data may differ | EXP-6.1 |
| 22 | The verdict of a CSV export is `failed` | Stream aborted; no ZIP directory written; `CYX_RCT_INVALID` | EXP-6.4 |
| 23 | A dashboard named with a direction mark, `/` and `CON` | Clean name by the rule; header with `filename*` | EXP-6.5 |
| 24 | A long export, the window left open | Runs as a job; `export_ready` arrives; the file downloads | EXP-6.3, EXP-6.7 |
| 25 | A pending export, seen by another person | `CYX_EXP_NOT_FOUND` | EXP-6.8 |
| 26 | Collection after the permissions changed; after 24 hours | `CYX_EXP_PERMISSIONS_CHANGED`; `CYX_EXP_EXPIRED` and the pending export removed | EXP-6.8 |
| 27 | Storage after a background export | A pending export with the job identifier; no data | EXP-6.8 |
| 28 | A sixth export of one person while two run and three wait | `CYX_EXP_TOO_MANY` | EXP-6.9 |
| 29 | The server stops during a CSV export and during a background one | The first ends with `CYX_EXP_FAILED` within the stop time; the second is collected from another server | EXP-6.10 |
| 30 | The same file imported twice | Two dashboards; new identifiers; inner links kept | EXP-7.3 |
| 31 | Import files: 25 MB expanded; a declared size that lies; two members of one name; a nested archive; a path outside | `CYX_EXP_IMPORT_TOO_LARGE` for the first, `CYX_EXP_IMPORT_INVALID` for the rest; nothing written | EXP-7.4 |
| 32 | A dashboard at every contract limit, downloaded and imported | Accepted | EXP-7.6 |
| 33 | Two imports of one person at once | The second gets `CYX_EXP_IMPORT_BUSY` | EXP-7.5 |
| 34 | A tab asked in Parquet | `CYX_EXP_FORMAT` | EXP-5.3 |
| 35 | A file with `dashboard.json`, two panels and an image, and a member `notes.txt` | One draft with the two panels and the image; `notes.txt` not read | EXP-7.7 |
| 36 | A file without `dashboard.json` | `CYX_EXP_IMPORT_INVALID` | EXP-7.7 |
| 37 | A body of 21 MB; a body sent as `application/json` | `CYX_EXP_IMPORT_TOO_LARGE` before reading further; `CYX_HTTP_BODY_INVALID` | EXP-7.8 |
| 38 | The same file imported twice into one folder; once without `folder`; once into a folder where the person has View | `Sales` and `Sales (2)`; a draft in the personal folder; `CYX_LIB_NOT_ALLOWED` | EXP-7.9, EXP-7.3 |
| 39 | A dashboard that links a panel missing from `panels/`; a panel whose `name` is empty; a metric the model does not have | `CYX_EXP_IMPORT_INVALID`; the same at `/panels~1p_a1.json/name`; accepted in 0.3.0 | EXP-7.10 |
| 40 | A definition downloaded by a person whose catalog lacks one metric; by one who has them all, twice, then imported | The panel without its data (ROL-4.1), no name of the metric in any byte; the same bytes twice, and an equal dashboard but for its identifiers, its images PNG and WebP | EXP-7.11, EXP-7.3 |

## To verify

- By measurement before 0.8.0 ends: that a workbook at the limits of EXP-4.5 is built
  within its memory cap with the approved library (9.3); if not, the limits are lowered,
  never the cap raised by a temporary file.
