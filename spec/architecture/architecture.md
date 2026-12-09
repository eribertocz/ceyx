# 8. Architecture

## 8.1 The three pieces
| Piece | What it does | What it never does |
|---|---|---|
| **Browser application** | Draws everything: home, dashboards, charts, pivot tables, maps, editor. Shows receipts. Asks the server for exports | Holds an access token or a session ticket; talks to anything but the Ceyx server; keeps results after the window closes |
| **Ceyx server** | Signs people in; holds their tokens and session tickets; plans queries from dashboard definitions; relays queries, results and receipts between the browser and Accipiter; verifies receipts; builds and streams exports (CSV, Excel, Parquet) without storing them; stores what STO-2 lists (definitions, views, permissions, public links, map resources, the activity log); relays the requests of hosted pieces to their own module (11.7); serves the browser application | Stores results; computes numbers beyond PRI-2; talks to Menura or to any data store; reads another module's data for itself |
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
- Between the browser and the Ceyx server there is a session cookie, as RFC 10017 section 6.1.3.2
  asks: `Secure`, `HttpOnly`, `SameSite=Strict`, path `/`, no `Domain` attribute, a name with the
  `__Host-Http-` prefix. It carries only a random session identifier; tokens stay in the server.
- Protection against cross-site requests (RFC 10017 section 6.1.3.3, a MUST): besides
  `SameSite=Strict`, every request that changes something or reads data carries a custom header,
  so the browser must send a preflight that the server never allows for another origin, and the
  server refuses a request whose `Origin` or `Sec-Fetch-Site` shows another site.
- Accipiter's "no cookies" rule is about Accipiter; this cookie never reaches Accipiter.
- Accipiter session tickets stay in the server too. The browser knows only an identifier of its
  open dashboard.
- Results pass through the server as a stream: never stored, never logged, and the server's
  memory does not grow with the size of a result.
- Every request to Accipiter leaves from the Ceyx server, so Accipiter sees one network origin.
  The server renews tokens before they expire and never sends one it knows has expired, so that
  Accipiter's brake on invalid tokens (IDN-11.7) is never triggered by Ceyx itself.
- Each person's requests carry that person's own token: Accipiter's limits, lanes and audit log
  keep working per person.

## 8.3 Decision: the server plans, the browser draws
- The browser never sends a Menura query. It sends a `ceyx.panel_request`: dashboard, version,
  panels and view state (CON-9). While editing, the version is the person's draft.
- The planner turns it into Menura queries (values, totals, levels). Planning is a pure
  function: the same definition, filters and catalog give byte-identical queries, so it can be
  tested case by case.
- Identical queries of one dashboard are sent once. The queries of one call go to Accipiter as
  one batch within the dashboard's session, and as several when they exceed the size of a batch
  (CON-9.3).
- When the person leaves the dashboard or changes a filter, the server cancels in Accipiter the
  requests nobody is waiting for.
- For the public, the server accepts only charts and filter values of the pinned version.

## 8.4 Receipts
- The server delivers a result to the browser only with its receipt, after verifying the
  receipt's signature against Accipiter's published keys. For a stream the receipt arrives when
  the stream ends: the rows pass as they come, the last part carries the receipt and the verdict,
  and the browser draws nothing from a stream before a verdict "verified" (RCT-2.3, CON-10.2).
- The browser shows the receipt and lets the person download it; anyone can verify it outside
  Ceyx against Accipiter's public keys.
- The server also recomputes the fingerprint of every result as it passes, and no result
  whose fingerprint differs from its receipt is ever shown (RCT-2.3).

## 8.5 Server modules
| Module | One responsibility |
|---|---|
| Sign-in | OpenID Connect with authorization code and PKCE; Ceyx sessions; token renewal |
| Roles | Groups to roles; folder permissions |
| Library | Folders, dashboard definitions, drafts, published versions, history, trash bin, search |
| Edits | Applies an edit to a draft, all or none, and gives its inverse; the check report and the change summary (CON-5 to CON-7) |
| Delivery | Removes from a definition what is not in the person's catalog before it leaves (2.4) |
| Public links | Links, passwords, expiry, the public identity, limits of use |
| Planner | Dashboard definition and chart request into Menura queries |
| Accipiter client | The only module that talks to Accipiter: capabilities, sessions, batch, query, values, catalog, receipts, jobs, cancellation |
| Receipt check | Verifies receipt signatures and recomputes result fingerprints (RCT-2) |
| Context calculations | Difference, percentage difference and rank (PRI-2), in exact decimal arithmetic, for the screen and for exports alike; each value leaves marked "calculated in Ceyx" with its formula |
| Export | Runs the plan of what is shown again in the same Accipiter session and streams it as CSV, Excel or Parquet, with its receipt; never stores it |
| Map resources | Base map and region boundaries |
| Activity log | What happened in Ceyx |
| Events | Tells open browsers and programs that something changed, never a value (CON-14) |
| Host | Manifests of other modules' pieces, the relay of their requests, the signed statement of who is using them (11.7) |
| Configuration | Reads and checks the configuration; `ceyx check` and the other commands (19) |
| Storage | The only module that reads and writes storage |
| Clock and randomness | The only source of time and random values for the server's own records |
| Web door | HTTP for the browser; serves the browser application; security headers; health checks |
| Program door | HTTP for programs acting for a person (an assistant, a company's own tools): bearer token of the person, the same roles, permissions, Delivery and limits as the browser; capabilities, check, edit operations, import as draft. It never publishes, shares or creates links (D-9) |

## 8.6 Browser modules
| Module | One responsibility |
|---|---|
| Shell | Navigation, home, search, language, light and dark mode; a reserved side panel for a later assistant |
| Server client | The only module that talks to the Ceyx server |
| Dashboard | Opens a dashboard, asks for its visible charts, keeps it coherent |
| Filters | Filter bar, dependent filters, cross-filter, filter state in the address |
| Chart format | The Ceyx chart format and its validation |
| Design layer | Colors, typography, number format, labels, animation, accessibility |
| Engines | Own engine on D3; ECharts adapter; both behind one interface |
| Pivot table | The pivot table and drill |
| Maps | MapLibre, base map, regions |
| Receipt | Shows and downloads receipts |
| Export | Asks the server for the export of what is shown and downloads it |
| Editor | Catalog search, layout, chart building, draft and publish |
| Administration | Folders, permissions, public links, activity log |
| Host frame | Mounts a piece of another module in a sandboxed frame; passes it tokens of design, messages and relayed requests (11.7) |

## 8.7 Dependencies point one way
- Browser: Shell → Dashboard, Editor, Administration, Host frame → Filters, Pivot table, Maps,
  Receipt, Export → Chart format, Design layer → Engines. Only the Server client
  talks to the server. No module reaches back up. A test checks it.
- Server: Web door, Program door → Sign-in, Roles, Library, Edits, Delivery, Public links,
  Planner, Receipt check, Context calculations, Export, Events, Host, Activity log →
  Accipiter client, Storage, Configuration, Clock and randomness. Only the Accipiter client knows Accipiter;
  only Storage knows the storage. A test checks it.

## 8.8 Rules for the whole
- The browser loads nothing from another origin; a strict content security policy forbids inline
  scripts and third-party origins (6.3, PRI-16).
- The browser may keep the application's own files for a fast start; it never keeps results.
- The server's clock is used only for Ceyx's own records (activity log, expiry of links and
  sessions). The "today" of data always comes from the Accipiter session (PRI-12).
- Logs, traces and metrics follow OpenTelemetry and never contain tokens, tickets, passwords or
  result values (PRI-15).

## 8.9 Several servers
- A Ceyx server keeps in memory nothing another copy needs: everything shared lives in storage.
  Several copies can run behind a load balancer, and any copy serves any request.
- Every stored document is written once and never changed: a save writes a new version with a
  "create only if absent" write. If two authors save the same version, the second write fails and
  that author receives the edit conflict notice. This works the same on object storage (the conditional
  header "only if absent" of S3) and on a local folder (creating a file that must not exist).
- A local folder serves one server; several servers use object storage.
- Limits of use are counted per copy, each copy allowing its share of the limit (ADM-5.3).

## 8.10 Where the rest is decided
- Languages and libraries: chapter 9.
- The form of every document: chapter 11.
- Search and lists over object storage without a database: chapter 13.
- The program door, its token and its limits: chapters 11 and 12.

## Verification
- RFC 10017 (Best Current Practice 212, August 2026): full text read 2026-12-08; section 6.1
  (Backend for Frontend) applied above.
- Storage without a database: the chapter "Storage" defines a measurement in CI (several servers
  saving and reading at once against object storage) that must pass before Storage closes.
