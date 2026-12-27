# 8. Architecture

The pieces of Ceyx, their modules and the direction of their dependencies. This chapter
describes; what it requires is enforced by the rules that name it (CNV-1.4): the modules and
their order by ENG-1 and ENG-2, the cookies and headers by ADM-8 and 11.8, the bounds of
memory by PRF-3.

## 8.1 The three pieces
| Piece | What it does | What it never does |
|---|---|---|
| **Browser application** | Draws everything: home, dashboards, charts, pivot tables, maps, editor. Shows receipts. Asks the server for exports | Holds an access token or a session ticket; talks to anything but the Ceyx server; keeps results after the window closes; computes a value "calculated in Ceyx" (8.5) |
| **Ceyx server** | Signs people in; holds their tokens and session tickets; plans queries from dashboard definitions; relays queries, results and receipts between the browser and Accipiter; verifies receipts; builds exports without storing them (CSV and Parquet as a stream, Excel in memory under the bound of PRF-3.6); stores what STO-2 lists; relays the requests of hosted pieces to their own module (11.7); serves the browser application | Stores results, not even in a temporary file (PRI-14); computes numbers beyond PRI-2; talks to Menura or to any data store; reads another module's data for itself |
| **Storage** | Keeps what the server stores: S3-compatible object storage or a local folder | Holds business data |

## 8.2 Decision: the server stands between the browser and Accipiter
Ceyx uses the "backend for frontend" pattern of RFC 10017 (OAuth 2.0 for Browser-Based
Applications): the Ceyx server is the OAuth client; access tokens never reach the browser.

Reasons:
1. Security: a malicious script in the page finds no token to steal.
2. Public links: the token of the public identity can never be given to an anonymous browser,
   because with it anyone could query Accipiter directly. The server stands in between and allows
   only the queries of the pinned dashboard.
3. One path for everything: the same planning and the same checks for people and for the public.
4. The browser talks to one origin only, so Accipiter needs no `allowed_origins` entry for Ceyx.

Consequences:
- The Ceyx server is a confidential OAuth client and uses the authorization code grant with PKCE
  (RFC 10017, section 6.1).
- Ceyx sets exactly three cookies, listed with their attributes in ADM-8.5:
  1. the session cookie, as RFC 10017 section 6.1.3.2 asks: `Secure`, `HttpOnly`,
     `SameSite=Strict`, path `/`, no `Domain` attribute, a name with the `__Host-Http-` prefix.
     It carries only a random session identifier; tokens stay in the server. It is never
     `SameSite=Lax`;
  2. the sign-in attempt cookie, which binds an attempt to the browser that started it
     (SGN-3.2);
  3. the cookie of a public link's password (CON-18.9).
- Because the session cookie is `Strict`, the return from the identity provider answers with a
  page of Ceyx's own, not with a redirect, so that the first request that carries the cookie
  comes from Ceyx's own site (SGN-3).
- Protection against cross-site requests (RFC 10017 section 6.1.3.3, a MUST): besides
  `SameSite=Strict`, every request carries a custom header, `Ceyx-Request` (CON-29.1), so the
  browser must send a preflight that the server never allows for another origin; and the server
  refuses a request whose `Origin` or `Sec-Fetch-Site` shows another site. The same header says
  whether the request was caused by an act of the person, which is what counts as "use" for the
  idle time (SGN-4.8).
- The routes exempt from that header are a closed list in CON-29.2, each with the check that
  replaces it. They are of five kinds only: the start and the return of sign-in (the attempt
  cookie and `state`); back-channel sign-out (the logout token, and never a cookie); health
  checks, the key set and the resource metadata (public and read-only); the static files of the
  application (no session); and the files of a hosted piece, fetched under a one-use address
  (CON-20.11). Every other route without the header is refused, and a test goes through every
  route. Events are read with a streaming `fetch`, which can carry the header; exports and
  images are fetched with the header or through a one-use download address (CON-34.2).
- Accipiter's "no cookies" rule is about Accipiter; no cookie of Ceyx ever reaches Accipiter.
- Accipiter session tickets stay in the server too. The browser knows only the identifier of its
  open dashboard (`open`), which is random and valid only for the caller that created it
  (CON-9.1).
- Results pass through the server as a stream: never stored, never logged. The server's memory
  does not grow with the size of a result. It holds a result whole in two cases only, both
  bounded by PRF-3: a result of at most 10 000 rows on which it makes calculated columns or
  pairings (PRF-3.4), and an Excel file being built (PRF-3.6).
- Every request to Accipiter leaves from the Ceyx server, so Accipiter sees one network origin.
  The server renews tokens before they expire and never sends one it knows has expired. Because
  one network origin shares Accipiter's brake on invalid tokens (Accipiter IDN-11.7), Ceyx checks
  a token locally before it presents it, counts the `invalid_token` answers it receives and stops
  presenting new tokens well below the brake (SGN-5.2, SGN-5.7). The brake can still be reached, for
  example when the provider issues tokens with a wrong audience; Ceyx then says the whole
  installation is not available and honours the wait Accipiter states.
- Each person's requests carry that person's own token: Accipiter's limits, lanes and audit log
  keep working per person.

## 8.3 Decision: the server plans, the browser draws
- The browser never sends a Menura query. It sends a `ceyx.panel_request`: dashboard, version,
  panels and view state (CON-9). While editing, the version is the person's draft.
- The planner turns it into Menura queries (values, totals, levels). Planning is a pure
  function: the same definition, view state, catalog, reference time and time zone give
  byte-identical queries, so it can be tested case by case.
- Identical queries of one call are sent once. Sharing between people happens in Accipiter's
  cache: to make it possible, Ceyx opens sessions with a `reference_time` cut down to the whole
  minute (PRF-6.18).
- The server keeps a queue of queries per person, sized from the limits Accipiter states for
  that person in its capabilities, and never sends a request it knows Accipiter will reject
  (PRF-6.15). The queries go to Accipiter as batches within the dashboard's session, as many as
  the queue and the size of a batch allow (CON-9.3). Public links share one queue (PRF-6.16).
- When the person leaves the dashboard or changes a filter, the server cancels in Accipiter the
  requests nobody is waiting for (CON-9.5).
- For the public, the server accepts only the panels of the pinned version and the state
  CON-8.8 allows.
- Accipiter pushes nothing. Each server asks it for news once every 15 seconds for all its open
  sessions (PRF-6.19); that is the only source of the "new data" notice (CON-14, DSH-7.5).

## 8.4 Receipts
- The server delivers a result to the browser only with its receipt, after verifying the
  receipt's signature against Accipiter's published keys.
- An answer of Accipiter in JSON carries its receipt. An Arrow stream does not: when the stream
  has ended with its end marker, the server obtains the receipt with a second call
  (Accipiter API-4.2), and a result whose receipt does not exist is invalid (Accipiter API-4.4).
  A stream without its end marker is invalid too.
- For a stream, the rows pass to the browser as they come; the last part carries the receipt and
  the verdict; and the browser draws nothing from a stream before a verdict "verified"
  (RCT-2.3, CON-10.2). How much the browser may hold while it waits is bounded (PRF-3.12).
- The server also recomputes the fingerprint of every result as it passes, on a bounded pool of
  threads (PRF-3.3), and no result whose fingerprint differs from its receipt is ever shown
  (RCT-2.3).
- An exported file is handed to the person only after the verdict: the browser's Export module
  receives it, waits for the verdict and then gives it over; in an archive the receipt is the
  last member (EXP-6).
- The browser shows the receipt and lets the person download it; anyone can verify it outside
  Ceyx against Accipiter's public keys.

## 8.5 Server modules
The number is the place of the module in the order of 8.7.

| # | Module | One responsibility |
|---|---|---|
| 1 | Contracts | The types generated from the contract schemas, their strict reading and canonical writing, and the error registry (CON-1, ERR-1) |
| 2 | Clock and randomness | The only source of wall time, monotonic time, waiting and random bytes for Ceyx's own code (ENG-4.2) |
| 3 | Configuration | Reads and checks the configuration. Nothing else |
| 4 | Telemetry | The door of logs, traces and metrics (OpenTelemetry) |
| 5 | Text | The door of Unicode: NFC check, folding and collation (CNV-4) |
| 6 | Dates | The door of calendar arithmetic and time zones |
| 7 | Crypto | The door of the one cryptographic library: signatures, hashes, key derivation, encryption of sessions |
| 8 | Arrow | The door of the Arrow library: reading results |
| 9 | Images | Images and typefaces of the brand: the door of image decoding and writing again (CON-3.3) and of reading a company typeface (DSG-4.11) |
| 10 | Archive | The door of ZIP: written and read under Ceyx's own limits (EXP-7) |
| 11 | HTTP client | The door of every outbound HTTP call, with the time limits of PRF-4 |
| 12 | HTTP server | The door of inbound HTTP: routing, security headers, compression of answers |
| 13 | Storage | The only module that reads and writes storage: the S3 client and the local folder (STO-1) |
| 14 | Accipiter client | The only module that talks to Accipiter: capabilities, sessions, news, batch, query, values, catalog, receipts, jobs, cancellation |
| 15 | Index | Follows the feeds and keeps in memory what every server must know: entries, grants, links, sessions ended; search (STO-5) |
| 16 | Activity log | What happened in Ceyx (CON-15, STO-8) |
| 17 | Roles | Groups to roles; folder permissions |
| 18 | Sign-in | OpenID Connect with authorization code and PKCE; Ceyx sessions; token renewal; program tokens |
| 19 | Limits | Limits of use, the queue of queries per person, the maximums and the refusal order under overload (ADM-5, PRF-6) |
| 20 | Delivery | Removes what is not in the person's catalog from every document that leaves and that derives from a definition: definitions, edit answers and inverses, change summaries, conflicts, check reports, history, proposals, events and import reports (2.4). Keeps the catalogs it needs for that, within PRF-3.7 |
| 21 | Events | Tells open browsers and programs that something changed, never a value. It derives every event from the feeds and from what it reads below; no module calls it to emit (CON-14) |
| 22 | Library | Folders, dashboard definitions, drafts, published versions, history, trash bin |
| 23 | Map resources | Base map and region boundaries |
| 24 | Planner | Dashboard definition and panel request into Menura queries; a pure function |
| 25 | Receipt check | Verifies receipt signatures and recomputes result fingerprints (RCT-2) |
| 26 | Context calculations | The four calculations of PRI-2 (difference, percentage difference, percentage of one over another, rank over a complete set), in exact decimal arithmetic (ENG-4.5), for the screen and for exports alike; each value leaves marked "calculated in Ceyx" with its formula. The browser never computes them (CON-10.6) |
| 27 | Public links | Links, passwords, expiry, the public identity |
| 28 | Edits | Applies an edit to a draft, all or none, and gives its inverse; the check report and the change summary (CON-5 to CON-7) |
| 29 | Viewing | Serves a panel request: plans it, queues it, sends it, checks each receipt, adds the context calculations and frames the answers (CON-9, CON-10) |
| 30 | Export | Runs the plan of what is shown again in the same Accipiter session and delivers it as CSV, Excel or Parquet, with its receipt; never stores it. The door of the Excel and Parquet libraries |
| 31 | Host | Manifests of other modules' pieces, the relay of their requests, the signed statement of who is using them (11.7) |
| 32 | Maintenance | Cleaning, snapshots of the index and the other work one server does at a time (STO-7, STO-9) |
| 33 | Web door | The routes for the browser; serves the browser application; health checks |
| 34 | Program door | The routes for programs acting for a person: bearer token of the person, the same roles, permissions, Delivery and limits as the browser; capabilities, check, edit operations, import as draft. It never publishes, shares or creates links |
| 35 | Commands | `ceyx check` and the other commands of the administrator (ADM-7), backup and restore included |

## 8.6 Browser modules
The number is the place of the module in the order of 8.7.

| # | Module | One responsibility |
|---|---|---|
| 1 | Contracts | The types generated from the contract schemas and their canonical form |
| 2 | State | The pure logic: view state, the state of an open dashboard, edit operations, what to ask |
| 3 | Texts | The catalog of texts per language and its message format (ENG-3.17) |
| 4 | Design layer | Design tokens, typography, number and date format, labels, motion (`design/`) |
| 5 | Server client | The only module that talks to the Ceyx server |
| 6 | Chart format | The Ceyx chart format and its validation |
| 7 | Background work | Runs decoding of results, reduction of lines and map buffers in workers (PRF-3.26) |
| 8 | Base components | The door `ui/` of the base components; the door `icons/` |
| 9 | Engines | Own engine on D3; ECharts adapter; both behind one interface |
| 10 | Receipt | Shows and downloads receipts |
| 11 | Export | Asks the server for the export of what is shown and hands the file over after its verdict |
| 12 | Filters | Filter bar, dependent filters, cross-filter |
| 13 | Pivot table | The pivot table and drill |
| 14 | Maps | The door `maps/`: MapLibre, base map, regions, very many points |
| 15 | Grid | The door `grid/`: placing and sizing panels |
| 16 | Dashboard | Opens a dashboard, asks for its visible panels, keeps it coherent |
| 17 | Editor | Catalog search, layout, panel building, draft and publish |
| 18 | Administration | Folders, permissions, public links, activity log |
| 19 | Host frame | Mounts a piece of another module in a sandboxed frame; passes it design tokens, messages and relayed requests (11.7) |
| 20 | Router | The door `router/`: the address and the History API |
| 21 | Shell | Navigation, home, search, language, themes; a reserved side panel for a later assistant |

## 8.7 Dependencies point one way
- The numbers of 8.5 and of 8.6 are a total order. A module may use only modules with a lower
  number. Nothing reaches up, and so there is no cycle. A test reads the dependency graph of the
  server and of the browser application and fails on any other arrow (ENG-2.1).
- Three more limits hold inside that order. On the server: the three doors (Web door, Program
  door, Commands) never use each other; only the Accipiter client knows Accipiter; only Storage
  knows the storage. In the browser: only the Server client talks to the server.
- In the browser the direction is therefore: Shell → Dashboard, Editor, Administration, Host
  frame → Filters, Pivot table, Maps, Grid, Receipt, Export → Engines → Chart format, Design
  layer → Server client, Texts, State, Contracts.
- A new module enters with its number, through a specification pull request.
- The executable `ceyx` is not a module. Its crate, `ceyx`, is the composition root: its
  `main` reads the configuration, builds every module with its real ports (the real random source
  of Crypto included, ENG-4.2) and starts the door the command asks for. It may use every module,
  the three doors included, holds no other logic, and no module uses it.

## 8.8 Rules for the whole
- The browser loads nothing from another origin. The exact content security policy is ADM-8.4:
  it forbids inline scripts and third-party origins (PRI-16).
- The browser may keep the application's own files for a fast start; it never keeps results.
- The server's clock is used only for Ceyx's own records (activity log, expiry of links and
  sessions). The "today" of data always comes from the Accipiter session (PRI-12).
- Logs, traces and metrics follow OpenTelemetry and never contain tokens, tickets, passwords or
  result values (PRI-15).

## 8.9 Several servers
- A Ceyx server keeps in memory nothing another copy needs: everything shared lives in storage.
  Several copies can run behind a load balancer, and any copy serves any request. What a server
  keeps in memory is a cache, and each cache has a rule that says when it is read again:
  - the index: it follows every feed, and a server that cannot follow them answers
    `unavailable` instead of an old answer (STO-5, STO-5.10);
  - sessions and their tokens: read again from storage before a session is refused as unknown
    or renewed (STO-7, SGN-4);
  - an open dashboard (`open`): a server that does not know one reads its session from storage
    before it answers; cancelling a single ask is valid only on the connection that carries the
    call (CON-9);
  - a draft: valid only while its last step is the last one in storage; the `key` of an edit is
    kept in the edit's step, so a retry that reaches another server gets the first answer
    (STO-6, CON-5);
  - catalogs: PRF-3.7.
- Events reach the people connected to another server through the feeds; the cursor of a stream
  names positions in the feeds, so it means the same on every server (CON-14).
- Every stored document is written once and never changed: a save writes a new version with a
  "create only if absent" write. If two authors save the same version, the second write fails and
  that author receives the edit conflict notice. This works the same on object storage (the
  conditional header "only if absent" of S3) and on a local folder (STO-1).
- From 1.0.0, during an upgrade servers of two versions run together (RDM-8.15): each version publishes the files of
  its browser application to storage, so any server serves any of them, and a server writes the
  oldest contract version that every live server reads (STO-2, ADM-4.4).
- A local folder serves one server; several servers use object storage.
- Limits of use are counted per copy, each copy allowing its share of the limit (ADM-5.3).

## 8.10 Where the rest is decided
- Languages and libraries: chapter 9.
- The form of every document: chapter 11; the HTTP routes of the two doors: 11.8 (CON-26).
- Search and lists over object storage without a database: chapter 13.
- The program door, its token and its limits: chapters 11 and 12.
- Speed, memory, time limits, retries and overload: chapter 26.

## Verification
- RFC 10017 (Best Current Practice 212, August 2026): full text read 2026-12-08; section 6.1
  (Backend for Frontend) applied above.
- Accipiter API-4.2 and Accipiter API-4.4 (the receipt of an Arrow stream by a second call),
  Accipiter IDN-11.7 (the brake per network origin) and Accipiter SES-3.5 (`reference_time` of
  a session): read in Accipiter's specification on 2026-12-09.
- Storage without a database: STO-12 defines a measurement in CI (several servers saving and
  reading at once against object storage, with injected latency) that must pass before 0.1.0
  closes.
