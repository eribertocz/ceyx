# 19. Administration and operation

What the administrator does in Ceyx and how an installation is configured, watched and kept.
It builds on ROL, 6.5, 6.6, SC-12, CON-15 to CON-19, SGN, STO and PRF.

## ADM-1 Principles

- **ADM-1.1.** The administrator manages Ceyx, not data: no act here shows a figure the
  administrator's own permissions in Accipiter do not give (PRI-7). Definitions reach the
  administrator through Delivery like anyone else (ROL-4).
- **ADM-1.2.** Every act of an administrator is an activity record (CON-15), refused acts included.
- **ADM-1.3.** See before doing: an act that changes who can see something shows its effect
  first (CON-17.4).
- **ADM-1.4.** Two places, never mixed. What defines the installation (issuers, groups and
  roles, storage, keys, limits, the company brand, modules) is the configuration, changed by
  whoever operates the server. What is managed day to day (folders, links, people, resources)
  is done in the Administration screen.
- **ADM-1.5.** Ceyx does not start with a configuration it cannot honor, and says exactly
  what is wrong and where. It never starts "degraded" in silence.

## ADM-2 Configuration

- **ADM-2.1.** One file, with a published schema, validated at start; unknown keys are an
  error (`CYX_ADM_CONFIG_INVALID`). Secrets are never in it: each is a path to a file or the
  name of an environment variable (SGN-2.1); one that cannot be read is
  `CYX_ADM_SECRET_UNREADABLE`. Every key, with its default and its bounds, is in CFG.
- **ADM-2.2.** It holds: the address of this Ceyx and the proxies it trusts (ADM-8.3); the issuer of
  people and, if used, of the public identity (SGN-2); groups, roles and shareable groups (ROL-1);
  Accipiter's address, resource identifier and version (ADM-4.1); storage: a folder, or an endpoint with
  its region, addressing and source of credentials (STO-4.7), and who cleans (STO-9.9); keys (SGN-11);
  limits of use (ADM-5.1); languages; the company brand (ADM-10); the hosts a link or a button of a
  dashboard may point to (CON-3.3) [Default: none]; the modules mounted (CON-20.4); the program door on
  or off [Default: off]; where logs, traces and metrics go.
- **ADM-2.3.** `ceyx check` validates a configuration without starting. It prints one line per
  check and the detail only of what fails. It makes these checks, each from the version named:

| Check | From |
|---|---|
| The file against its schema; each secret readable | 0.1.0 |
| Storage: the proof of STO-4.2, the clock (STO-4.5), the layout (STO-11.2), the folder (STO-4.10) | 0.1.0 |
| The issuer reachable and its discovery valid (SGN-2.2); the company brand (ADM-10) | 0.2.0 |
| Accipiter reachable (its `/readyz`, Accipiter API-9.2) and the configured version inside the compatibility matrix | 0.5.0 |
| The public identity obtains a token; the limits of the public links fit its lane (CON-18.12) | 0.16.0 |
| Each module manifest and its hashes (CON-20.4) | 0.17.0 |

  Its steps (ADM-7.6) are, in this order: `configuration` (the file against its schema),
  `secrets`, `storage.folder` (STO-4.10, a local folder only), `storage.proof` (STO-4.2),
  `storage.clock` (STO-4.5, object storage only) and `storage.layout` (STO-11.2). Each step
  needs the steps before it, except that `storage.proof` does not need `storage.folder` on
  object storage, where that step does not apply. The checks of later versions are steps
  after these, named by the version that brings them. Those of 0.2.0 are `identity.discovery` (SGN-2.2,
  SGN-2.12) and then `brand` (ADM-10.2, ADM-10.5), each needing only `configuration`. Neither
  applies, and so prints nothing (ADM-7.6), when the file lacks its part: `identity.issuer`
  for `identity.discovery`, the table `brand` for `brand`. A failure of `identity.discovery`
  has the place `/identity/issuer`, or `/identity/client_key` for the key of SGN-2.12. Every
  failure of the provider (no answer, an answer that is not 200, a body over 1 MiB, a document
  that fails SGN-2.2) is `CYX_SIGN_PROVIDER_UNAVAILABLE` at `/identity/issuer`. The algorithms
  SGN-2.12 accepts are written in the provider's order, each name once; none when the document
  lists no algorithm. When `secrets` failed, the step compares only the method of SGN-2.12, not
  the algorithm of the key. `brand` reads the files of the logo and of the typeface and reports
  every problem, each at the pointer of the key that names its file, an item of
  `brand.typeface` at `/brand/typeface/<index>` (from 0). A file that is missing or cannot be
  read is `CYX_ADM_BRAND_LOGO` for a logo and `CYX_DSG_TYPEFACE_REFUSED` for a typeface file.
  The brand color is checked by the step `configuration` (ADM-2.5), never here. Those of 0.5.0 are
  `accipiter.version` and then `accipiter.ready`, each needing only `configuration`.
  `accipiter.version` applies when the file writes that key: a version outside the matrix (CIN-5.1)
  is `CYX_ADM_ACCIPITER_UNSUPPORTED` at `/accipiter/version`, accepting the lowest and the highest
  version tested. `accipiter.ready` passes when `/readyz` of `accipiter.address` answers 200; no
  answer, or any other, is `CYX_ADM_NEIGHBOR_UNAVAILABLE` at `/accipiter/address`. With `--print`, the effective
  configuration (CFG-1.6) follows the last line when the step `configuration` passed.

- **ADM-2.4.** A change of configuration takes effect on restart; several servers are restarted one by
  one without stopping the service (8.9). Servers alive with different configurations (the hash of
  STO-7.5) are found through their signs of life (STO-7.5) and shown in Health within 2 minutes.
- **ADM-2.5.** The brand color is checked when the configuration is read, by the tests of
  DSG-2.5. A color that fails is refused with `CYX_DSG_BRAND_REFUSED`: one finding at
  `/brand/color` that names the first test that failed, written as DSG-2.5 writes it, and the
  nearest color that passes as `#rrggbb`, or none.

## ADM-3 The Administration screen

- **ADM-3.1.** The areas an administrator sees are in their capabilities like everything
  else (CON-12); a person who is not an administrator receives none of them, and an
  administration act they ask is refused with `CYX_ADM_NOT_ADMINISTRATOR` and recorded.
- **ADM-3.2.** Installing a resource validates it first (format, size, licence credit present for a base
  map; `CYX_ADM_RESOURCE_INVALID` otherwise) and shows what will change: which dashboards use the
  boundary set being replaced and how many of their values will no longer match (MAP-4.3).
- **ADM-3.3.** Removing a resource in use is refused with `CYX_ADM_RESOURCE_IN_USE` and the list of
  dashboards that use it, or done with those panels marked as broken, as the administrator chooses after
  seeing the list. The list holds only dashboards the administrator may see, with the count of the
  others (STO-3.14 decides a removal that crosses a publication).
- **ADM-3.4.** The Administration screen has these areas, each from the version named; a part that says its own version enters then:

| ID | Area | What the administrator does | From |
|---|---|---|---|
| ADM-3.5 | Folders | Create, rename, move, delete; grants to groups, with "see before doing" (CON-17) | 0.3.0 |
| ADM-3.6 | Public links | Create after seeing the dashboard as the public; set expiry, password, export, what may be moved; renew; move to a newer version; revoke; list with dashboard, creator, expiry, day of last use (ROL-6, CON-18) | 0.16.0 |
| ADM-3.7 | People | List with role, groups used, last sign-in; see and end sessions (SGN-4.6); personal folders unused for 90 days [Default] and reassign them (ROL-8); forget a person (CON-19.3) | 0.3.0 |
| ADM-3.8 | Library | List every entry: dashboards and library panels, never data; the Trash bin of everyone; reassign. From 0.5.0, their definitions after Delivery. From 0.10.0, the dashboards with broken references the administrator may see (SC-13) | 0.3.0 |
| ADM-3.9 | Resources | Install, replace and remove: base map and boundary sets (MAP-3, MAP-4); from 0.15.0, patterns of the company (10.8) | 0.14.0 |
| ADM-3.10 | Modules | The pieces mounted, their versions and permissions; which groups hold each permission (CON-21) | 0.17.0 |
| ADM-3.11 | Activity | Read and filter the activity log; verify its chains; download a range (CON-15) | 0.3.0 |
| ADM-3.12 | Health | State of the neighbors (identity provider, storage; from 0.5.0, Accipiter, with its version and compatibility); the last proof of storage and the clock (STO-4.2, STO-4.5); servers alive and their configurations (ADM-2.4); read-only mode (ADM-6.6); lag of the feeds; size of the index (STO-5.7); damage found (STO-11.6); current limits of use | 0.3.0 |

## ADM-4 Versions and neighbors

- **ADM-4.1.** The version of Accipiter is a key of the configuration. Ceyx does not start when it is
  outside the compatibility matrix (`CYX_ADM_ACCIPITER_UNSUPPORTED`). Accipiter's `/readyz` proves only
  that it can be reached (Accipiter API-9.3). Capabilities need a person's token (Accipiter DIS-7.2):
  Ceyx reads them with the first valid one and again every 5 minutes [Default] with any live one. When
  they state a version outside the matrix, or another than the configured one in a way the matrix does
  not allow, Ceyx goes into maintenance: readers see a notice, nothing more is asked of Accipiter
  (`CYX_ADM_MAINTENANCE`), and the administrator is told what was found and what is supported (SC-12).
  The fields that depend on the person (`functions`, `limits`) are read per person.
- **ADM-4.2.** When Accipiter answers `rate_limited` or `unavailable`, only the server tries
  again, as PRF-5.1 says and never more; the panel stays "updating" and never shows an old
  figure as current (SC-12). There is no retry for `ACC_LIM_QUOTA`, `ACC_JOB_USER_QUOTA` and
  `ACC_IDN_TOO_MANY_FAILURES`: the panel shows their own text with the time Accipiter states.
  `ACC_LIM_CONCURRENCY` and `ACC_LIM_RATE` go back to the queue (PRF-6.15).
- **ADM-4.3.** When a neighbor is down, 6.6 applies, and the Health area says which (ADM-3.12).
  The health checks say only "ready" or "not ready" (ADM-6.1).
- **ADM-4.4.** Upgrading Ceyx: a newer version reads the storage of an older one (STO-11.2)
  and the documents of older contract versions (CON-1.4). The release notes list every
  change of contract, default and rule. Servers of two consecutive versions serve together
  during an upgrade (STO-11.7). Going back to the older version needs nothing while the layout
  of storage has not changed; after a change it needs `ceyx storage rollback` (STO-11.8), and
  `ceyx check` says before upgrading whether the new version changes the layout.

## ADM-5 Limits of use

- **ADM-5.1.** The limits of use of the Ceyx server, apart from those of public links
  (CON-18.12), are these:

| Limit | Counted per | Value |
|---|---|---|
| Requests to the Ceyx server per sliding 60 seconds | Person | 300 [Default] |
| The same, through the program door | Person and declared program | 300 [Default] |
| Panel calls (`open`, CON-9) in course at once | Person | 2 [Default] |
| Exports in course at once | Person | 2 [Default] |

- **ADM-5.2.** Over a limit the answer is `CYX_ADM_TOO_MANY_REQUESTS` with the seconds to wait.
  The interface tries a read again by itself once, as PRF-5.2 says, and says so.
- **ADM-5.3.** With several servers, each counts on its own; nothing is written to storage per request.
  The share of a server for the two limits of requests is the limit divided by the servers alive
  (STO-7.5), rounded up, never below 1, as Accipiter LIM-4.5 does. So the total stays at most the limit
  plus the number of servers minus 1, and for 90 seconds after a server joins or leaves it may reach the
  limit times (N + 1) ÷ N. The two limits "at once" are not divided: each is counted on the server that
  holds the stream of the call. The brake of a link password is not divided either (CON-18.11).
- **ADM-5.4.** Overload. Each server has maximums of the work it holds at once, refuses work
  class by class before it reaches them, and answers `CYX_ADM_OVERLOADED` at once: the
  maximums, the order and what is never refused are PRF-6.1 to PRF-6.13.
- **ADM-5.5.** Ceyx keeps a person inside Accipiter's own limits by the queue of PRF-6.15,
  sized from that person's capabilities, and the public by the queue of PRF-6.16. The limits
  an installation must give in Accipiter are in the installation guide (ADM-9.1).
- **ADM-5.6.** **Which requests count** toward the requests per sliding 60 seconds (ADM-5.1):
  each request under `/api` or `/program` whose session or token was accepted at step 6 of
  CON-26.8, counted at that step, whether it is accepted or refused afterwards (by the role,
  the body or the act). Not counted: a request refused before that step; a request refused by
  this limit itself; the files of the application, the screens and the health checks, which
  have no session check; public links, which have their own limits (CON-18.12). The event
  stream counts once, when it is opened; what it carries afterwards is not a request.
- **ADM-5.7.** **The wait.** `retry_after_seconds` (ERR-2.2) is computed as SGN-3.19 does, on the
  window of this server against its share (ADM-5.3): at least 1 and at most 60.

## ADM-6 Watching the installation

- **ADM-6.1.** Two health checks without sign-in. "Alive": the process answers. "Ready": the
  configuration is valid; the proof of storage passed at start (STO-4.2); the index is loaded and not
  behind (STO-5.16, STO-5.10); the layout is known (STO-11.2); the identity keys are loaded (SGN-2.2);
  the server is not stopping (ADM-8.6); and what ADM-6.16 adds. They reveal no version, address or name:
  they answer the status code only (CON-27.3). "Alive" and "ready" answer 200, "not ready" 503, each
  with no body and no `Retry-After`, with `Cache-Control: no-store` and the headers of ADM-8.4.
- **ADM-6.2.** Logs, traces and metrics follow OpenTelemetry (8.8). Each request has one
  identifier, given to the person in every error (SC-12) and found in the log. Accipiter takes no
  identifier from its client: the one it gives each answer (`Accipiter-Request-Id`) is written
  beside that of Ceyx, as `neighbor_request_id` (ADM-6.9), so both sides can be joined.
- **ADM-6.3.** Never in a log, trace or metric: a token, a ticket, a cookie, a password, a
  secret of a link, a result value, a filter value, a person's name or e-mail (PRI-15). A
  test feeds marked values through every path and fails if one appears.
- **ADM-6.4.** Metrics published: requests and their time by kind; queries sent to Accipiter, their time
  and outcome class; receipts refused; sign-ins and failures; sessions open; storage requests by
  operation, conflicts, void steps and time; the age of the last complete round of the feeds (STO-5.10);
  the size of the index; servers alive; exports running; refusals without a session (CON-15.9); requests
  over the limit (ADM-5.2); activity records and days closed (CON-15); each maintenance turn (STO-7.4);
  the memory of the index (STO-5); imports (EXP-7); and the metrics of PRF-6.14. No label of a metric
  holds a name of a person, a dashboard or a field.
- **ADM-6.5.** No usage analytics leave the installation (6.3). What Ceyx counts stays in
  the installation's own metrics.
- **ADM-6.6.** **Read-only mode.** A server whose proof of storage fails after start
  (STO-4.2), or whose clock is wrong (STO-4.5), goes read-only and stays ready. It answers what
  needs no write: lists, search, opening dashboards and their panels for sessions it holds.
  It refuses every act that writes with `CYX_STO_READ_ONLY`: saving, publishing, sign-in,
  export and every other act that needs an activity record. Idle time is counted in memory
  meanwhile. Health says why, and the screen says "Ceyx is read-only now" where an act is
  refused; from 0.4.0 every screen says it while the mode lasts. The server proves the
  store again every minute and leaves the mode when the proof passes.
- **ADM-6.7.** A server that cannot read storage at all is not read-only: it falls behind
  (STO-5.10) and reports not ready.
- **ADM-6.8.** **Destinations (CFG-2.9).** `observability.logs` is `stdout` [Default] or an
  OTLP address; `observability.traces` and `observability.metrics` are absent [Default: nothing
  is sent] or an OTLP address. An OTLP address is `https` (`http` only in development mode,
  ADM-8.3); the server sends OTLP over HTTP with protobuf bodies to its paths `/v1/logs`,
  `/v1/traces` and `/v1/metrics`, through the door HTTP client (PRF-4.14): the address of a
  path is the destination without its last `/`, if any, followed by the path. A call is a `POST`
  with the header `Content-Type: application/x-protobuf` and no other but those HTTP itself
  needs (`Host`, `Content-Length`); no environment variable changes
  where, what or how it is sent.
- **ADM-6.9.** **The log line.** On `stdout` each record is one line of JSON with these
  members, in this order, each only when it has a value: `time` (RFC 3339 in UTC with
  milliseconds, `2026-12-10T09:00:00.000Z`, from the clock port; left out
  outside the years 1970 to 9999), `level` (`error`, `warning`
  or `information`), `event` (the record's fixed name), `request_id`, `code` (a code of the
  registry), `place` (the source file and line, `/` as separator), `neighbor_code`,
  `neighbor_status` (what a neighbor answered, ERR-6.2) and, from 0.5.0, `neighbor_request_id`
  (the identifier Accipiter gave its answer, ADM-6.2). Nothing else is written: a field of
  any other name is dropped, and a value outside its form is dropped with its field. The forms:
  `event` and `neighbor_code` 1 to 64 of `A`–`Z`, `a`–`z`, `0`–`9`, `_`, `.`, `-`, the first
  a letter; `request_id` and `neighbor_request_id` a UUID in lowercase; `code` a code of the registry; `place` 1 to 200 of
  the same characters and `/`, `:`; `neighbor_status` an integer from 100 to 599. A record
  without a valid `event` is not written. To an OTLP destination the same record goes as a log
  record: its attributes are the members other than `time` and `level`, with the same names and
  values; its time and observed time are the `time` of the line (none when it is left out); its
  severity is 17 and `ERROR` for `error`, 13 and `WARN` for `warning`, 9 and `INFO` for
  `information`; it has no body. The scope of every log record, span and metric is `ceyx`.
- **ADM-6.10.** **Never blocking.** Telemetry never makes a request wait. What goes to an OTLP
  destination waits in a queue of at most 2 048 items per signal [Default]; when the queue is
  full or the destination does not answer, items are dropped and counted in
  `ceyx_telemetry_dropped_total`.
- **ADM-6.11.** **The metrics** of ADM-6.4 and PRF-6.14, with these names, types and labels.
  `route` is the method and path of the route as CON-27 and CON-28 write them (`GET
  /folders/{folder}`), `door` the door (`web`, `program`, `public`, `host`), `outcome` `ok` or
  the class of the error (ERR-2). A screen path counts as `GET /`. A request refused before a
  route is found counts with its method alone when that is `GET`, `HEAD`, `POST`, `PUT`,
  `DELETE`, `CONNECT`, `OPTIONS`, `TRACE` or `PATCH`, and as `other` for any other method, so
  that a client cannot create labels. A metric is published from the version in its column "From"
  and not before.

| Metric | Type | Labels | From |
|---|---|---|---|
| `ceyx_requests_total` | counter | `door`, `route`, `outcome` | 0.1.0 |
| `ceyx_request_duration_seconds` | histogram | `door`, `route` | 0.1.0 |
| `ceyx_requests_in_progress` | gauge | none | 0.1.0 |
| `ceyx_requests_refused_total` | counter | `class` (the order number of PRF-6.5, `1` to `6`) | 0.5.0 |
| `ceyx_event_streams_open` | gauge | none | 0.5.0 |
| `ceyx_person_queue_length` | histogram | none | 0.5.0 |
| `ceyx_accipiter_queries_total` | counter | `outcome` | 0.5.0 |
| `ceyx_accipiter_query_duration_seconds` | histogram | none | 0.5.0 |
| `ceyx_accipiter_retries_total` | counter | `decision` (`made`, `refused`) | 0.5.0 |
| `ceyx_accipiter_queries_defective_total` | counter | none (the queries of ERR-3.2) | 0.5.0 |
| `ceyx_receipts_refused_total` | counter | none | 0.5.0 |
| `ceyx_sign_ins_total` | counter | `outcome` | 0.2.0 |
| `ceyx_sessions_open` | gauge | none | 0.2.0 |
| `ceyx_storage_requests_total` | counter | `operation` (`read`, `create`, `list`, `delete`), `outcome` | 0.1.0 |
| `ceyx_storage_request_duration_seconds` | histogram | `operation` | 0.1.0 |
| `ceyx_storage_conflicts_total` | counter | none | 0.1.0 |
| `ceyx_storage_void_steps_total` | counter | none | 0.1.0 |
| `ceyx_feeds_round_age_seconds` | gauge | none | 0.1.0 |
| `ceyx_index_entries` | gauge | none | 0.1.0 |
| `ceyx_servers_alive` | gauge | none | 0.1.0 |
| `ceyx_exports_running` | gauge | none | 0.8.0 |
| `ceyx_refusals_without_session_total` | counter | none | 0.3.0 |
| `ceyx_requests_over_limit_total` | counter | `door` (the requests per sliding 60 seconds of ADM-5.1 refused with `CYX_ADM_TOO_MANY_REQUESTS`) | 0.3.0 |
| `ceyx_activity_records_total` | counter | `outcome` (as stored: `attempted`, `done`, `refused`, `failed`; CON-15) | 0.3.0 |
| `ceyx_activity_days_closed_total` | counter | none | 0.3.0 |
| `ceyx_maintenance_turns_total` | counter | `work` (`snapshots`, `day_close`, `cleaning`, `verification`; CON-53.1), `outcome` | 0.3.0 |
| `ceyx_maintenance_turn_duration_seconds` | histogram | `work` | 0.3.0 |
| `ceyx_index_memory_bytes` | gauge | none | 0.3.0 |
| `ceyx_imports_total` | counter | `outcome` | 0.3.0 |
| `ceyx_telemetry_dropped_total` | counter | `signal` (`logs`, `traces`, `metrics`) | 0.1.0 |

- **ADM-6.12.** **How OTLP is sent.** Each signal has its own queue (ADM-6.10) and sends one call
  at a time. Logs and traces leave in batches of at most 512 items: a batch leaves every 5 s with
  whatever waits, and at once when 512 items wait. Metrics
  leave every 60 s, all of them in one call, as cumulative values. A call that fails, answers a
  status other than `2xx` or passes the limit of PRF-4.14 drops what it carried, counted in
  `ceyx_telemetry_dropped_total`; it is never sent again. When the server stops (ADM-8.6), what
  waits is sent in one last call per signal, with the same limit.
- **ADM-6.13.** **What describes the sender.** Every call carries the resource attributes
  `service.name` = `ceyx` and `service.version` = the version of the server (`0.1.0`), and no
  other: no host name, address, process or person.
- **ADM-6.14.** **The buckets of the histograms.** A histogram in seconds has the upper bounds
  0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, 30 and 60;
  `ceyx_person_queue_length` has 0, 1, 2, 4, 8, 16, 32 and 64: when a query enters a queue, how many wait, that
  one included, 0 when it leaves at once.
- **ADM-6.15.** **Traces.** When `observability.traces` names a destination, each request is one
  span, named with the `route` of ADM-6.11, or with its method alone when no route matched, with
  the attributes `ceyx.request_id`, `ceyx.door` and `ceyx.outcome` (ADM-6.11). Each outbound
  call made for it is a child span named `storage read`, `storage create`, `storage list`,
  `storage delete` or `accipiter query`, with `ceyx.outcome`. A span whose outcome is not `ok`
  has the status error. Every request is traced; a `traceparent` the request carries is
  ignored, and Ceyx sends none to its neighbors: the request identifiers join the two sides
  (ADM-6.2). Times come from the clock port. Nothing else enters a span (ADM-6.3), and the calls
  of OTLP itself are never traced.
- **ADM-6.16.** From 0.5.0 "ready" also needs Accipiter reached at least once, and the server not
  over PRF-6.13 (ADM-6.1). Without `accipiter.address` (REL-3.9) there is no Accipiter to reach: the
  server is ready without it, `ceyx.health` has no `accipiter`, and an opening is `CYX_ADM_NEIGHBOR_UNAVAILABLE`.

## ADM-8 Deployment

- **ADM-8.1.** Ceyx is delivered as one server executable for Linux, macOS and Windows with the
  browser application inside, and as an official container image built from the same
  executable: minimal, running as a user without privileges, with a read-only file system
  apart from its data folder, signed, with its bill of materials (CIN-4.3).
- **ADM-8.2.** The server needs nothing else to run than its configuration, its secrets, a store
  (STO-4) and its neighbors (6.5). It has no database, no queue and no second process.
- **ADM-8.3.** HTTPS. Ceyx serves TLS 1.3 itself (1.2 allowed by configuration) or sits behind a
  proxy that does; in the second case the configuration names the proxies it trusts for the
  client's address, and no other source of that address is believed. Only when the peer is a
  trusted proxy is `X-Forwarded-For` read: its lines are joined in order as one list (RFC 9110),
  and its hops are read from right to left, skipping each trusted proxy; the first hop that is
  not one is the client's address. With the header absent, or a hop that is not an IP address,
  the address is the last trusted hop reached (the peer when none). No other header
  (`Forwarded`, `X-Real-IP`) is ever read. Outside development mode
  Ceyx refuses to start with a public address that is not `https`.
- **ADM-8.4.** Every answer carries exactly these headers, and a public page also
  `X-Robots-Tag` (ADM-8.10); a test reads them on every route and compares them byte for byte:

| Header | Value |
|---|---|
| `Strict-Transport-Security` | `max-age=63072000; includeSubDomains` |
| `Content-Security-Policy` | The policy of ADM-8.9 for the kind of answer |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` |
| `Permissions-Policy` | `accelerometer=(), camera=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), payment=(), usb=(), fullscreen=(self), clipboard-write=(self)` |
| `Cross-Origin-Opener-Policy` | `same-origin` |
| `Cross-Origin-Resource-Policy` | `same-origin` |

- **ADM-8.5.** Ceyx sets three cookies and no other: the session cookie
  `__Host-Http-ceyx-session` (8.2: `Secure`, `HttpOnly`, `SameSite=Strict`, path `/`, no
  `Domain`); the cookie of a sign-in attempt `__Host-ceyx-signin` (SGN-3.2, `SameSite=Lax`, 10
  minutes); the password cookie of a public link `__Host-ceyx-link` (CON-18.9). None holds
  anything but random bits. Every request that changes something or reads data passes the
  checks of 8.2 against requests forged from another site (SGN-4.5).
- **ADM-8.6.** Stopping: on the signal to stop, the server answers "not ready", writes "leaving"
  (STO-7.8), finishes the requests in course for up to 30 seconds [Default], closes its streams
  with a message that makes the browser reconnect to another server (CON-33.4), closes its chain
  of the activity log (STO-8.3), and ends. An export still running is ended with an explicit
  error (EXP-6.4). No act is left half done (STO-1.7).
- **ADM-8.7.** Static files of the browser application carry their hash in their name and are
  cached for a year (`Cache-Control: public, max-age=31536000, immutable`); the entry document
  is revalidated at every load (`no-cache`, CON-29.7). Through an upgrade: ADM-8.13.
- **ADM-8.8.** Development mode is one explicit setting, says so on every screen, and never
  starts with a public address.
- **ADM-8.9.** The content security policy is one of these, by the kind of answer:

| Kind of answer | Policy |
|---|---|
| The application, every answer in JSON and every answer that is not a file (no body, a redirect, an event stream) | `default-src 'none'; script-src 'self'; worker-src 'self'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self'; font-src 'self'; connect-src 'self'; frame-src 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'; require-trusted-types-for 'script'` |
| The page of a public link | The same with `frame-src 'none'` in place of `frame-src 'self'` |
| A file of a piece | CON-20.9 |
| Any other file: an image, a tile, a glyph, a typeface, a script, a style sheet | `default-src 'none'; frame-ancestors 'none'` |

- **ADM-8.10.** `style-src-attr 'unsafe-inline'` is there for one reason: the chart and map
  libraries of 9.4, and the diagram of the model, set style attributes on the elements they
  draw. No style element and no
  script is ever inline. The map library is used in its build for a strict policy, with its
  worker served as a file of Ceyx (MAP-3.1 serves the tiles). A public page also carries
  `X-Robots-Tag: noindex, nofollow` (CON-18.7).
- **ADM-8.11.** HTTP/2. Ceyx serves HTTP/2 and HTTP/1.1 over TLS. Between the browser and Ceyx,
  or the proxy in front of it, HTTP/2 is required: with HTTP/1.1 the application shows "This
  connection is too old for Ceyx" and opens no dashboard. The browser knows it from the
  protocol of the navigation of the document (`nextHopProtocol`): only `http/1.1` or `http/1.0`
  shows the notice, and an empty or unknown value shows none. The notice replaces the content of
  the screen inside the frame, its title the heading of the screen. A proxy must pass event streams
  (CON-14) without buffering them; the installation guide says how (ADM-9.1).
- **ADM-8.12.** Compression. The static files are compressed when the application is built,
  with Brotli and gzip, and served by `Accept-Encoding`. An answer in JSON of 1 KiB or more is
  compressed with gzip when the caller accepts it (CON-29.8). Event streams are never
  compressed; Arrow streams and exports: CON-29.12.
- **ADM-8.13.** Any server serves the hashed files of any version alive as STO-11.7 says, so a
  browser with an older or newer application than the server it reaches keeps working through
  an upgrade (CON-1.4) and is offered a reload.
## ADM-9 The installation guide

- **ADM-9.1.** The installation guide is a deliverable of every release: the file
  `docs/installation.md` of the repository, in English only (FLU-10.1). It states no rule of its
  own: each number in it cites the rule it comes from. It contains at least:
  1. the object stores and file systems tested (STO-4.4, STO-4.10), and what an untested one
     must pass;
  2. the permissions of the store (STO-10.2): read, create and list for the servers; delete
     only for whoever cleans (STO-9.9), or an object lock on the prefix of the activity log
     (CON-15.13); encryption at rest; and that write access equals the rights of an
     administrator (STO-10.4);
  3. the identity provider: the client, the return address, the groups claim, refresh tokens,
     sign-out addresses, the machine client of the public identity (SGN-2), the groups of
     wall displays (SGN-2.5), groups given as paths where the provider does so, tried on the
     providers of TST-3.2;
  4. what Ceyx needs of Accipiter: the version (ADM-4.1); the issuer's `max_scopes` holding
     `accipiter:background` when long exports are used (SGN-2.6, EXP-6.3); per person in the `screen` lane at
     least 600 requests per minute and 16 simultaneous requests (Accipiter LIM-4.6), the
     sizes PRF-6.15 was designed for; the `external` lane and its limits for the public
     identity (Accipiter LIM-2.1, CON-18.12); a warm plan for the dashboards many people open
     (Accipiter JOB-8), which works because of PRF-6.18;
  5. the proxy: HTTPS, HTTP/2, no buffering of event streams, the trusted addresses (ADM-8.3,
     ADM-8.11);
  6. sizes and costs: memory per server (STO-5.7); the storage requests of an idle hour
     (STO-5.13) and of an author's hour (STO-12.4) with their price on each store tested; what
     to expect above 100 000 items;
  7. clocks: synchronized, within the bound of STO-4.5;
  8. backup, restore, upgrade and rollback, step by step (STO-11, ADM-4.4, ADM-7.4);
  9. every key of the configuration, by reference to CFG.
- **ADM-9.2.** Each item of ADM-9.1 enters the guide in the version whose rules it describes;
  the guide is complete in 0.22.0. A test of every release follows the guide's steps from an
  empty machine, with the store and one identity provider of TST-3, until a person signs in.
- **ADM-9.3.** A check of CI fails when the guide cites a rule that does not exist or holds a
  configuration key that is not in CFG.

## ADM-10 Company brand

- **ADM-10.1.** The company brand is a name, a logo, a color and a typeface. All four are keys of
  the configuration (ADM-1.4) and nothing of the brand is managed in the Administration screen.
  They are read at start, validated by `ceyx check` (ADM-2.3) and stored as content (STO-2.1).
- **ADM-10.2.** The logo is one file for light themes and, optionally, one for dark themes. It
  is PNG or WebP; SVG is refused. It is at most 512 KiB and 1 024 × 1 024 pixels, and at least
  64 pixels high. It is decoded and written again without metadata, as every image is
  (CON-3.3). A logo outside these limits is `CYX_ADM_BRAND_LOGO`.
- **ADM-10.3.** The logo is shown in the header of the frame and on the sign-in page, inside a
  box of 160 × 32 CSS pixels, keeping its proportion, with the company name as its text
  alternative. Without a logo the name is shown as text; without a name, "Ceyx".
- **ADM-10.4.** The color is one sRGB value written `#rrggbb`. Its scale, the tests it must pass
  and what it never changes are DSG-2.5 (ADM-2.5).
- **ADM-10.5.** The typeface is two to four WOFF2 files (regular and bold; optionally their
  italics), each at most 1 MiB. What it must hold is DSG-4.11 and where it is used DSG-4.8; one that
  fails is refused with `CYX_DSG_TYPEFACE_REFUSED`. It is served by Ceyx only (ADM-8.9).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_ADM_CONFIG_INVALID` | The configuration fails its schema or a rule of ADM-2 or ADM-8 | `invalid_document` | The configuration is not valid. | ADM-2.1, ADM-8.3, ADM-8.8 |
| `CYX_ADM_SECRET_UNREADABLE` | A secret's file or variable cannot be read | `unavailable` | A secret of the configuration cannot be read. | ADM-2.1 |
| `CYX_ADM_ACCIPITER_UNSUPPORTED` | Accipiter's version is outside the compatibility matrix | `unavailable` | This version of Accipiter is not supported. | ADM-4.1 |
| `CYX_ADM_MAINTENANCE` | Ceyx is in maintenance | `unavailable` | Ceyx is in maintenance. | ADM-4.1 |
| `CYX_ADM_NOT_ADMINISTRATOR` | An administration act asked by someone who is not an administrator | `not_allowed` | Only an administrator can do this. | ADM-3.1 |
| `CYX_ADM_RESOURCE_INVALID` | A resource fails its validation | `invalid_document` | This file cannot be installed. | ADM-3.2 |
| `CYX_ADM_RESOURCE_IN_USE` | A resource in use is removed without choosing | `conflict` | This resource is in use. | ADM-3.3 |
| `CYX_ADM_TOO_MANY_REQUESTS` | A limit of use is passed | `too_many_requests` | Too many requests. Wait a moment. | ADM-5.2 |
| `CYX_ADM_BRAND_LOGO` | The logo file is missing or unreadable, is not PNG or WebP, or is outside its limits | `invalid_document` | The logo cannot be used. | ADM-10.2 |

`CYX_ADM_OVERLOADED` is in PRF; `CYX_DSG_BRAND_REFUSED` and `CYX_DSG_TYPEFACE_REFUSED` in DSG;
`CYX_STO_READ_ONLY` in STO.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A configuration with an unknown key or a secret written in it | Does not start; says where | ADM-2.1, SGN-2.1 |
| 2 | `ceyx check` with Accipiter unreachable | One failing line with the reason; exit code 1 | ADM-2.3, ADM-7.2 |
| 3 | An administrator opens a dashboard of data they may not see | "Not available with your permissions" | ADM-1.1 |
| 4 | Grants changed on a folder | Effect shown first; activity record with before and after | ADM-1.3, ADM-1.2 |
| 5 | A boundary set replaced; a file of another format installed | List of dashboards and unmatched values shown before; `CYX_ADM_RESOURCE_INVALID` | ADM-3.2 |
| 6 | A configured Accipiter version outside the matrix; capabilities that state another one | Does not start; maintenance within 5 minutes, no query sent | ADM-4.1 |
| 7 | Accipiter answers "try in 3 seconds" three times; answers `ACC_LIM_QUOTA` | Two retries, then its error; no retry, its text with the time | ADM-4.2 |
| 8 | Marked secrets and values through every path | None in logs, traces or metrics | ADM-6.3 |
| 9 | "Ready" while the index loads; behind by 11 seconds; identity keys not loaded; while stopping | Not ready, each; the status code only | ADM-6.1 |
| 10 | A person forgotten by the administrator | Gone; history shows "former member"; act recorded | ADM-3.7, CON-19.3 |
| 11 | A reader asks an administration act | `CYX_ADM_NOT_ADMINISTRATOR`, class `not_allowed`; recorded | ADM-3.1 |
| 12 | Two servers with different role configurations | Shown in Health within 2 minutes | ADM-2.4 |
| 13 | A brand color that fails a test of DSG-2.5 | `CYX_DSG_BRAND_REFUSED` with the test and the nearest color | ADM-2.5, ADM-10.4 |
| 14 | A resource in use removed | `CYX_ADM_RESOURCE_IN_USE` with the list; with the second choice, the panels are broken | ADM-3.3 |
| 15 | Request 301 of a person in 60 seconds, one server | `CYX_ADM_TOO_MANY_REQUESTS` with the seconds to wait; the interface tries once | ADM-5.1, ADM-5.2 |
| 16 | A limit of 300 with 7 servers; a limit of 2 with 10 servers | A share of 43; a share of 1 | ADM-5.3 |
| 17 | Three panel calls of one person at once, on two servers | The third on one server is refused; not divided | ADM-5.1, ADM-5.3 |
| 18 | A server at its maximum of requests | `CYX_ADM_OVERLOADED`; the return of a sign-in and saving still answered | ADM-5.4 |
| 19 | The hourly proof fails on a running server | Read-only: lists and dashboards answer, saving answers `CYX_STO_READ_ONLY`, still ready; it leaves the mode when the proof passes | ADM-6.6 |
| 20 | Storage unreachable for 11 seconds | Not ready; not read-only | ADM-6.7 |
| 21 | A public address with `http` outside development mode; a client address sent by an untrusted proxy | Does not start; ignored | ADM-8.3 |
| 22 | The headers of every route and of an image | Byte for byte those of ADM-8.4 and ADM-8.9 | ADM-8.4, ADM-8.9 |
| 23 | A page with an inline script, a style element, a worker from a `blob:` address | Each blocked; every chart and map of the test dashboards still draws | ADM-8.10 |
| 24 | The cookies after a sign-in starts and after it ends | `__Host-ceyx-signin`, then `__Host-Http-ceyx-session`, with their attributes, and no other | ADM-8.5 |
| 25 | The signal to stop during requests and an event stream | "Leaving" written; requests finish; the stream reconnects elsewhere | ADM-8.6 |
| 26 | A browser with the application of version N reaches a server of N+1, and the reverse | Hashed files served; a reload offered | ADM-8.13, STO-11.7 |
| 27 | Development mode with a public address | Does not start | ADM-8.8 |
| 28 | A browser over HTTP/1.1 | The notice; no dashboard opened | ADM-8.11 |
| 29 | A static file and a JSON answer of 2 KiB with `Accept-Encoding: br, gzip`; an event stream | Brotli; gzip; not compressed | ADM-8.12 |
| 30 | The guide followed on an empty machine; a guide citing a rule that does not exist | A person signs in; the check fails | ADM-9.2, ADM-9.3 |
| 31 | A logo in SVG; of 2 000 pixels; a PNG with location metadata | `CYX_ADM_BRAND_LOGO` twice; stored without metadata | ADM-10.2 |
| 32 | No logo; a logo of 400 × 100 pixels | The name as text; drawn 128 × 32 | ADM-10.3 |
| 33 | A typeface without tabular figures | `CYX_DSG_TYPEFACE_REFUSED` | ADM-10.5 |
| 34 | "Ready" before Accipiter was ever reached; over 95 % of requests in progress | Not ready, each | ADM-6.16 |
| 35 | A hashed static file and the entry document | `public, max-age=31536000, immutable`; `no-cache` | ADM-8.7 |
| 36 | The headers of a public page | Those of ADM-8.4, the policy of ADM-8.9 for the page of a public link, and `X-Robots-Tag: noindex, nofollow` | ADM-8.10 |
| 37 | `ceyx check` with a missing dark logo; the second typeface file unreadable | `FAIL brand CYX_ADM_BRAND_LOGO /brand/logo_dark`; `FAIL brand CYX_DSG_TYPEFACE_REFUSED /brand/typeface/1` | ADM-2.3 |
| 38 | `ceyx check` with an issuer answering 302; a document listing `RS256 ES256 RS256` and an Ed25519 key | `FAIL identity.discovery CYX_SIGN_PROVIDER_UNAVAILABLE /identity/issuer`; `FAIL identity.discovery CYX_ADM_CONFIG_INVALID /identity/client_key accepted RS256 ES256` | ADM-2.3, SGN-2.12 |
| 39 | `ceyx check` with an unreadable secret and a document without `private_key_jwt` | `secrets` fails; `identity.discovery` fails on the method only | ADM-2.3 |
| 40 | The document served over `http/1.1`; over `h2`; with an empty `nextHopProtocol` | The notice in the content of the screen inside the frame, no dashboard opened; no notice; no notice | ADM-8.11 |
| 41 | One person sends 300 requests under `/api` at 0 s, 0.2 s … 59.8 s on the only server alive, one of them refused by its body, then a 301st at 59.9 s | The 301st: `CYX_ADM_TOO_MANY_REQUESTS` with `retry_after_seconds` 1; the refused one was counted | ADM-5.6, ADM-5.7 |
| 42 | A request without a session, a request refused by the limit, a file of the application and an open event stream that carries 50 events | None counted but the opening of the stream, once | ADM-5.6 |
| 43 | Over the limit, a request whose body is too large | `CYX_ADM_TOO_MANY_REQUESTS`, not the error of the body (CON-26.8) | ADM-5.6 |

## To verify

- That the strict-policy build of the map library draws base map, labels and symbols with
  `img-src 'self'` and `worker-src 'self'`, and that no chart library needs more than
  `style-src-attr`. Before 0.6.0 (charts) and 0.14.0 (maps); a library that needs more is a
  specification defect, not a wider policy.
- That every library of 9.4 works under `require-trusted-types-for 'script'`. Before 0.6.0.
- Whether the members of a batch count one by one toward Accipiter's `concurrent_requests`
  (Accipiter API-5.2 and Accipiter LIM-4.3), which decides the numbers of ADM-9.1 item 4.
