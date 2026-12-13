# Status

The handover of the specification author (FLU-14). Kept current; read first in a new session.

## How the maintainer works

- The maintainer writes in Spanish, usually from a phone, without a terminal. Answer in Spanish, short
  and plain, the answer first, one question or step at a time (FLU-1.2).
- Only the maintainer merges, tags, releases and changes repository settings. If a command is denied,
  stop and say so; never look for another way (FLU-5.3).
- Technical decisions are the specification author's. The maintainer is asked only about product, scope,
  risk and cost, always with options and a recommendation (FLU-11).
- No pull request unless the maintainer asks. Requests to other modules are files the
  maintainer sends.
- The maintainer approves by merging the specification and each milestone's plan; issues are then
  created, approved and followed by the specification author without asking again (D-37). Quality is
  never traded for speed (D-7); every part is always complete.

## Where the work stands (2026-12-13)

- 0.1.0 was released on 2026-12-12 (20:08 in Bolivia): every job of the release workflow passed
  and its assets were checked from the artifact of the run (the releases API is denied).
- The release policy is RDM-8 (D-38, pull request #215). The rules of 0.2.0 were cleaned with the
  maintainer's approval (pull request #217): what only names a later subject moved to the
  version that builds it, and the convention is written at the top of `coverage/sections.md`.
  0.2.0 has 215 rules (DSG-3.12 added on 2026-12-13, D-39).
- The plan of 0.2.0 was approved (pull request #218). Its issues exist: row 1 is #225, the
  rows of waves 2 to 10 are #231 to #275 (titled `0.2.0 <row>: …`), and two rows were added to
  wave 1 so nobody waits on a label: A, `scope` reads `.github/approved-issues.txt` (#229), and
  B, `ceyx.installation` in the closed lists of contract names (#230). The CI speed work of
  CIN-3.8 to CIN-3.10 is #226 (pull request #223). Every one of them is in
  `.github/approved-issues.txt`: the maintainer's merge of the pull request that lists them
  approves them (FLU-4.9); no label is asked of the maintainer.
- Specification of the plan: S1, S2, S3, S8, S9 and S10 are in pull request #276 (it replaced
  #222 and #224). S4, S5 (the tokens document; the palette `ceyx` is made again in OKLCH once the
  check `palette` of C4 exists), S6 and S12 are on `spec/plan-0-2-0-rest`, opened as one pull
  request once #230 is ready, since the schemas and routes it adds are read by tests that #230
  changes.
- Order of merges: #276; then #229's and #225's pull requests (#278, #277) after their checks run
  again; #223; then the pull request of `spec/plan-0-2-0-rest` and #230's right after it; then
  each wave.
- Rule of the maintainer (2026-12-12): no issue, pull request or branch is created outside the
  plan the maintainer approved. Anything else is first proposed to the maintainer, with a
  recommendation, and created only after their yes (`lessons.md`, Authorization).

## Plan of 0.2.0 (presented 2026-12-13)

Theme: sign-in and frame (RDM-2). 215 rules (`coverage/0.2.0.md`), each named by exactly one row
below; a script on a copy checks it before each change of this plan. As in 0.1.0: each issue is
one session; the issues of a wave touch disjoint files and run at once (FLU-4.4, FLU-4.5); issue 1
creates every crate and browser module of 0.2.0 with its dependencies and empty module files, so no
later issue touches a manifest, a lock file, `lib.rs` or `package.json`; no issue uses what an issue
of its own wave delivers. Ceyx 0.2.0 calls no Accipiter (RDM-4.4). A rule whose text also names a
subject of a later version is built here for its 0.2.0 part and completed with that subject
(`coverage/sections.md`); each issue says which part. The routes of 0.2.0 are wired into the
route table of the Web door by 12b for its own and by 13 for every other; each other issue
delivers its handlers in its own files. Each browser row also owns `browser/tests/<module>/` of
its module, and after C2 its cases under `browser/tests/end-to-end/<module>/`; each server row
owns the tests of its folders. A test case of a rule that needs what a later row brings is
written by that later row ("Test cases written later" below). The version becomes 0.2.0 in 13,
when every route of 0.2.0 has its handler.

### Specification work first (the specification author, on `spec/` branches)

| # | Work | Before |
|---|---|---|
| S1 | The new dependencies, after `cargo deny`: PNG and WebP decoding and writing, and a Brotli decoder for WOFF2, both behind the door Images (technology 9.1, 9.2); the Images module of 8.5 becomes "images and typefaces of the brand"; the browser's for the Svelte application, if any is missing | 1 |
| S2 | The bytes of the associated data of a sealed session, attempt and renewal claim, the form of the key identifier and of `keys.sessions` (SGN-4.2, SGN-4.12, STO-7.6, CFG-3.24); the names of their sequences (STO-2.3) and how backup and `ceyx storage check` treat sealed steps (STO-11.4, STO-11.13) | 3, 6 |
| S3 | The default of `server.name` (CFG-2.2): the host name, read on the four platforms without `unsafe` and without a new dependency, or a stated other default | 3 |
| S4 | The schemas `ceyx.capabilities` (each field with the version that fills it), `ceyx.event` and `ceyx.design_tokens`; the answer of `GET /me/sessions` and its permission (`own_activity`, ROL-2.5); the values of the device kind of a session and the request header they come from (SGN-4.2, SGN-4.6) | 9, 10, 11a, B2a, B4, C1 |
| S5 | The tokens document of DSG in `contracts/`, every value from the tables of DSG; the palette `ceyx` of DSG-3.1 made again in OKLCH as DSG-3.12 says, its values corrected until `palette` passes, and its sheet approved by the maintainer (DSG "To verify") | 14b, B2a; after C4 for the correction |
| S6 | The texts of every 0.2.0 screen and of every error code of the registry (CON-13.6), in Spanish and English, as catalog keys, in the chapters that own them | B1, B4, B6a |
| S7 | The "To verify" of 0.2.0: SSE read with `fetch` streaming in the three browsers (http); the Keycloak and Ory Hydra points (sign-in), closed with the results of C5; the shortcut table of navigation dated with NAV-10.5 (0.11.0) | Release |
| S8 | The configuration keys 0.2.0 needs and CFG lacks: the listening address, the TLS certificate and key and the opt-in to TLS 1.2 (ADM-8.3), development mode (ADM-8.8), the private key of `private_key_jwt` (SGN-2.3); the names of the steps of `ceyx check` that 0.2.0 brings (ADM-2.3) | 3, 5, 15 |
| S9 | What the browser receives before a session: the installation values the sign-in and notice pages need (brand name, logo, scale and typeface; help address; development mode; default language and locale), as a contract and a route of CON-27, and the routes of the logo and the typeface; how a failed `GET /signin` or `GET /signin/return` reaches the screen of SGN-10.1, with the request identifier and the seconds of "Too many attempts" | 8f, 12b, B4b, B6b |
| S12 | The catalog of base components in the design system, the most used first: button, icon button, toggle button, switch, segmented control (2 to 5 options; more go to a select or chips), tabs, menu button, menu, select, combo box with search, checkbox, radio group, slider (one or two thumbs), date picker, chips, dialog, popover, tooltip, notice. For each: its role and accessible name, keyboard, states (DSG-6.3), sizes (DSG-5.4), its texts, and when to use it rather than its neighbors (a toggle button acts on what is shown; a switch is a setting applied at once; a segmented control picks one of a few). The catalog only grows: a component is added with the version that needs it, and removing or renaming one is a major change | B5, B6a, B7 |
| S10 | The topics of `ceyx.feed_records` (CON-39) for 0.2.0: a session's steps and end, a change of roles; the carriers of `capabilities_changed` and `session_ended` (CON-14.9) | 6c |

### Issues

| Wave | # | Issue | Rules | Files | Depends on |
|---|---|---|---|---|---|
| 1 | 1 | The workspace of 0.2.0: the crates `roles`, `sign_in`, `events`, `images`; their dependencies; empty module files; the Svelte application package with the modules State, Texts, Design layer, Server client, Base components, Router, Shell and the application's entry; the build of the application into the executable; `doors` and `boundaries` brought to the new browser folders | ENG-2.1 (not a 0.2.0 rule) | Manifests, lock files, `crates/*/src/lib.rs`, `browser/package.json`, `browser/src/*/index.ts`, `browser/src/main.ts`, `browser/vite.config.ts`, `scripts/ci/check_doors.py`, `scripts/ci/check_boundaries.py` and their tests | S1 |
| 2 | 2a | CI for the browser application: `format` of the browser code and unit tests of Svelte (#284) | ENG-3.3 (check; not a 0.2.0 rule) | `scripts/ci/` (new files), `ci.yml`, `justfile`, `browser/` (Prettier, its configuration, `vite.config.ts`, one component test) | 1 |
| 2 | 2b | CI for the browser application: `size-budget` of the entry chunk (#285) | ENG-7.4, PRF-3.16, PRF-3.17 | `scripts/ci/` (new files), `ci.yml`, `justfile`, `browser/package.json`, `browser/vite.config.ts` | 1 |
| — | 2c | CI for the browser application: `lint` and the component checker `types` (#286); waits until `typescript-eslint` and `svelte-check` accept TypeScript 7 in a stable version | ENG-3.3, ENG-3.11 (checks) | `scripts/ci/`, `ci.yml`, `justfile`, `browser/package.json`, `browser/eslint.config.js` | 2a |
| 2 | 3 | Configuration: the keys of 0.2.0, their forms and the rules over several keys | CFG-2.1 to CFG-2.4, CFG-3.1 to CFG-3.7, CFG-3.10 to CFG-3.13, CFG-3.15 to CFG-3.17, CFG-3.24, CFG-4.2, CFG-7.6, CFG-7.19, CFG-9.1 to CFG-9.3, CFG-9.5, SGN-2.1, SGN-2.3 to SGN-2.6, SGN-2.10, SGN-2.11, SGN-11.3, ADM-1.5, CFG-1.9, CFG-2.10 to CFG-2.15, CFG-3.25 | `crates/configuration/src/` (but `brand/`) | 1, S2, S3, S8 |
| 2 | 5 | Crypto: JSON Web Keys (RSA, P-256, Ed25519), verifying `RS256`, `PS256`, `ES256` and `EdDSA`, signing the client assertion of `private_key_jwt` | SGN-3.10, SGN-3.11, SGN-2.12 | `crates/crypto/src/` | 1, S8 |
| 2 | 6c | Feeds: the records of S10 in the feed, written and read back (#283) | — (CON-39, of 0.1.0) | `crates/storage/src/feed/record.rs`, `record_read.rs`, `tests/` | 1, S10 |
| 2 | 7 | HTTP client: the calls to the identity provider and their time limits | PRF-4.2, PRF-4.9 | `crates/http_client/src/` | 1 |
| 2 | 14a | Images: the logo read and written again without metadata; the company typeface read (WOFF2) and accepted or refused | ADM-10.2, ADM-10.5, DSG-4.11 | `crates/images/src/` | 1 |
| 2 | T1 | Telemetry: the metrics of 0.2.0, `ceyx_sign_ins_total` and `ceyx_sessions_open` (ADM-6.11), counted by 8f and 8c | — (ADM-6.11, of 0.1.0) | `crates/telemetry/src/` | 1 |
| 2 | B1 | Texts: the catalog per language, the ICU MessageFormat subset, the pseudo-language, one state one text | DSG-9.1, ERR-5.7, ERR-5.10, NAV-1.6 | `browser/src/texts/`, `browser/tests/texts/` | 1, S6 |
| 3 | 4 | Roles: groups to roles, closed by default, the highest role, the groups claim | ROL-1.1 to ROL-1.4, SGN-6.1, SGN-6.2, SGN-6.3 | `crates/roles/src/` | 3 |
| 3 | 6 | Storage: sessions, sign-in attempts and renewal claims sealed and named by digest, key replacement, sessions from memory, the notice after each step; backup and `ceyx storage check` with sealed steps | STO-7.1, STO-7.2, STO-7.6, STO-7.7, SGN-4.12, STO-11.19 | `crates/storage/src/session/`, `crates/storage/src/backup/`, `crates/storage/src/check/` | 3, 6c, S2 |
| 3 | 6b | Feeds: the sign of life every 30 seconds with its hash of roles and keys, "leaving" on stop, and the followers that stop counting a server | STO-7.5, STO-7.8 | `crates/storage/src/feed/` (but `record.rs`), `crates/index/src/follow/` | 3, 6c |
| 3 | 11a | Storage: the person record (`ceyx.person`) as a sequence, changed without an activity record, within its limits | CON-19.9, CON-19.10 | `crates/storage/src/person/` | 1, S4 |
| 3 | 12a | HTTP server: the listening address, TLS 1.3 and 1.2, HTTP/2 and HTTP/1.1, trusted proxies and the client address, the handler interface, the headers of every answer, cookies, the content security policy, compression; the request metrics of 0.1.0 counted | ADM-8.3, ADM-8.4, ADM-8.5, ADM-8.9, ADM-8.12, CON-26.1, CON-26.2, CON-26.3, CON-29.8, CON-30.3 | `crates/http_server/src/` | 3 |
| 3 | 14b | Brand: the color checked when the configuration is read, and its scale derived in OKLCH | ADM-2.5, ADM-10.4, DSG-2.2, DSG-2.5 | `crates/configuration/src/brand/`, `crates/configuration/src/check.rs` | 3, S5 |
| 3 | B4 | Server client: the version header, `Ceyx-Request` (`act` or `auto`), `ceyx.error` read within its limits and its text, one retry of a read, the event stream read with `fetch`, `Last-Event-ID` and its reconnection | CON-13.6, CON-13.12, PRF-5.2, PRF-5.5, CON-33.4 | `browser/src/server_client/` (but `calls/`, `test_server/`), `browser/tests/server_client/` | B1, S4, S6 |
| 3 | B2a | Design layer: the CSS of the door `design/` generated from the tokens document; every value of a 0.2.0 rule a token and the reverse (later groups with their rules) | CON-23.1, CON-23.4, CON-23.5, DSG-1.1, DSG-1.2, DSG-1.3, DSG-2.3, DSG-2.6, DSG-3.1, DSG-4.2, DSG-5.1, DSG-5.2, DSG-5.3, DSG-5.10, DSG-7.1 | `browser/src/design_layer/tokens/`, `browser/scripts/`, `browser/tests/design_layer/tokens/` | 1, S4, S5 |
| 3 | C2 | CI end to end: Playwright in Chromium, Firefox and WebKit inside the pinned container; the checks `image`, `interaction`, `accessibility`; the nightly `full-matrix` | — (TST-2.5 kinds 9 to 11, CIN-1.4) | `.github/workflows/end-to-end.yml`, `.github/workflows/full-matrix.yml`, `browser/tests/end-to-end/` (its harness), `justfile`, `scripts/ci/tests/test_workflows.py` | 2 (same files) |
| 4 | 8a | Sign-in: discovery, the attempt (`state`, `nonce`, PKCE), pushed authorization requests, the return address, the start limit, the audience of the access token | SGN-1.1, SGN-1.4, SGN-2.2, SGN-3.1 to SGN-3.5, SGN-3.19, SGN-5.1 | `crates/sign_in/src/attempt/` | 3, 5, 6, 7, 12a |
| 4 | 12b | Web door: the route table with its routes (static files, the entry document, `/contracts`, `/tokens`, the installation values, the logo and the typeface of S9), the exempt list, the version a client speaks, development mode on the server | CON-1.17, CON-29.2, ADM-8.7, SGN-1.5, CON-43.1, CON-43.2, CON-43.3 | `crates/web_door/src/` (but `sign_in/`, `sign_out/`, `capabilities/`, `me/`, `events.rs`, `health.rs`) | 12a, 14a, 14b, S5, S9 |
| 4 | B2b | Design layer: themes, high contrast, forced colors, densities, widths, Inter, sizes in `rem`, language and formats, reduced motion, no flashing; the brand scale of S9 in place of the blue scale | DSG-1.5, DSG-1.6, DSG-1.7, DSG-2.1, DSG-4.1, DSG-4.7, DSG-4.12, DSG-5.4, DSG-5.6, DSG-7.3, DSG-7.4 | `browser/src/design_layer/` (but `tokens/`), `browser/tests/design_layer/` (but `tokens/`) | B2a, S9 |
| 4 | B4b | Server client: the calls of 0.2.0: the installation values, `/me` and `PATCH /me` (one write every 2 seconds, read again on `STATE_CHANGED`), the sessions, `/capabilities` (asked again on `capabilities_changed`, revalidated by identity), sign-out | — (the browser halves of the rules of 10 and 11b) | `browser/src/server_client/calls/`, `browser/tests/server_client/calls/` | B4, S9 |
| 4 | B5 | Base components: those of the catalog of S12 that the screens of 0.2.0 use; focus ring, focus never covered, focus after removal, hover content, states, empty against error, icons, Escape, reserved combinations, everything without a pointer | DSG-5.5, DSG-5.7, DSG-5.8, DSG-6.1, DSG-6.3, DSG-6.4, DSG-8.1, NAV-10.2, NAV-10.3, NAV-10.6, DSG-10.1 to DSG-10.4 | `browser/src/base_components/`, `browser/tests/base_components/`, `browser/tests/end-to-end/base_components/` | B1, B2a, C2, S12 |
| 4 | C1 | The pull-request preview (CIN-3.6, FLU-6.4): built by the pull request with the test implementation of the Server client and invented data, published by a workflow of `main` to the host the maintainer chose | — (CIN-3.6) | `.github/workflows/preview.yml`, `.github/workflows/preview-publish.yml`, `browser/src/server_client/test_server/` | B4, S4 |
| 4 | C4 | The checks `palette` (with partial color blindness, the APCA contrast as information and the palette sheet of DSG-3.12), `texts`, and styles only from tokens with the CSS of `design/` equal to the tokens document | DSG-1.4, DSG-2.4, DSG-3.2, DSG-3.5, DSG-3.12 | `scripts/ci/check_palette.py`, `scripts/ci/check_texts.py`, `scripts/ci/check_styles.py` and their tests, `ci.yml`, `justfile`, `scripts/ci/tests/test_workflows.py` | 2, C2 (same files); B1, B2a; S5 (first values) |
| 5 | 8b | Sign-in: the ID token validated, the person and its record at sign-in, roles before the session, closed on any doubt | SGN-1.2, SGN-3.6 to SGN-3.9, SGN-3.12 to SGN-3.17, ROL-8.4 | `crates/sign_in/src/id_token/` | 4, 5, 8a, 11a, T1 |
| 5 | B3 | Router: addresses and view transitions | NAV-9.1, NAV-9.2 | `browser/src/router/`, `browser/tests/router/` | B2b |
| 6 | 8c | Sign-in: sessions: identifier, what is kept, ends, use, the checks of every request, several servers and the index per session, the clock and randomness ports | SGN-1.6, SGN-4.1, SGN-4.2, SGN-4.5, SGN-4.8, SGN-4.10, SGN-4.15 | `crates/sign_in/src/session/`, `crates/index/src/session/` | 6, 6b, 8b, 12a |
| 6 | B6a | Shell: the root that composes the screens, the screens of 0.2.0, the bar and the bottom bar, Help, skip link, headings and landmarks, the logo, the development-mode mark, the notice of an HTTP/1.1 connection | NAV-1.1, NAV-1.5, NAV-2.1, NAV-2.3, NAV-6.1, NAV-6.6, ADM-10.3, ADM-8.8, ADM-8.11 | `browser/src/shell/` (but `notices/`, `announce/`, `session/`, `preferences/`), `browser/tests/shell/frame/`, `browser/tests/end-to-end/shell/frame/` | B3, B4b, B5, S9 |
| 7 | 8d | Sign-in: renewal of the access token, one at a time, refusal and failure, the same person, groups at renewal and the record of a change of roles | SGN-5.3, SGN-5.4, SGN-5.5, SGN-6.5, SGN-6.6, ROL-1.7, ROL-8.2 | `crates/sign_in/src/renewal/` | 8c |
| 7 | 8e | Sign-in: sign-out on every server and back-channel sign-out; the handlers of `POST /signout` and `POST /backchannel-logout` | SGN-7.1, SGN-7.2 | `crates/sign_in/src/sign_out/`, `crates/web_door/src/sign_out/` | 8c, 12b |
| 7 | 8f | Sign-in: the handlers of `GET /signin` and `GET /signin/return`: attempt, ID token, roles, session, cookie and the kept path; the page of the return address; failures to the screen as S9 says | SGN-3.18, CON-43.4 | `crates/web_door/src/sign_in/` | 8c, 12b, S9 |
| 7 | 10 | Capabilities: the document for the identity that asks (its 0.2.0 fields), its identity and revalidation, its keeping, its limits, true both ways | CON-12.1, CON-12.3, CON-12.4, CON-12.5, CON-12.9, CON-29.6 | `crates/web_door/src/capabilities/` | 4, 8c, 12b, S4 |
| 7 | 11b | The person: `GET` and `PATCH /me`, the preferences read at sign-in, the sessions list and ending one | CON-19.1, CON-19.6, CON-19.8, SGN-4.6, CON-44.1 to CON-44.4 | `crates/web_door/src/me/` | 8c, 11a, 12b, S4 |
| 7 | 15 | `ceyx check`: the steps of 0.2.0 (the issuer reachable and its discovery valid; the brand), named as S8 says | — (ADM-2.3, of 0.1.0) | `crates/commands/src/check.rs`, `crates/commands/src/check/`, `crates/commands/src/lines.rs` | 8a, 14a, 14b, S8 |
| 7 | B6b | Shell: the sign-in page, "Could not sign in" and the notice screens; the language of the page | SGN-10.1, ERR-1.7, ERR-5.2, ERR-5.5, NAV-6.5 | `browser/src/shell/notices/`, `browser/tests/shell/notices/`, `browser/tests/end-to-end/shell/notices/` | B6a, S9 |
| 7 | B6c | Shell: the live region, the focus and the announcement after a navigation, errors announced, connection lost | NAV-6.2, NAV-6.9, ERR-5.4, ERR-5.6 | `browser/src/shell/announce/`, `browser/tests/shell/announce/`, `browser/tests/end-to-end/shell/announce/` | B6a |
| 8 | 9 | Events: the handler of `GET /events`, the first events, replay, keep-alive, limits, `session_ending`; the streams of a session closed when it ends | SGN-4.3, CON-14.1, CON-14.2, CON-14.5, CON-14.8, CON-14.10, CON-14.11, CON-33.1, CON-33.2, CON-33.3, CON-33.5, CON-14.12 | `crates/events/src/`, `crates/web_door/src/events.rs` | 8d, 8e, 10, S4, S10 |
| 8 | B7 | Preferences: language, formats, theme, contrast, density, motion, the sessions list | DSG-9.2 | `browser/src/shell/preferences/`, `browser/tests/shell/preferences/`, `browser/tests/end-to-end/shell/preferences/` | 11b, B2b, B6a |
| 8 | M1 | The sessions measurement, against the real store of CI | STO-12.12, STO-12.14 | `crates/sign_in/examples/session_load/`, `.github/workflows/storage-load.yml` | 8d |
| 9 | 13 | The composition root: `ceyx serve` (ADM-7.1) with its start-up steps, every handler in the route table, the brand read at start and stored as content, health checks, stopping, nothing else to run; the version becomes 0.2.0 | ADM-6.1, ADM-8.2, ADM-8.6, ADM-10.1 | `crates/ceyx/src/`, `crates/commands/src/` (but `check.rs`, `check/`, `lines.rs`), `crates/web_door/src/routes.rs`, `crates/web_door/src/health.rs`, `crates/http_server/src/version.rs`, the `version` of `Cargo.toml` and `browser/package.json`, `Cargo.lock` | 8f, 9, 11b, 15 |
| 9 | B6d | Shell: the session warning, "Continue", and nothing kept after sign-out | SGN-4.4, SGN-4.7, SGN-7.3 | `browser/src/shell/session/`, `browser/tests/shell/session/`, `browser/tests/end-to-end/shell/session/` | 9, B6c |
| 10 | C3 | The check `security` (TST-2.5 kind 3) on the server of 13 | SGN-1.3 | `.github/workflows/security.yml`, `conformance/security/` | 13 |
| 10 | C5 | Conformance against Keycloak and Ory Hydra in CI (TST-3) | — (the cases of the rules above, against real providers) | `.github/workflows/conformance.yml`, `conformance/identity/` | 13 |
| 10 | D1 | The installation guide, items of 0.2.0 (ADM-9.1, ADM-9.2): the identity provider, the proxy (HTTP/2, event streams without buffering), the keys | — (ADM-9, of 0.1.0) | `docs/installation.md` | 13 |
| 10 | R1 | Release workflow of 0.2.0: the application inside the executable, the container image (minimal, without privileges, read-only, signed, with its bill of materials), the design tokens, `compatibility.json`; in CI on every release a restore of the 0.1.0 backup | ADM-8.1, STO-11.11 | `.github/workflows/release.yml`, `scripts/release/` | 13 |

### Test cases written later

| Case | Rule (row) | Written by |
|---|---|---|
| design-system 30 (`CYX_PERSON_PREFERENCE_INVALID`) | DSG-4.12 (B2b) | 11b |
| design-system 32, 25; navigation 35 | DSG-1.7 (B2b), DSG-5.8 (B5), NAV-6.6 (B6a) | B7 |
| administration 24, 29 | ADM-8.5, ADM-8.12 (12a) | 13 |
| sign-in 21 | SGN-3.2, SGN-3.5 (8a) | 8f |
| sign-in 25 | SGN-4.8 (8c) | B6d |
| sign-in 11 (streams closed) | SGN-7.2 (8e) | 9 |

### Release rows

| # | Step | Who |
|---|---|---|
| R2 | The gates of CIN-4.2: `check_rule_coverage.py --version 0.2.0` passes; every check of CIN-1.4 from 0.2.0 green (`security`, `image`, `interaction`, `accessibility`, `palette`, `conformance` with identity, `full-matrix`) | Specification author |
| R3 | The reference images of 0.2.0 approved (FLU-6.5), the palette sheet of `ceyx` first (DSG-3.12) | Maintainer |
| R4 | The manual checklist TST-2.2 signed, in Spanish and English, for the path "sign-in", and the pass on real phones (TST-3.4) | Maintainer, or whoever they name |
| R5 | `spec/releases/0.2.0.md`: every change of contract, default and rule | Specification author |
| R6 | The tag `v0.2.0` and the release | Maintainer |

### When the maintainer is needed

- Each pull request: merging it, from its page (about 60 in all, one or two minutes each).
- S1: the new dependencies are in a specification pull request; merging it approves them.
- R3, after B6b, B6d and B7 merge (waves 7 to 9): the reference images of the screens of 0.2.0
  in the four appearances and two languages, shown in one pull request; about 30 minutes.
- R4, after wave 10: the checklist of TST-2.2 for sign-in, with NVDA and Firefox and JAWS and
  Chrome on Windows, VoiceOver with Safari on macOS and iOS, TalkBack with Chrome on Android,
  and the pass on real phones; about two hours, by the maintainer or someone they name.
- C1, before wave 4: the host of the previews, which requires sign-in (CIN-3.6); a decision of
  cost asked with options and a recommendation.
- R6: the tag and the release, as for 0.1.0.

### Open points of the specification author

Settled before the issue that needs them: S2 to S10, S12; whether a panel call's framed answers are
compressed (0.4.0); C10: the display names of ROL-1.5 against CFG-3.8 (0.3.0); SGN-5.2 test
case 32 against Accipiter 0.8.0 (0.4.0); whether Ceyx 0.3.0 needs Accipiter for model
validation (RDM-5.32); the pattern values of VIS-14.7 (0.5.0); test case 1 of the workspace
(WSP-1.1) at phone size against EDT-1.7, by which a phone only shows a draft (0.3.0; the maintainer
confirmed on 2026-12-13 that the phone is for viewing, not for editing).

## Plan of 0.1.0 (presented 2026-12-10; revised 2026-12-10, see `lessons.md`)

Each issue is one session; the issues of a wave touch disjoint files and run at once (FLU-4.4,
FLU-4.5). Issues 1 and 1b create every crate of 0.1.0, declare every dependency (each crate on
every lower crate of 0.1.0, except `commands` on `web_door`), declare each module of the plan in
its own empty file, and create the browser package with its tools, so no later issue touches a
manifest, a lock file or a `lib.rs` (a crate's own `lib.rs` is touched only by the one issue of
that crate). No issue uses what an issue of its own wave delivers. The issues of the next wave
are written while a wave runs and start the moment their dependencies merge.

| Wave | # | Issue | Rules | Files | Depends on | State |
|---|---|---|---|---|---|---|
| 1 | 1 | Workspace, toolchain, `justfile`, the dependency-graph test | ENG-2.1, ENG-2.2, ENG-3.1 | Manifests, lock files, `crates/*/src/lib.rs`, empty module files, `browser/` package | — | #4, merged |
| 2 | 1b | The dependencies between the crates of 0.1.0 | ENG-2.1 | `crates/*/Cargo.toml`, `Cargo.lock` | 1 | #12 |
| 2 | 2 | CI: workflows and the checks format, lint, unsafe, size, test, dependencies, dependency-graph, types, spec-structure, platforms, scope, co-author, issue-label, language, red-main | CIN-1, CIN-3 | `.github/workflows/ci.yml`, `guards.yml`, `red-main.yml`, `scripts/ci/`, `justfile`, `clippy.toml` | 1 | #13 |
| 2 | 3 | The error registry and the typed failure | ERR-1, ERR-2, ERR-4, ERR-6.3, CON-13 | `crates/contracts/build.rs`, `crates/contracts/src/error/` | 1 | #14 |
| 2 | 5 | Text: the NFC check | CON-1.12, CNV-4.4 | `crates/text/src/` | 1 | #15 |
| 2 | 8 | Conformance: the case schema and the runner | CFS-1 | `conformance/`, `.github/workflows/conformance.yml` | 1 | #16 |
| 3 | 4 | Clock and randomness | ENG-4.2 | `crates/clock_and_randomness/src/` | 1b, 3 | #24 |
| 3 | 9 | Contracts: strict reading, canonical form, identity, identifiers, size and depth, findings: the part that needs no schema | CON-1.2, CON-1.5, CON-1.6, CON-1.9, CON-1.12, CON-1.13, CON-1.18, CON-1.19, CON-1.21 | `crates/contracts/src/document/` | 3 | #27 |
| 3 | 10 | Schemas 1: the common forms of CON-1.23 and `ceyx.error`; the `contracts` check | CON-1.1, CON-1.11, CON-1.15, CON-1.16, CON-1.20, CON-1.21 | `contracts/`, `scripts/contracts/`, `.github/workflows/contracts.yml` | 2 | #26 |
| 3 | 11 | Configuration: the registry of keys, reading and checking, secrets, the effective configuration (the tables enter with their versions) | CFG-1.1 to CFG-1.4, CFG-1.6, ADM-1.5, ADM-2.1 | `crates/configuration/src/` | 1b, 3 | #28 |
| 3 | 26 | Checks `doors` and `boundaries` (time and randomness) | ENG-1.2, ENG-4.2 (checks) | `scripts/ci/`, `ci.yml`, `justfile` | 2 | #30 |
| 3 | 27 | Checks `rule-coverage` and `error-registry` | TST-1.1, CFS-1.3, ERR-1.2 (checks) | `scripts/ci/`, `ci.yml`, `justfile` | 2, 3, 8, 26 (same files) | #32 |
| 4 | 6 | Crypto: SHA-256, AES-256-GCM sealing, the real randomness source (HMAC enters with the S3 client of Storage, which signs with Signature Version 4; signatures and PBKDF2 with their users) | ENG-7.2, SGN-4.2 and STO-7.6 (sealing) | `crates/crypto/src/` | 4 | #38 |
| 4 | 7 | HTTP client with the time limits of storage (the other calls enter with their users) | PRF-4.6, PRF-4.7, PRF-4.13 | `crates/http_client/src/` | 4 | #40 |
| 4 | 13 | Schemas 2: `ceyx.dashboard`, `ceyx.panel`, `ceyx.intent` (specification work: `contracts/` is in the specification scope) | CON-1.1 (these) | Their files in `contracts/` | 10, 19c, 19d, 19e | #80, #87 |
| 4 | 14 | Schemas 3: edit, check report, change summary, view state, opening, panel request and result, export request (specification work) | CON-1.1 (these) | Their files in `contracts/` | 10, 19d | View state: #88; panel request, opening and export request: #90; change summary: #92; values of a result: #97, #100; edit: #104; check report: #107; panel result: #112 |
| 4 | 15 | Schemas 4: entry, folder, public link, person, activity record, host contracts (specification work) | CON-1.1 (these) | Their files in `contracts/` | 10 | Entry and folder: #120; public link: #124; person and activity record: merged |
| 4 | 17 | Telemetry: the log line, the technical log, nothing secret | ADM-6.3, ADM-6.9, ERR-6.2 | `crates/telemetry/src/` | 4 | #43 |
| 5 | 17b | Telemetry: OTLP export of logs and traces, the port of the calls, the queue and its drops | ADM-6.5, ADM-6.8, ADM-6.9 (OTLP), ADM-6.10, ADM-6.12, ADM-6.13, ADM-6.15, PRF-4.13, PRF-4.14 | `crates/telemetry/src/`, `crates/http_client/src/`, `crates/clock_and_randomness/src/` | 7, 17 | #50 |
| 6 | 17c | Telemetry: the metrics of ADM-6.11 by version, their buckets and their OTLP export | ADM-6.4, ADM-6.11, ADM-6.12 (metrics), ADM-6.14, PRF-6.14 (names) | `crates/telemetry/src/`, the root manifest (feature `experimental_metrics_custom_reader`) | 17b | #54 |
| 4 | 18 | HTTP binding: routes, headers, status codes, cursors | CON-26 to CON-31, CON-20.15, ERR-2.1, ERR-6.1, ADM-6.2 | `crates/http_server/src/`, `crates/web_door/src/` | 4, 9 | #49 |
| 5 | 12 | Storage: the store interface, the local folder and the proof | STO-1.1, STO-1.6, STO-4.1 to STO-4.3, STO-4.9 to STO-4.12, STO-4.15, STO-4.16 | `crates/storage/src/store/` | 4 | #51 |
| 6 | 12a | Storage: the local folder after review: directories flushed, unclear after the link, names that are directories | STO-3.8, STO-4.9, STO-4.11 | `crates/storage/src/store/` (three files) | 12 | #60 |
| 6 | 12b | Storage: the S3 client, Signature Version 4 (HMAC in Crypto), the list reader, the clock of the store, retries | STO-4.5, STO-4.6, STO-4.8, STO-4.12 to STO-4.14, STO-4.17, STO-4.18, PRF-4.12, PRF-5.3, PRF-5.4, PRF-5.7 | `crates/storage/src/store/`, `crates/crypto/src/` | 6, 7, 12 | #52 |
| 7 | 12c | Storage: the credential sources web identity and instance role, and their renewal; the JSON object reader of Contracts; the address of the token service, a parameter of the store until the keys of CFG-5 are registered | STO-4.7, STO-4.19 to STO-4.21, PRF-4.15, PRF-4.16, CFG-5.14 | `crates/storage/src/store/`, `crates/http_client/src/call.rs`, `crates/contracts/src/document/` (one new file, `read.rs`, `mod.rs`) | 12b, 19 (same files of Contracts) | #70 |
| 5 | 19 | The generated Rust types, readers and writers of the contracts (the schema part of strict reading), from the schemas there are; each later schema is generated the same way | CON-1.11 (Rust), CON-1.13 (limits of a schema), CON-1.16, CON-1.26 | `crates/contracts/build.rs` and its modules, `crates/contracts/Cargo.toml`, `crates/contracts/src/generated/`, `crates/contracts/src/document/contract_name.rs` | 10 | #68 |
| 5 | 19d | Maps in the generated reader: `additionalProperties` as a schema and `propertyNames`, for the maps by `id` of `ceyx.view_state` and of `default_view` | CON-1.26 | `crates/contracts/build/` and its test schemas, the tests of `crates/contracts/src/document/tests/` | 19 | #82, merged |
| 5 | 19e | The map helpers of the generated code follow the schemas: no unfulfilled lint expectation with or without a schema holding a map | CON-1.26 | `crates/contracts/build.rs`, `crates/contracts/build/contracts.rs`, `crates/contracts/src/generated/convert.rs` | 19d | #85, merged |
| 5 | 19f | The generator refuses two parts of one schema with the same generated name | CON-1.26 | `crates/contracts/build/`, `crates/contracts/build.rs`, the tests of `crates/contracts/src/document/tests/` | 19e | #89, merged |
| 5 | 19g | The pattern `draft_id` (an `id` or a placeholder `$n`) in the generator and the reader | CON-1.23, CON-1.26 | `crates/contracts/build/`, `crates/contracts/src/document/patterns.rs` and their tests | 19f | #93, merged |
| 5 | 19h | Field names that are Rust keywords written as raw identifiers; `crate`, `self`, `super` refused | CON-1.26 | `crates/contracts/build/`, a test schema and its tests | 19g | #95, merged |
| 5 | 19i | The test of the common forms reads the table of CON-1.23 | CON-1.23 | `scripts/contracts/tests/test_forms.py` | 19h | #102, merged |
| 6 | 19b | The strict reading common to every contract and the canonical form, in TypeScript | CON-1.2, CON-1.5, CON-1.6, CON-1.9, CON-1.12, CON-1.13, CON-1.18, CON-1.19, CON-1.21 (browser) | `browser/src/contracts/`, `browser/tests/contracts/`, `browser/package.json` | 19 | #108 |
| 6 | 19j | The generated TypeScript types and the schema part of the browser's reader, with the values of Accipiter | CON-1.11 (TypeScript), CON-1.26, CON-1.27 (browser) | `browser/src/contracts/`, `browser/scripts/` | 19b | #113, merged |
| 6 | 19k | The browser's writer of typed contracts (canonical form of a typed value, round trip of every example) | CON-1.5, CON-1.18 (browser, typed) | `browser/src/contracts/` | 19j | #118, merged |
| 6 | 19l | The values of Accipiter checked against their columns, in Rust | CON-1.27 | `crates/contracts/src/columns/` | 19c | Not in 0.1.0: planned again with the maintainer, with the milestone that first reads values (0.4.0) |
| 6 | 19m | The values of Accipiter checked against their columns, in the browser | CON-1.27 (browser) | `browser/src/contracts/columns/` | 19k, 19l (same cases) | Not in 0.1.0: as 19l |
| 6 | 19c | One generated reader and writer chosen by contract, used by the tests of every example and test kit, so a new schema needs no code | CON-1.16, CON-1.18, CON-1.26 | `crates/contracts/build/`, `crates/contracts/src/generated/mod.rs`, `crates/contracts/src/document/tests/generated.rs` | 19 | #76 |
| 6 | 16 | Storage: content objects, the step `ceyx.step`, sequences, an unclear create, void steps; the written instant | STO-3.1 to STO-3.11, CON-37, CON-1.12 | `crates/storage/src/sequence/`, `crates/clock_and_randomness/src/instant.rs` | 12a, 12b, 19 | #74 |
| 8 | 16b | Storage: name claims, the folder tree, the order of an act and its time limit | STO-3.12 to STO-3.16 | `crates/storage/src/sequence/` | 16, 20, 22 | Enters 0.3.0 with the library: names, folders and the acts on items are its own |
| 7 | 19n | The contracts `ceyx.feed_records`, `ceyx.server_registration` and `ceyx.activity_group` in the list of contract names, then their schemas (specification) | CON-1.21, CON-39, CON-40, CON-41 | `crates/contracts/src/document/`, then `contracts/` | 15 | Rules: #135, merged; names: #139, merged; schemas: merged |
| 7 | 20 | Feeds and their follower: the writer and registry, following, settling, closing stale feeds, failing closed (the index of items, search and snapshots: STO-5.2, STO-5.4 to STO-5.7, STO-5.12, STO-5.16, enter 0.3.0 with the library) | STO-5 (0.1.0 part) | `crates/storage/src/feed/`, `crates/index/src/follow/` | 16, 15, 19n | Writer: #146, merged; follower: #149, merged |
| 7 | 21 | Drafts | STO-6 | `crates/storage/src/draft/` | 16, 14 | #116, merged |
| 7 | 22 | The activity log chain | STO-8.1, STO-8.6 | `crates/activity_log/src/` | 16, 15, 19n | #147, merged |
| 8 | 23 | Protection: the rights a server needs, names of objects, what a writer to the store can do (cleaning, STO-9, enters 0.3.0 with the library) | STO-2, STO-10 | `crates/storage/src/`, the installation guide | 20, 21, 22 | #175, merged |
| 8 | 11b | Configuration: the keys of 0.1.0, their forms and the rules over several keys; the schema built from the registry | CFG-1.1, CFG-1.7, CFG-1.8, CFG-2.9, CFG-5 | `crates/configuration/src/` | 11 | #154, merged |
| 8 | 24 | Copies, layout, read-only mode and the commands, in parts: 24a read-only mode (ADM-6.6, ADM-6.7, STO-11.3), #152; 24e the commands: arguments, lines, exit codes, `ceyx schema`, `ceyx check` but its layout step (ADM-2.3, ADM-7.2, ADM-7.5 to ADM-7.7), after 11b; 24b `ceyx storage check` (STO-11.1); 24c the layout sequence and rollback (STO-11.2, STO-11.5, STO-11.8); 24d backup and restore (STO-11.4, STO-11.9 to STO-11.12, STO-11.16 to STO-11.18, ADM-7.11, ADM-7.12) | STO-11, ADM-2.3, ADM-6.6, ADM-6.7, ADM-7 | `crates/storage/src/`, `crates/commands/src/`, `crates/ceyx/src/` | 20, 21, 22 | 24a: #152; the store a configuration names: #157; 24e: #155, #164, #173; 24b: #159, #174; 24c: #179, #184; 24d: #183, #184; all merged |
| 9 | 25 | The storage measurement | STO-12 | `crates/activity_log/examples/storage_load/`, `.github/workflows/storage-load.yml` | 23, 24 | Part 1: #187; part 2: #195; the fixes it found: #190, #197, #200; all merged |

The contracts reader (9) needs the NFC check of Text, whose number is higher than Contracts: it
receives the check as a function from its caller, and the composition root wires Text in.

Open points of the specification author, each settled before the issue that needs it:
how the check `contracts` reads the examples of the last release (CON-1.15) without the denied
`git tag`, before the first release; the principles part of TST-1.7 ("a principle cites no rule"): the column "Comes from" of
chapter 5 cites chapters and scenarios;
the bytes of the associated data of a sealed step (SGN-4.2), the form of the key identifier and the key of stored sessions in the configuration (SGN-2.11), settled before the sessions of Storage;
the default of `server.name` (CFG-2.2), the host name, read on the four platforms without `unsafe` and without a new dependency, settled before 0.2.0, whose Health is its only reader;
the health checks (ADM-6.1) need the proof of storage and the index, and enter with the composition root after rows 20 to 24, each metric of ADM-6.11 with the row that counts it;
the table CFG-5 enters 0.1.0 with Storage (12), whose coverage today is 0.3.0; a follow-up of
`ceyx.error` adds `limit` and `findings_omitted` (CON-13.9) once #26 is merged; the schema part
of strict reading (unknown and missing fields, references, version steps, mixed versions: CON-1.2,
CON-1.4, CON-1.14, CON-1.24, CON-1.25) is done by the generated readers (19).

Work of the specification author before the schema issues 13 to 15 (wave 4): every field of
every table of 11.2 to 11.10 gets a type of CON-1.23 and every `object` its fields, so that a schema
is written from its table without a choice; `ceyx.capabilities` and `ceyx.event` (issue 10) first.

## Waiting for the maintainer

- Merging the plan of 0.2.0 (D-37), after pull request #217.
- Then, one at a time, each with options and a recommendation: the target date of 0.2.0 (RDM-8.2);
  the host of the previews (CIN-3.6, before C1); who signs the checklist of TST-2.2 and makes the
  pass on real phones, and with which devices; the container image as an asset of the release
  or in a registry (ADM-8.1, before R1).

## Requests to other modules (in `drafts/`, sent only by the maintainer)

| Request | To | State |
|---|---|---|
| P-1 How a metric adds, in the catalog (RDM-5.3) | Accipiter | Written, not sent |
| P-2 Window calculations, member groups, statement rows, irregular hierarchies (RDM-5.7) | Menura | Written, not sent |
| P-3 Structured filters (RDM-5.8) | Menura | Written, not sent; the escape in `LIKE` is no longer asked (Ceyx uses `CONTAINS`, CON-3.23) |
| P-4 Host contracts: sandboxed frame, request relay, signed statement (RDM-5.11) | Mergus | Written, not sent; to be brought in line with CON-22.3 and CON-22.11 before sending |
| P-5 The needs of RDM-5.17 to RDM-5.30 | Accipiter, Menura | Not written |

## Review mockups (the maintainer's, outside the repository)

Linked at the end of each file of `spec/interface/`.
