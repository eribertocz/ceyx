# 19. Administration and operation

What the administrator does in Ceyx and how an installation is configured, watched and kept.
It builds on section 2, 6, SC-12, CON-15 to CON-19, SGN and STO.

## ADM-1 Principles

- **ADM-1.1.** The administrator manages Ceyx, not data: no act here shows a figure the
  administrator's own permissions in Accipiter do not give (2.2).
- **ADM-1.2.** Every act of an administrator is an activity record (CON-15), refused acts
  included.
- **ADM-1.3.** See before doing: an act that changes who can see something shows its effect
  first (CON-17.4).
- **ADM-1.4.** Two places, never mixed. What defines the installation (issuers, groups and
  roles, storage, keys, limits, modules) is the configuration, changed by whoever operates
  the server. What is managed day to day (folders, links, people, resources) is done in the
  Administration screen.
- **ADM-1.5.** Ceyx does not start with a configuration it cannot honor, and says exactly
  what is wrong and where. It never starts "degraded" in silence.

## ADM-2 Configuration

- **ADM-2.1.** One file, with a published schema, validated at start; unknown keys are an
  error. Secrets are never in it: each is a path to a file or the name of an environment
  variable (SGN-2).
- **ADM-2.2.** It holds: the address of this Ceyx; the issuer of people and, if used, of the
  public identity (SGN-2); groups, roles and shareable groups (2.1); Accipiter's address and
  resource identifier; storage (STO); keys (SGN-11); limits of use; languages; the company
  brand (logo, main color, typeface: scope); the modules mounted (CON-20.4); the program door
  on or off; where logs, traces and metrics go.
- **ADM-2.3.** `ceyx check` validates a configuration without starting: the file, each
  secret readable, the issuer reachable and its discovery valid, Accipiter reachable and its
  version in the compatibility matrix, storage passing the proof of STO-4.2, each module
  manifest and its hashes. It prints one line per check and the detail only of what fails.
- **ADM-2.4.** A change of configuration takes effect on restart; several servers are
  restarted one by one without stopping the service (8.9). Servers running with different
  configurations of roles or keys at once are detected through storage and reported.
- **ADM-2.5.** The brand color is checked when the configuration is read: contrast and color
  blindness (scope). A color that fails is refused with the reason and the nearest that
  passes.

## ADM-3 The Administration screen

| Area | What the administrator does |
|---|---|
| Folders | Create, rename, move, delete; grants to groups, with "see before doing" (CON-17) |
| Public links | Create after seeing the dashboard as the public; set expiry, password, export, what may be moved; renew; move to a newer version; revoke; list with dashboard, creator, expiry, day of last use (2.6, CON-18) |
| People | List with role, groups used, last sign-in; end sessions; personal folders unused for 90 days [Default] and reassign them (2.8); forget a person (CON-19.3) |
| Library | See every dashboard and library panel (definitions, not data); dashboards with broken references (SC-13); trash of everyone; reassign |
| Resources | Install, replace and remove: base map and boundary sets (MAP-3, MAP-4), company typeface, patterns of the company (10.8) |
| Modules | The pieces mounted, their versions and permissions; which groups hold each permission (CON-21) |
| Activity | Read and filter the activity log; verify its chains; download a range (CON-15) |
| Health | State of the neighbors (identity provider, Accipiter, storage), versions and compatibility, the last proof of storage, current limits of use |

- **ADM-3.1.** The areas an administrator sees are in their capabilities like everything
  else (CON-12); a person who is not an administrator receives none of them.
- **ADM-3.2.** Installing a resource validates it first (format, size, licence credit
  present for a base map) and shows what will change: which dashboards use the boundary set
  being replaced and how many of their values will no longer match (MAP-4.3).
- **ADM-3.3.** Removing a resource in use is refused with the list of dashboards that use
  it, or done with those panels marked as broken, as the administrator chooses after seeing
  the list.

## ADM-4 Versions and neighbors

- **ADM-4.1.** At start and every 5 minutes [Default] Ceyx reads Accipiter's capabilities.
  A version outside the compatibility matrix puts Ceyx in maintenance: readers see a notice,
  nothing is asked of Accipiter, and the administrator is told what was found and what is
  supported (SC-12).
- **ADM-4.2.** When Accipiter answers "busy" or "try later", Ceyx waits the time Accipiter
  states and tries again, at most three times [Default], with the panel in "updating"; it
  never shows an old figure as current (SC-12).
- **ADM-4.3.** When a neighbor is down, 6.6 applies, and the Health area and the health
  checks say which.
- **ADM-4.4.** Upgrading Ceyx: a newer version reads the storage of an older one (STO-11.2)
  and the documents of older contract versions (CON-1.4). The release notes list every
  change of contract, default and rule. Going back to an older version is supported only
  while the layout of storage has not changed (STO-11.5), and `ceyx check` says so before
  upgrading. Servers of two consecutive versions serve together during an upgrade.

## ADM-5 Limits of use

- **ADM-5.1.** Per person and per program: requests per minute to the Ceyx server and
  panels asked at once; per public link and per visitor: CON-18. Defaults in the
  configuration schema; a person never exceeds Accipiter's own limits because of Ceyx
  (ADM-4.2).
- **ADM-5.2.** Over a limit the answer is `too_many_requests` with the seconds to wait; the
  interface waits and tries again by itself for reads, and says so.
- **ADM-5.3.** With several servers, each counts on its own and allows its share: the limit
  divided by the number of servers alive (STO-7.5). Nothing is written to storage per request.
  The total is therefore never above the limit; one person may be held slightly below it when
  their requests fall unevenly.

## ADM-6 Watching the installation

- **ADM-6.1.** Two health checks without sign-in: "alive" (the process answers) and "ready"
  (configuration valid, storage proven, identity keys loaded, Accipiter reached at least
  once). They reveal no version, address or name.
- **ADM-6.2.** Logs, traces and metrics follow OpenTelemetry (8.8). Each request has one
  identifier, given to the person in every error (SC-12), found in the log, and passed to
  Accipiter so both sides can be joined.
- **ADM-6.3.** Never in a log, trace or metric: a token, a ticket, a cookie, a password, a
  secret of a link, a result value, a filter value, a person's name or e-mail (PRI-15). A
  test feeds marked values through every path and fails if one appears.
- **ADM-6.4.** Metrics published: requests and their time by kind; queries sent to
  Accipiter, their time and outcome class; receipts refused; sign-ins and failures;
  sessions open; storage writes, conflicts and time; lag of the feed (STO-5.3); exports
  running. No label of a metric holds a name of a person, a dashboard or a field.
- **ADM-6.5.** No usage analytics leave the installation (6.3). What Ceyx counts stays in
  the installation's own metrics.

## ADM-7 Commands

| Command | Does |
|---|---|
| `ceyx serve` | Runs the server |
| `ceyx check` | ADM-2.3 |
| `ceyx storage check` | STO-11.1 |
| `ceyx backup` | Writes one archive of what Ceyx stores (STO-11.4) |
| `ceyx restore` | Verifies an archive and restores it into an empty store (STO-11.4) |
| `ceyx install` | Installs a resource or a starter pack from a file (ADM-3.2, MAP) |
| `ceyx activity verify` | Verifies the chains of the activity log for a range of days |
| `ceyx schema` | Prints the schema of the configuration and of every contract of this version |

Each command prints one line per step and the detail only of what fails, and ends with a
code that says whether it passed.

## ADM-8 Deployment

- **ADM-8.1.** Ceyx is delivered as one server executable for Linux, macOS and Windows with the
  browser application inside, and as an official container image built from the same
  executable: minimal, running as a user without privileges, with a read-only file system
  apart from its data folder, signed, with its bill of materials (CIN-4.3).
- **ADM-8.2.** The server needs nothing else to run than its configuration, its secrets, a store
  (STO-4) and its neighbors (6.5). It has no database, no queue and no second process.
- **ADM-8.3.** HTTPS. Ceyx serves TLS 1.3 itself (1.2 allowed by configuration) or sits behind a
  proxy that does; in the second case the configuration names the proxies it trusts for the
  client's address, and no other source of that address is believed. Outside development mode
  Ceyx refuses to start with a public address that is not `https`.
- **ADM-8.4.** Every answer carries the security headers: strict transport security; a content
  security policy without inline script, without `eval` and with only Ceyx's own origin as a
  source (map tiles and module pieces are served by Ceyx, MAP-2, CON-20.8); no framing of
  Ceyx by other origins; no content-type guessing; a referrer policy that sends no address
  outside; a permissions policy that turns off what Ceyx does not use. A test reads them on
  every route.
- **ADM-8.5.** The only cookie is the session cookie of 8.2 (`Secure`, `HttpOnly`,
  `SameSite=Strict`, bound to the host). Every request that changes something or reads data
  passes the checks of 8.2 against requests forged from another site (SGN-4.5).
- **ADM-8.6.** Stopping: on the signal to stop, the server answers "not ready", finishes the
  requests in course for up to 30 seconds [Default], closes its streams with a message that
  makes the browser reconnect to another server, and ends. No act is left half done (STO-3).
- **ADM-8.7.** Static files of the browser application carry their hash in their name and are
  cached for a year; the entry document is never cached. A browser with an older application
  than the server keeps working through an upgrade (CON-1.4) and is offered a reload.
- **ADM-8.8.** Development mode is one explicit setting, says so on every screen and in every
  health answer, and never starts with a public address.

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_ADM_CONFIG_INVALID` | The configuration fails its schema or ADM-2 | `invalid_document` |
| `CYX_ADM_SECRET_UNREADABLE` | A secret's file or variable cannot be read | `unavailable` |
| `CYX_ADM_ACCIPITER_UNSUPPORTED` | Accipiter's version is outside the matrix (ADM-4.1) | `unavailable` |
| `CYX_ADM_MAINTENANCE` | Ceyx is in maintenance (ADM-4.1) | `unavailable` |
| `CYX_ADM_RESOURCE_IN_USE` | A resource in use cannot be removed without choosing (ADM-3.3) | `conflict` |
| `CYX_ADM_BRAND_COLOR` | The brand color fails contrast or color blindness | `invalid_document` |
| `CYX_ADM_TOO_MANY_REQUESTS` | ADM-5.2 | `too_many_requests` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A configuration with an unknown key or a secret written in it | Does not start; says where | ADM-2.1, SGN-2.1 |
| 2 | `ceyx check` with Accipiter unreachable | One failing line with the reason; exit code of failure | ADM-2.3 |
| 3 | An administrator opens a dashboard of data they may not see | "Not available with your permissions" | ADM-1.1 |
| 4 | Grants changed on a folder | Effect shown first; activity record with before and after | ADM-1.3, ADM-1.2 |
| 5 | A boundary set replaced | List of dashboards and unmatched values shown before | ADM-3.2 |
| 6 | Accipiter upgraded to an unsupported version | Maintenance notice within 5 minutes; no query sent | ADM-4.1 |
| 7 | Accipiter answers "try in 3 seconds" | Ceyx waits 3 seconds; the panel stays "updating" | ADM-4.2 |
| 8 | Marked secrets and values through every path | None in logs, traces or metrics | ADM-6.3 |
| 9 | "Ready" check with storage failing its proof | Not ready | ADM-6.1 |
| 10 | A person forgotten by the administrator | Gone; history shows "former member"; act recorded | ADM-3, CON-19.3 |
| 11 | A non-administrator asks an administration act | `not_found`-like refusal; recorded | ADM-3.1 |
| 12 | Two servers with different role configurations | Reported in Health | ADM-2.4 |
