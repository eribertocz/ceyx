# 18. Export

The files Ceyx gives: the data of a panel or a tab as CSV, Excel or Parquet, and a dashboard
as a file. The contract of the request is CON-11. It builds on SC-9, D-3 (the server builds
exports), PVT-7 and RCT-5.3.

## EXP-1 Principles

- **EXP-1.1.** What I see, as a file: same filters, same choices, same "today", same
  figures (CON-11.2).
- **EXP-1.2.** Never cut, never rounded. A file has every row and every digit Accipiter
  delivered, or it is not delivered (CON-11.3).
- **EXP-1.3.** Every file carries its receipts (CON-11.4).
- **EXP-1.4.** The server streams the file and stores nothing; its memory does not grow with
  the size of the file (8.2).
- **EXP-1.5.** A file never carries anything that runs: no formula, no macro, no link that
  the author or the data wrote (PRI-16).
- **EXP-1.6.** Who may export is section 2.2; on a public link, only when the link allows
  it. Every export is an activity record: who, which panel of which version, format, receipt
  identifiers; never the data (CON-15.2).

## EXP-2 What is exported

- **EXP-2.1.** A panel: its values as a table, one row per combination, columns named by
  their labels. Columns calculated in Ceyx come after the others, marked in the header, and
  may be left out (CON-11).
- **EXP-2.2.** A chart exports its data, complete: every category, not only the ones drawn
  ("top N" is a choice of the screen; the file says which it has, and the person may ask for
  all).
- **EXP-2.3.** A pivot table: with its structure in Excel, or flat (PVT-7).
- **EXP-2.4.** A tab, Excel only: one sheet per panel that has data, in reading order, and
  one sheet of receipts.
- **EXP-2.5.** A map exports the table behind it, with the values that had no place on the
  map (MAP-4.4).
- **EXP-2.6.** Not in 1.0 (scope): a whole dashboard as PDF or image. Printing uses the
  browser's own print, with the print layout of 10.2.

## EXP-3 CSV

- UTF-8; the first line is the header; fields are quoted when they hold a comma, a quote or
  a line break (RFC 4180); lines end in CRLF.
- Numbers as Accipiter wrote them: point as decimal mark, no grouping, every digit. Dates as
  `YYYY-MM-DD`; instants in RFC 3339. Empty for a missing value.
- A text that begins with `=`, `+`, `-`, `@`, a tab or a line break is preceded by an
  apostrophe, so that a spreadsheet does not run it. Numbers are never changed by this rule.
- Option: a byte order mark at the start, on by default, so that spreadsheets read accents.
- The receipts go in a second file, and both come in one ZIP download.

## EXP-4 Excel

- One sheet per panel; header row frozen; column widths by content; the data time and the
  filters in force written above the table.
- A number is written as a number when it keeps every digit in a spreadsheet (15 significant
  digits); otherwise as text, with a note on the column, so no digit is lost in silence. Its
  number format (decimals, unit) is the one of the screen; the value underneath is complete.
- Dates as spreadsheet dates. Texts always as text, never as formulas. Totals as values
  (10.7).
- A sheet "Receipts" with each receipt in plain words (RCT-3) and its signed text.
- Limits of a sheet: 1 048 576 rows, 16 384 columns (PVT-7.1).

## EXP-5 Parquet

- The types of the result are kept exactly: decimals as decimals with their precision and
  scale, dates and instants as such.
- The receipt goes in the file's metadata under `accipiter.receipt` (RCP-7.1). The
  fingerprint covers the rows, so it holds for the same data in any format (RCP-7.2).
- One file per panel; a tab is not offered in Parquet.

## EXP-6 Running an export

- **EXP-6.1.** The server plans the export like the panel, runs it in the open session, and
  writes the file as the rows arrive. When the session has ended it opens a new one and the
  file says the data may differ from the screen (CON-11.2).
- **EXP-6.2.** Limits are Accipiter's for the person's lane. Before starting, Ceyx asks
  "check and estimate" and says when the export is heavy; one that cannot fit a limit is
  refused with the limit and what would fit.
- **EXP-6.3.** A long export runs as a background job of Accipiter; the person keeps working
  and is told when it is ready (`export_ready`), for as long as Accipiter keeps the result.
  It can be cancelled.
- **EXP-6.4.** An export that fails halfway leaves no usable file: the download ends in
  error, never as a shorter file that looks complete.
- **EXP-6.5.** File name: dashboard, panel and data time, with the characters a file system
  refuses replaced, at most 120 characters; the same on every platform.
- **EXP-6.6.** Every answer forbids keeping it in shared memories (`no-store`).

## EXP-7 A dashboard as a file

- **EXP-7.1.** "Download definition" gives the `ceyx.dashboard` document, with the library
  panels it links written inside as copies and its images beside it, in one ZIP. It holds no
  data and nothing of the installation (CON-2.9).
- **EXP-7.2.** "Import" reads such a file, runs the check, and creates a draft in the
  person's personal folder. What this installation lacks is listed one by one (CON-6,
  `needs`); nothing is dropped in silence and nothing is published by importing.
- **EXP-7.4.** An import file is untrusted. Limits [Default]: 20 MB compressed, 100 MB expanded,
  2 000 files, and an expansion of at most 100 times; only the names the format defines are
  read, a name with a path outside the archive or a link is refused, and the whole file is
  checked before anything is written. Images are decoded and stored again (CON-3.3).
- **EXP-7.3.** Importing the same file twice creates two dashboards; identifiers are given
  anew, and the links between them (detail tabs) are kept inside each.

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_EXP_NOT_ALLOWED` | The role or the public link does not allow exporting | `not_allowed` |
| `CYX_EXP_TOO_LARGE` | Over a limit of the lane or of the format (EXP-6.2, EXP-4) | `limit` |
| `CYX_EXP_FORMAT` | A format not offered for that request (a tab in Parquet) | `invalid_document` |
| `CYX_EXP_FAILED` | The export broke while running (EXP-6.4) | `unavailable` |
| `CYX_EXP_IMPORT_INVALID` | An imported file is not a valid definition | `invalid_document` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Export of a filtered panel | Same figures as the screen; same receipt fingerprint | EXP-1.1 |
| 2 | A decimal of 30 digits to Excel | Written as text with a note; every digit kept | EXP-4 |
| 3 | A text value `=HYPERLINK(...)` to CSV and Excel | Arrives as text; nothing runs | EXP-1.5, EXP-3 |
| 4 | A negative number to CSV | Unchanged | EXP-3 |
| 5 | A bar chart showing the top 12 of 300 | The file says which it has; "all" brings 300 | EXP-2.2 |
| 6 | Export over the lane's row limit | Refused before starting, with the limit | EXP-6.2 |
| 7 | The connection breaks halfway | The download fails; no shorter file | EXP-6.4 |
| 8 | A tab to Excel | One sheet per panel and a sheet of receipts | EXP-2.4 |
| 9 | Parquet of a decimal column | Decimal type with the same precision and scale; receipt in the metadata | EXP-5 |
| 10 | A public link without export | `CYX_EXP_NOT_ALLOWED`; nothing reveals more | EXP-1.6 |
| 11 | Server memory during an export of 5 000 000 rows | Flat | EXP-1.4 |
| 12 | Definition downloaded and imported into another Ceyx | A draft; what is missing listed | EXP-7 |
| 13 | An export | One activity record without data | EXP-1.6 |

## To verify

- How long Accipiter keeps the result of a background job, for the text of EXP-6.3.
