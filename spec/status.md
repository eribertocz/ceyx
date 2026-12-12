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

## Where the work stands (2026-12-12)

- Milestone 0.1.0: every row of the plan below is merged or running, except 16b (moved to
  0.3.0) and 19l and 19m (not in 0.1.0, see their rows). The release gate
  (`check_rule_coverage.py --version 0.1.0`, CIN-4.2) failed on 2026-12-12 for 79 rules of
  `coverage/0.1.0.md`. With the maintainer's approval (2026-12-12), 59 of them moved in
  `coverage/sections.md` to the version that builds them, and 8 are covered by a check of CI or
  a review. Three more moved with the same approval: CON-13.12 to 0.2.0, where a reader of
  `ceyx.error` arrives, and ADM-7.3 and STO-11.12 to 0.13.0, where `ceyx install`, the command of
  their test cases, arrives. The 9 left are closed by two issues: #195 (STO-12.8, STO-12.11,
  STO-12.13) and the tests of STO-1.2, STO-1.3, STO-1.4, STO-1.7, STO-1.8 and CON-13.9. 0.1.0 is
  released when the gate passes.
- Next milestone: 0.2.0 (`roadmap.md`, RDM-2). Its plan is written here and approved by the
  maintainer before any of its issues is created (D-37).
- Rule of the maintainer (2026-12-12): no issue, pull request or branch is created outside the
  plan the maintainer approved. Anything else is first proposed to the maintainer, with a
  recommendation, and created only after their yes (`lessons.md`, Authorization).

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

Nothing.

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
