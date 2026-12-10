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

## Where the work stands (2026-12-09)

- The specification is complete and merged in `main` (pull request 1, 2026-12-09).
- Roadmap approved (D-30). The repository files of FLU-15.1 are merged (pull request 2). Milestone 0.1.0: plan below, waiting for approval.
- An end-to-end audit (D-35) and a cross-review by area (D-36) were made before the pull
  request.

## Plan of 0.1.0 (presented to the maintainer, 2026-12-10)

Each issue is one session; the issues of a wave touch disjoint files and run at once (FLU-4.4,
FLU-4.5). Issue 1 creates every crate of 0.1.0 with every dependency it needs, declares each
module of the plan in its own empty file, and creates the browser package with its tools, so no
later issue touches a manifest, a lock file or a `lib.rs`. Crates are `crates/<module>` with the names of
`architecture/order.toml`.

| Wave | # | Issue | Rules | Files | State |
|---|---|---|---|---|---|
| 1 | 1 | Workspace, toolchain and `justfile`: the 14 crates of 0.1.0 and the composition root `ceyx` empty, every dependency declared and locked, lint and format configuration, the dependency-graph test | ENG-2.1, ENG-2.2, ENG-3.1 | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `justfile`, `crates/*/Cargo.toml`, `crates/*/src/lib.rs`, the empty module files, `browser/package.json`, its lock file and `tsconfig.json`, `tests/` | #4, session started 2026-12-10 |
| 2 | 2 | CI workflows and the guard checks: format, lint, test, size, unsafe, dependencies, spec-structure, scope, co-author, issue-label, language | CIN-1, CIN-3 | `.github/workflows/`, `scripts/ci/` | Not created |
| 2 | 3 | The error type and the registry | ERR-1, ERR-2, ERR-4, ERR-6, CON-13 | `crates/contracts/src/error/` | Not created |
| 2 | 4 | Clock and randomness | ENG-4.2 | `crates/clock_and_randomness/src/` | Not created |
| 2 | 5 | Text: the NFC check | CON-1.12 (text) | `crates/text/src/` | Not created |
| 2 | 6 | Crypto: hashes, HMAC, AES-256-GCM sealing | ENG-7.2 | `crates/crypto/src/` | Not created |
| 2 | 7 | HTTP client with the time limits | PRF-4.6, PRF-4.7 | `crates/http_client/src/` | Not created |
| 2 | 8 | Conformance: the case schema and the runner | CFS-1 | `conformance/` | Not created |
| 3 | 9 | Contracts: strict reading, canonical form, identity, identifiers, limits, findings | CON-1.2 to CON-1.19, CON-1.24, CON-1.25 | `crates/contracts/src/document/` | Not created |
| 3 | 10 | Schemas 1: common forms, `ceyx.error`, `ceyx.capabilities`, `ceyx.event`; the `contracts` check | CON-1.1, CON-1.11, CON-1.15, CON-1.16, CON-1.20, CON-1.21 | `contracts/`, `scripts/contracts/` | Not created |
| 3 | 11 | Configuration: the file, `ceyx.config.schema.json`, secrets, refusal to start | CFG-1, ADM-1.5, ADM-2 | `crates/configuration/src/` | Not created |
| 3 | 12 | Storage: local folder and S3 client, "create only if absent", the proof of the store | STO-1, STO-4 | `crates/storage/src/store/` | Not created |
| 4 | 13 | Schemas 2: `ceyx.dashboard`, `ceyx.panel`, `ceyx.intent` | CON-1.1 (these) | `contracts/schemas/` and `contracts/examples/` of these | Not created |
| 4 | 14 | Schemas 3: edit, check report, change summary, view state, opening, panel request and result, export request | CON-1.1 (these) | Their files | Not created |
| 4 | 15 | Schemas 4: entry, folder, public link, person, activity record, host contracts | CON-1.1 (these) | Their files | Not created |
| 4 | 16 | Storage: objects, steps, sequences and how an act is decided | STO-2, STO-3 | `crates/storage/src/sequence/` | Not created |
| 4 | 17 | Telemetry and health: logs, traces, metrics, nothing secret | ADM-6.1 to ADM-6.5, ERR-6 | `crates/telemetry/src/` | Not created |
| 4 | 18 | HTTP binding: routes, headers, status codes, cursors | CON-26 to CON-31, CON-20.15 | `crates/http_server/src/`, `crates/web_door/src/` | Not created |
| 5 | 19 | Generated Rust and TypeScript types from the schemas | CON-1.11 | `crates/contracts/src/generated/`, `browser/src/contracts/`, `scripts/generate/` | Not created |
| 5 | 20 | Feeds and the index | STO-5 | `crates/index/src/`, `crates/storage/src/feed/` | Not created |
| 5 | 21 | Drafts | STO-6 | `crates/storage/src/draft/` | Not created |
| 5 | 22 | The activity log chain | STO-8.1 | `crates/activity_log/src/` | Not created |
| 6 | 23 | Cleaning and protection | STO-9, STO-10 | `crates/maintenance/src/` | Not created |
| 6 | 24 | Copies, layout, read-only mode and the commands | STO-11, ADM-6.6, ADM-6.7, ADM-7 | `crates/commands/src/` | Not created |
| 7 | 25 | The storage measurement | STO-12 | `perf/storage/`, its workflow | Not created |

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
