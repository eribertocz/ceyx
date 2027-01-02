# 26. Performance and capacity

The speed Ceyx must reach, the memory and size it may use, how long it waits for a neighbor, how
it retries, what it does when it has too much work, and how all of it is tested. Every number on
these matters lives here; the other chapters cite `PRF-n` and keep none of their own. A value
marked **[Default]** is one the administrator may change (CNV-3); a value marked
"[to measure before <version>]" is an estimate that a measurement on the reference machine
confirms or corrects, by a specification pull request, before that version closes. Everything
else is a constant.

Units: 1 KB is 1 000 bytes and 1 MB is 1 000 KB (sizes on the wire and in the browser);
1 KiB is 1 024 bytes and 1 MiB is 1 024 KiB (memory of the server).

## PRF-1 Speed budgets

- **PRF-1.1.** Each budget of this section is absolute and is measured as PRF-7.3 says: on the
  reference machine of PRF-2, with the fixtures of PRF-2, against the test implementation of
  Accipiter (PRF-2.12), which answers in at most 2 ms. That time counts against Ceyx: nothing is
  subtracted. "Median" is the median of 5 runs; a percentile is taken over the number of
  samples its row states. "60 frames per second" means: during the scripted movement at least
  95 % of the frames take 16.7 ms or less and no frame takes more than 50 ms.
- **PRF-1.2.** The budgets, with the event that starts and the event that ends each measurement,
  are these:

| ID | Target | Starts at | Ends at | Fixture | Machine | Budget | Statistic | From |
|---|---|---|---|---|---|---|---|---|
| PRF-1.3 | First opening on a computer | The start of the navigation to the address of the dashboard, with a valid session cookie, no file of the application in the browser's cache and no sign-in redirect | The frame in which the last panel of the first screen is drawn with the verdict "verified" | Dashboard A | Reference computer | 1.5 s | Median | 0.7.0 |
| PRF-1.4 | First opening on a phone | As PRF-1.3 | As PRF-1.3 | Dashboard A | Phone profile | 3 s | Median | 0.16.0 |
| PRF-1.5 | What the server adds to a query whose result has at most 500 rows | The last byte of the `ceyx.panel_request` received by the server | The last byte of that query's answer, with its verdict, sent by the server | Dashboard B | Reference server | 50 ms | 95th percentile of 1 000 queries | 0.5.0 |
| PRF-1.6 | Recomputing the fingerprint of a result above 500 rows | The first row received | The verdict | Reference map, 1 000 000 rows | Reference server | 60 µs per row and per core; 6 s per 1 000 000 rows [to measure before 0.5.0] | Median | 0.5.0 |
| PRF-1.7 | Reaction to a filter, a choice or a selection | The input event that sets the value (key down, pointer up) | The frame in which the control shows the new value and the source mark is emphasized (SEL-4.4) | Dashboard B | Reference computer | 100 ms | 95th percentile of 100 acts | 0.9.0 |
| PRF-1.8 | A panel is drawn once its result has arrived | The last byte of the panel's answer received by the browser, verdict included | The frame in which the panel is drawn | Dashboard B, results of at most 2 000 rows | Reference computer | 100 ms [to measure before 0.6.0] | 95th percentile of 100 panels | 0.6.0 |
| PRF-1.9 | Change to a tab whose results are held in memory | The input event | The frame in which the first screen of the tab is drawn | Dashboard B | Reference computer | 100 ms [to measure before 0.7.0] | 95th percentile of 100 changes | 0.7.0 |
| PRF-1.10 | Scrolling a table | The first step of the scripted scroll, top to bottom in 10 s | Its last frame | Reference table, as a table panel | Reference computer | 60 frames per second | PRF-1.1 | 0.11.0 |
| PRF-1.11 | Scrolling a pivot table of 100 000 cells | The first step of the scripted scroll, end to end in both directions in 20 s, blocks loading as they are reached | Its last frame | Reference pivot | Reference computer | 60 frames per second | PRF-1.1 | 0.11.0 |
| PRF-1.12 | Moving and zooming a map | The first step of the scripted pan and zoom of 10 s | Its last frame | Reference map, at the point limit in force for the device (MAP-6) | Reference computer; phone profile | 60 frames per second | PRF-1.1 | 0.14.0 |
| PRF-1.13 | First drawing of a map at its point limit | The last byte of Accipiter's answer received by the server | The frame in which every point is drawn | Reference map, at the point limit in force for the device (MAP-6) | Reference server and reference computer | 5 s [to measure before 0.14.0] | Median | 0.14.0 |

- **PRF-1.14.** A map whose point limit the administrator raised above the default (MAP-6) is
  measured by the scripts of PRF-1.12 and PRF-1.13 at 1 000 000 points; the result is reported
  in the release notes and gates nothing.
- **PRF-1.15.** No algorithm on the path of a request, in the server or in the browser, is
  quadratic in the size of a definition, a catalog, the index or a result.
- **PRF-1.16.** A budget changes only through a specification pull request approved by the
  maintainer. If PRF-1.6 misses its budget when measured, need RDM-5.23 is sent to Accipiter and
  the budget stays until it is answered. Until then its cost per row and core is judged, and its
  time per 1 000 000 rows is shown and judges nothing.

## PRF-2 Reference machine and fixtures

- **PRF-2.1.** The reference machines are described in `perf/reference-machine.toml`, a file of
  the maintainer (FLU-9.1): the runner model, its processor, its graphics adapter, the build of
  the pinned browser and the container images. A measurement made on anything else is marked
  "not on the reference machine" in its report and never passes or fails a gate (TST-3.5).
- **PRF-2.2.** The classes of machine that file must meet are these:

| ID | Name | Definition |
|---|---|---|
| PRF-2.3 | Reference computer | 4 processor cores, 8 GB of memory, one integrated graphics adapter (not software rendering), a window of 1 920 × 1 080 CSS pixels, the pinned Chromium; network to the Ceyx server shaped to 50 Mbit/s in both directions and 20 ms of round trip |
| PRF-2.4 | Phone profile | The reference computer with its processor slowed 4 times by the browser, a window of 390 × 844 CSS pixels with touch input (a phone as LAY-1.11 defines it), network shaped to 9 Mbit/s in both directions and 170 ms of round trip. This is what "4G" means in this specification |
| PRF-2.5 | Reference server | 4 processor cores, 8 GB of memory, one Ceyx server; storage is the S3-compatible store of TST-3.3 with the injected latency of STO-12 |

- **PRF-2.6.** The fixtures are generated by code of the repository (`perf/fixtures/`) from fixed
  parameters and a fixed seed, so every run reads the same bytes. Their data is invented
  (TST-1.5) and they are never shipped. They are these:

| ID | Fixture | Definition |
|---|---|---|
| PRF-2.7 | Dashboard A | One tab of 12 panels (4 KPI cards, 4 line charts, 3 bar charts, 1 pie chart) whose default view plans exactly 30 queries; 8 panels are on the first screen of the reference computer |
| PRF-2.8 | Dashboard B | One tab of 25 panels (6 KPI cards, 15 charts of the types of Dashboard A, 4 tables) whose default view plans exactly 50 queries, with 3 dashboard filters and cross-filter in "filter" mode |
| PRF-2.9 | Reference table | One dataset of 2 000 000 rows and 50 columns (10 fields and 40 metrics), shown as a table panel in pages |
| PRF-2.10 | Reference pivot | A pivot table over the reference table with 3 row fields, 1 column field of 50 members and 2 metrics, of which the scripted scroll shows 100 000 cells |
| PRF-2.11 | Reference map | 1 000 000 points (latitude, longitude, one metric, one field of 8 members used for color), with a filter that leaves exactly 250 000 and one that leaves exactly 50 000 |

- **PRF-2.12.** The test implementation of Accipiter serves the fixtures from results built
  beforehand, each with a valid receipt signed by a test key. Its own time is at most 2 ms on the
  reference server: the 95th percentile of the queries of Dashboard B, 50 at once, from the first
  byte of the question to the last one of the answer, the median of 5 runs. Most of it is the
  signature of the receipt, which is made for each answer as Accipiter makes it. It states the
  limits of Accipiter's defaults in its capabilities (Accipiter LIM-4.2 and Accipiter LIM-4.3) unless a case
  says otherwise.
- **PRF-2.13.** A fixture or a reference machine changes only through a pull request approved by
  the maintainer, which also states the new measured value of every budget that uses it.

## PRF-3 Bounds of memory and size

- **PRF-3.1.** The memory of a Ceyx server does not grow with the size of a result. A result
  passes through as a stream (8.2) and the server holds a whole result only in the two cases of
  PRF-3.4 and PRF-3.6. The bounds of the server are these:

| ID | What | Bound | Over the bound |
|---|---|---|---|
| PRF-3.2 | Memory one request may use, outside the buffers of its streams | 32 MiB | The request ends with `CYX_ADM_CALL_TOO_LARGE` |
| PRF-3.3 | Recomputing fingerprints (RCT-2.3) | On a bounded pool of blocking threads, never on the async runtime; rows are hashed in parallel; interactive work uses at most half the cores, export work has a pool of its own of the same size | Work waits for a free thread |
| PRF-3.4 | Calculated columns and pairings ("calculated in Ceyx", comparisons, "What changed") | Only on results of at most 10 000 rows, held whole; at most 8 MiB per query and 64 MiB per call | The panel shows the values Accipiter delivered without the calculated columns and says why (`fallback`, CON-10) |
| PRF-3.5 | Excel export: size | The rows per sheet and cells per workbook of EXP-4.5 | Refused with the limit; CSV and Parquet are offered (EXP-4) |
| PRF-3.6 | Excel export: memory | Built in memory, never in a temporary file (PRI-14); the memory per export and the exports built at once of EXP-4.5 | Over the memory: as PRF-3.5. Over the count: the export waits its turn and says so |
| PRF-3.7 | Catalogs kept for Delivery (8.5) | Kept per model version and permission fingerprint as Accipiter identifies it, or per person when Accipiter gives none; at most 256 MiB per server [Default], least recently used released first; checked again by its identity at most every 5 minutes [Default] and on `capabilities_changed`. Opening a dashboard makes at most one catalog request, and none when the catalog is held | Released and asked again |

- **PRF-3.8.** The bounds of the browser application, per browser tab, are these. "Computer" and
  "phone" are those of LAY-1.11:

| ID | What | Computer | Phone | Over the bound |
|---|---|---|---|---|
| PRF-3.9 | Results kept in memory | 150 MiB [Default] | 50 MiB [Default] | The result shown least recently is released first; the results of a session that ended are released at once |
| PRF-3.10 | Cells of one pivot block | 20 000 | 20 000 | The block asks fewer rows, to fit |
| PRF-3.11 | Pivot cells kept | 1 200 000 | 400 000 | The blocks shown least recently are released |
| PRF-3.12 | One stream the browser must hold whole before its verdict | 64 MB | 16 MB | The panel shows its table in pages instead and says why (`fallback`) |
| PRF-3.13 | Live maps on one page | 8 [Default] | 8 [Default] | A map out of view is replaced by its last image and its graphics context is released |
| PRF-3.14 | Mounted panels | Those at most two screens away from the view | The same | A panel farther away is unmounted; it keeps its size and, within PRF-3.9, its result |

- **PRF-3.15.** An answer of 2 000 rows or more, or of 256 KiB or more, travels as an Arrow
  stream; a smaller one as JSON. One `ceyx.panel_request` call is one HTTP/2 response that
  carries its answers framed, in the order they complete (CON-32). At most 4 Arrow streams are
  open per `open` at once.
- **PRF-3.16.** The browser application is delivered in parts ("chunks"). The budget of each, as
  the size of its files compressed with Brotli, is this; `size-budget` (CIN-1.4) fails a change
  that goes over. A chunk's size is the sum of the files the browser loads when the chunk starts,
  its scripts and its style sheets, each compressed with Brotli at quality 11; 1 KB is 1 000
  bytes. A font file (`.woff2`, `.woff`, `.ttf`, `.otf`) is never counted: the browser fetches it
  only when a character of its `unicode-range` is drawn. A chunk of the build that neither a row nor
  PRF-3.25 names fails `size-budget`:

| ID | Chunk | Budget |
|---|---|---|
| PRF-3.17 | Entry: frame, home, a dashboard drawn with the own engine | 200 KB |
| PRF-3.18 | ECharts adapter | 160 KB |
| PRF-3.19 | Maps | 260 KB |
| PRF-3.20 | Engine for very many points | 320 KB |
| PRF-3.21 | Editor | 250 KB |
| PRF-3.22 | Pivot table | 90 KB |
| PRF-3.23 | Arrow reader | 60 KB |
| PRF-3.24 | Administration (with one's own activity, NAV-15.10; without the view of folders and the names of its areas, which are in the entry: Home draws the menu of an item, NAV-17.2, and the Shell answers "Not found"); host frame | One chunk each; 100 KB, and [to measure before 0.17.0] |

- **PRF-3.25.** A chunk other than the entry is loaded only when a visible panel or the screen
  the person opened needs it. A test reads the network log of opening Dashboard A and fails when
  a file of PRF-3.18 to PRF-3.24 is asked. The texts of each interface language other than English
  are one chunk, of at most 20 KB, asked when the interface is shown in that language and never
  otherwise. English stays in the entry: it is the language in which the page says that something did not arrive. At the start the language is known from the browser
  (NAV-6.5) before any answer, so its texts are asked beside the first requests, never after them,
  and nothing is drawn in English first. In Preferences and on the switch of Sign-in the texts are
  prepared when a pointer or the focus reaches the choice. When they do not arrive, the language
  stays as it was and the failure is shown as that of a screen whose chunk did not arrive.
- **PRF-3.26.** No task on the main thread of the browser lasts more than 50 ms during a load,
  a filter change or a scroll. Decoding a result that travels as Arrow (PRF-3.15), reducing the
  points of a line (VIS-9.3) and preparing the buffers of a map run in a worker, with buffers
  transferred, never copied. There are at most 4 workers per browser tab.
- **PRF-3.27.** The thresholds of drawing are these [Default; to measure before 0.6.0]. They are
  stated in the capabilities (CON-12):

| ID | What | Threshold |
|---|---|---|
| PRF-3.28 | A chart is drawn as vector up to | 2 000 marks; above, on a canvas (VIS-9.4) |
| PRF-3.29 | A change is shown with motion when the chart moves at most | 1 000 marks; above, a cross-fade (VIS-12.5) |
| PRF-3.30 | A change is shown with motion when the page moves in total at most | 3 000 marks; above, a cross-fade in every chart |

## PRF-4 Timeouts of outbound calls

- **PRF-4.1.** Every call the server makes to a neighbor has a time limit [Default], counted
  through the clock port (ENG-4.2), from the start of the call to the last byte of its answer
  unless its row says otherwise. Only the limit of connecting (PRF-4.2) is the connection timer
  of `hyper`, which ENG-4.2 exempts; it counts within the limit of the call. The limits and
  what an expired one becomes are these:

| ID | Call | Time limit | Ends as |
|---|---|---|---|
| PRF-4.2 | Connecting to any neighbor | 2 s | `unavailable` |
| PRF-4.3 | Accipiter: `/readyz`, capabilities, the catalog, opening a session, news, sending a batch until its answer starts | 5 s | `unavailable`, `CYX_ADM_NEIGHBOR_UNAVAILABLE` |
| PRF-4.4 | Accipiter: collecting one result | The time limit of the lane, read from the person's `accipiter.capabilities`, plus its longest wait in the queue, 10 s until Accipiter publishes it there, plus 5 s | `timeout`, `CYX_ADM_CALL_TIMEOUT` |
| PRF-4.5 | Accipiter: no byte on an open answer | 30 s (below the 60 s of Accipiter LIM-7.3) | `unavailable`, `CYX_ADM_NEIGHBOR_UNAVAILABLE` |
| PRF-4.6 | Storage: a read, a create or a delete | 5 s | `unavailable`, `CYX_STO_UNAVAILABLE` |
| PRF-4.7 | Storage: a list | 10 s | `unavailable`, `CYX_STO_UNAVAILABLE` |
| PRF-4.8 | Accipiter's receipt keys | 5 s | `unavailable`, `CYX_RCT_KEYS_UNAVAILABLE` |
| PRF-4.9 | The identity provider (SGN-2.2) | 5 s | `unavailable`, `CYX_SIGN_PROVIDER_UNAVAILABLE` |
| PRF-4.10 | The relay to a hosted module (CON-22) | 10 s for a whole answer; for a stream, 10 s until it starts, 30 s without a byte and 15 min in all | `timeout`, `CYX_HOST_MODULE_TIMEOUT` |
| PRF-4.11 | One whole `ceyx.panel_request` call, waiting in the queue of PRF-6.15 included | 120 s | Each answer still pending ends as `timeout`, `CYX_ADM_CALL_TIMEOUT`; its request is cancelled in Accipiter |

- **PRF-4.12.** A create in storage whose time limit expired may have succeeded: it is never
  reported as a conflict and is resolved as STO-3 says (the step is read again).
- **PRF-4.13.** No call is made without a limit. A test lists the outbound calls of the HTTP
  client door and fails when one has no row in PRF-4.1, PRF-4.14, PRF-4.15 or PRF-4.16.
- **PRF-4.14.** Sending telemetry to an OTLP destination (ADM-6.8): 5 s; an expired call drops
  what it carried (ADM-6.10).
- **PRF-4.15.** Storage: the token service of a web identity (STO-4.20): 5 s; an expired call
  is a failed attempt (STO-4.19).
- **PRF-4.16.** Storage: each call to the role endpoint of a container or an instance
  (STO-4.21): 2 s; an expired call is a failed attempt (STO-4.19).

## PRF-5 Retries

- **PRF-5.1.** Only the server retries a call to Accipiter: at most 2 times per query, each after
  the `retry_after_seconds` Accipiter stated plus a random 0 to 50 % of it, and only while the
  retries of that query fit in 15 s in total. After that the answer is the error Accipiter gave
  (ERR-3). `ACC_LIM_CONCURRENCY` and `ACC_LIM_RATE` are not retried this way: the query goes
  back to the queue of PRF-6.15.
- **PRF-5.2.** The browser application retries a read by itself at most once, after the
  `retry_after_seconds` of the answer plus a random 0 to 50 % of it; then it shows "Retry". It
  never retries a write by itself, except an edit sent again with its own `key` (CON-5).
- **PRF-5.3.** A storage write is never retried blindly: after a failure or an expired time
  limit the server first reads what is there (PRF-4.12, STO-3).
- **PRF-5.4.** The retries a server makes to a neighbor in the last 10 s are at most 10 % of the requests it
  sent to it in them, and 10 are always allowed, so that one person on a quiet server is served too.
  Beyond that a failed call is not retried: it ends at once with the error it had.
- **PRF-5.5.** Every random delay comes from the randomness port (ENG-4.2). Two retries of one
  layer are never stacked on another: a call the server already retried is not retried again by
  the browser's rule of PRF-5.2 when its error says `retried: true` (CON-13).
- **PRF-5.6.** Screen mode updates after a new publication with a random delay of 0 to 60 s
  [Default] per display, so that displays do not ask at the same instant. An event stream that
  lost its connection reconnects with the random delay of CON-14.
- **PRF-5.7.** A storage read, a page of a list or a delete that failed, expired or was
  answered 5xx or 429 is retried at most 2 times: after 200 ms, then 400 ms, each plus a random
  0 to 50 % of it, within PRF-5.4. A create is never retried by this rule (PRF-5.3).

## PRF-6 Overload and capacity

- **PRF-6.1.** Each server has maximums of the work it holds at once. They are these:

| ID | What | Maximum |
|---|---|---|
| PRF-6.2 | Requests in progress | 2 000 [Default] |
| PRF-6.3 | Open event streams | 10 000 [Default] |

- **PRF-6.4.** A request over a maximum is answered at once with `CYX_ADM_OVERLOADED`
  (`unavailable`), with `retry_after_seconds` of 1 [Default]. It is never queued and never held
  open.
- **PRF-6.5.** Before the maximum of PRF-6.2 is reached, the server refuses new work class by
  class, in this order, each class from the share of the maximum stated
  [Default; to measure before 0.22.0]:

| ID | Order | Class of work | Refused from |
|---|---|---|---|
| PRF-6.6 | 1 | Blocks asked ahead of the view and detail windows | 70 % |
| PRF-6.7 | 2 | "What changed" | 75 % |
| PRF-6.8 | 3 | Search of the members of a filter | 80 % |
| PRF-6.9 | 4 | New exports | 85 % |
| PRF-6.10 | 5 | Requests of public links | 90 % |
| PRF-6.11 | 6 | Panel requests | 100 % |

- **PRF-6.12.** These are never refused for overload and do not count against PRF-6.2: the
  return of a sign-in, the check of a session (`GET /me`), saving an edit, sign-out and the health checks. Until 0.10.0
  the saves are the acts on folders and entries, and `PATCH /me`. The start of a sign-in is refused at the maximum.
- **PRF-6.13.** The readiness check (ADM-6.1) answers "not ready" from 95 % of PRF-6.2 or of
  PRF-6.3, and "ready" again below 90 %.
- **PRF-6.14.** The server publishes as metrics (ADM-6.4): requests in progress, open event
  streams, the length of each person queue as a distribution, the requests refused per class of
  PRF-6.5, and the retries made and refused by PRF-5.4.
- **PRF-6.15.** The server keeps one queue of queries per person, sized from that person's
  `accipiter.capabilities.limits`: at most `concurrent_requests` − 1 queries of the person are
  in Accipiter at once, and no more per sliding 60 s than `requests_per_minute`; the rest wait
  in Ceyx in the order the planner gave them. The server never sends a request it knows
  Accipiter will reject. A request Accipiter still rejects for a limit goes back to the head of
  the queue after the `retry_after_seconds` given.
- **PRF-6.16.** The queries of every public link share one queue, sized the same way from the
  capabilities of the public identity.
- **PRF-6.17.** With several servers, the requests per minute of PRF-6.15 and PRF-6.16 are divided as
  ADM-5.3 says. The queries at once are divided rounding down, never below 1: only with more
  servers than that limit can Accipiter reject one, which then goes back to the queue (PRF-6.15).
- **PRF-6.18.** So that people who open the same dashboard share Accipiter's cache, the server
  opens a session with `reference_time` cut down to the whole minute in UTC [Default: 1 minute;
  0 turns it off]. The "today" and the time zone still come from that session (PRI-12).
- **PRF-6.19.** The server asks Accipiter for news once every 15 s [Default] per server, with
  any live session, and compares the answer with every open session. It never asks per session.

## PRF-7 How speed is tested

- **PRF-7.1.** Speed is tested in three kinds, and no other test measures time:

| ID | Kind | Where and when | What it checks | Blocks |
|---|---|---|---|---|
| PRF-7.2 | Deterministic budgets | Every pull request (`speed-budgets`, CIN-1.4) | Counts that do not depend on the load of the machine: storage requests and Accipiter requests per act; bytes sent; the chunk budgets of PRF-3.16 and the loading rule of PRF-3.25; instructions executed by the planner, the canonical form, the fingerprint and the context calculations, counted as Accipiter ENG-7.3 does, against the committed counts of the last release | The pull request, from the version of each target (PRF-1.2). A count more than 10 % over its committed value fails |
| PRF-7.3 | Absolute budgets | Nightly on the reference machines (`speed-absolute`, CIN-2.1) | Every row of PRF-1.2 against its budget; PRF-3.9, PRF-3.11 and PRF-3.26 from the browser's trace | A release, from the version of each target; a failed night is a red `main` (CIN-3.7) |
| PRF-7.4 | Soak | Nightly for 4 h, and for 24 h before a release (`soak`, CIN-2.1) | Screen mode on Dashboard B, advancing every 10 s and updating every minute: used memory, document nodes, listeners and open connections of the browser stay within 10 % of their values after the first 10 minutes; the server's memory likewise | A release, from 0.7.0 |

- **PRF-7.5.** An image test never measures speed, and a speed test never compares images.
- **PRF-7.6.** A speed test is never retried until it passes (TST-1.3). The committed counts of
  PRF-7.2 change only in a pull request approved by the maintainer.
- **PRF-7.7.** The memory test of the browser scrolls the reference table end to end and makes
  200 cross-filter clicks on Dashboard B; the memory of results stays under PRF-3.9 throughout.
- **PRF-7.8.** A test opens Dashboard A as two people with equal permissions within the same
  minute and requires that Accipiter reports every query of the second as served from its cache
  (PRF-6.18).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_ADM_OVERLOADED` | The server is over a maximum of PRF-6.1, or the class of the request is being refused (PRF-6.5) | `unavailable` | Ceyx has too much work right now. Try again in a moment. | PRF-6.4 |
| `CYX_ADM_CALL_TIMEOUT` | A call to a neighbor, or a whole panel call, took longer than its limit | `timeout` | This took longer than allowed. | PRF-4.1 |
| `CYX_ADM_NEIGHBOR_UNAVAILABLE` | A neighbor could not be reached or stopped answering, and it has no code of its own | `unavailable` | A service Ceyx needs is not available now. | PRF-4.1 |
| `CYX_ADM_CALL_TOO_LARGE` | A request needed more memory than PRF-3.2 allows, or a part of a card has more rows than CON-10.19 allows | `limit` | This request is too large. | PRF-3.2 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Dashboard A opened on the reference computer, cold | Last panel of the first screen verified and drawn within 1.5 s (median of 5) | PRF-1.3 |
| 2 | The same on the phone profile | Within 3 s | PRF-1.4 |
| 3 | 1 000 queries of Dashboard B, results of at most 500 rows | 95th percentile of the server's time at most 50 ms | PRF-1.5 |
| 4 | A filter set on Dashboard B, 100 times | Control and source mark updated within 100 ms (95th percentile) | PRF-1.7 |
| 5 | Scripted scroll of the reference pivot | 95 % of frames within 16.7 ms; none over 50 ms | PRF-1.11, PRF-1.1 |
| 6 | A measurement made on a machine that is not the reference machine | Reported as such; gates nothing | PRF-2.1 |
| 7 | The fixtures generated twice | Identical bytes | PRF-2.6 |
| 8 | A result of 1 000 000 rows relayed | Memory of the server within PRF-3.2 plus its stream buffers | PRF-3.1, PRF-3.2 |
| 9 | A comparison over a result of 10 001 rows | Values shown without the calculated column; `fallback` says why | PRF-3.4 |
| 10 | An Excel export of 200 001 rows | Refused with the limit; CSV and Parquet offered; no file written to disk | PRF-3.5, PRF-3.6 |
| 11 | Three Excel exports at once on one server | Two are built; the third waits and says so | PRF-3.6 |
| 12 | A dashboard opened twice by one person | One catalog request in all | PRF-3.7 |
| 13 | The reference table scrolled end to end, then 200 cross-filter clicks | Memory of results never above the bound | PRF-3.9, PRF-7.7 |
| 14 | A page with 9 maps | 8 live; the one out of view is an image; scrolling to it makes it live and another an image | PRF-3.13 |
| 15 | Dashboard A opened | No file of the ECharts, maps, editor, pivot or administration chunks is asked | PRF-3.25 |
| 16 | A change that makes the entry chunk 201 KB | `size-budget` fails | PRF-3.17 |
| 17 | A result of 1 999 rows and 100 KiB; one of 2 000 rows | JSON; Arrow, decoded in a worker | PRF-3.15, PRF-3.26 |
| 18 | A chart of 2 001 marks | Drawn on a canvas; a change is a cross-fade | PRF-3.28, PRF-3.29 |
| 19 | Accipiter accepts a batch and then sends no byte for 30 s | Each pending answer ends `unavailable`; requests cancelled | PRF-4.5 |
| 20 | Storage does not answer a read for 5 s | `CYX_STO_UNAVAILABLE` | PRF-4.6 |
| 21 | A panel call still waiting at 120 s | Pending answers end `CYX_ADM_CALL_TIMEOUT`; Accipiter requests cancelled | PRF-4.11 |
| 22 | An outbound call added without a time limit | The test of the HTTP client door fails | PRF-4.13 |
| 23 | Accipiter answers `unavailable` with 2 s, three times | Two retries, each after 2 to 3 s; then the error | PRF-5.1 |
| 24 | A read fails twice in the browser | One automatic retry; then "Retry" | PRF-5.2 |
| 25 | Half of the calls to Accipiter fail for 10 s: 200 requests; 20 requests; one alone | At most 20 retries; at most 10; the one is retried; the rest fail at once | PRF-5.4 |
| 26 | Ten displays in screen mode receive "new data", with a fixed seed | Ten different delays between 0 and 60 s | PRF-5.6 |
| 27 | Request 2 001 in progress on one server | `CYX_ADM_OVERLOADED` at once, `retry_after_seconds` 1 | PRF-6.2, PRF-6.4 |
| 28 | Load at 86 % of the maximum: a new export; a panel request | Export refused; panel request served | PRF-6.5 |
| 29 | Load at 100 %: a save of an edit; a session check | Both served | PRF-6.12 |
| 30 | Load at 95 % | Readiness answers "not ready" | PRF-6.13 |
| 31 | A tab that plans 50 queries; the person's limit is 8 simultaneous | Never more than 7 in Accipiter at once; none rejected; all answered | PRF-6.15 |
| 32 | The same with 120 requests per minute already used | The queries wait; none is sent that Accipiter would reject | PRF-6.15 |
| 33 | Two people with equal permissions open Dashboard A in the same minute | Every query of the second is served from Accipiter's cache | PRF-6.18, PRF-7.8 |
| 34 | 500 open sessions on one server for one minute | 4 news requests, not 2 000 | PRF-6.19 |
| 35 | A count of instructions 11 % above its committed value | `speed-budgets` fails | PRF-7.2 |
| 36 | Screen mode for 4 h | Memory, nodes, listeners and connections within 10 % of their values at minute 10 | PRF-7.4 |
| 37 | The test implementation of Accipiter takes 1.999 ms; 2.001 ms | Passes; `speed-absolute` fails | PRF-2.12 |
| 38 | A page opened in Spanish; one in English | The texts in Spanish asked beside the first requests, and no word in English drawn; no file of another language asked | PRF-3.25 |

## To verify

- Whether `reference_time` is part of the key of Accipiter's cache, so that PRF-6.18 has the
  effect PRF-7.8 tests. Checked against Accipiter 0.8.0 before Ceyx 0.5.0 starts.
- The cost per row of the fingerprint (PRF-1.6): estimated at 25 to 45 µs per row and core, not
  measured on the reference machine; 50 µs, or 25 s per 1 000 000 rows with 2 workers, on another
  one. Measured before 0.5.0 closes.
- Whether the members of a batch count one by one against `concurrent_requests` (RDM-5.20); the
  rule of PRF-6.15 assumes they do.
