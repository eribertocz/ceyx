The way of a figure through the server: the dashboard opens, its panels ask, each receipt is verified and the answers arrive in frames as soon as each is ready.

Paired branch `spec/health-accipiter` (CIN-3.11): the member `accipiter` of `ceyx.health`, in the table of CON-67.5, with its schema, examples and test kit. `panel_types` of `ceyx.capabilities` (CON-12.12) has its schema on `main` already; here it gets its value.

## Version and specification file

0.5.0, the area "Viewing" (plan of 0.5.0 in `spec/status.md`). `spec/contracts/viewing.md`, `spec/contracts/http.md`, `spec/engineering/performance.md`.

## Rule IDs

- CON-9.1, CON-9.5, CON-9.6, CON-9.10, CON-9.11, CON-9.13, CON-9.14, CON-9.15, and what the server does with CON-9.12 and CON-9.16.
- CON-10.1 to CON-10.5, CON-10.9, CON-10.13.
- CON-14.3, CON-14.7, CON-14.9, CON-15.6, CON-29.9, CON-30.4, CON-32.1, CON-32.6.
- STO-7.9, ADM-4.3, ADM-6.16, CON-12.10, and `accipiter.version` and `panel_types` of CON-12.12.
- RCT-2.5 (the activity record and the line of the log), ERR-3.2 (its line and its metric), ERR-3.3, and the metrics of Accipiter and of the receipts of ADM-6.11.
- SGN-5.2, SGN-5.6, and the wait of SGN-5.7 at sign-in and at renewal; CON-19.7 (the visit is recorded, and `previous_visit` answered).
- PRF-3.15, PRF-4.11, PRF-6.18, PRF-6.19.

## Read

- `spec/02-principles.md`
- `spec/contracts/viewing.md`: CON-9
- `spec/contracts/results.md`: CON-10
- `spec/contracts/service.md`: CON-12, CON-14
- `spec/behavior/receipt.md`: RCT-2
- `spec/behavior/errors.md`: ERR-3, ERR-6
- `spec/contracts/http.md`: CON-27, CON-29, CON-30, CON-32
- `spec/contracts/activity.md`: CON-15
- `spec/behavior/storage.md`: STO-7
- `spec/behavior/administration.md`: ADM-6
- `spec/engineering/performance.md`: PRF-1, PRF-3, PRF-4, PRF-6
- `spec/engineering/standards.md`
- `spec/behavior/sign-in.md`: SGN-5
- `spec/contracts/person.md`: CON-19
- `spec/contracts/administration-routes.md`: CON-67.5

## Files

- `crates/viewing/`
- `crates/events/`
- `crates/sign_in/`
- `crates/web_door/src/sign_in/`
- `crates/web_door/src/me/`
- `crates/storage/src/person/`
- `crates/ceyx/src/server/renewing/`
- `crates/http_server/` (an answer in frames, CON-32.1)
- `crates/contracts/`
- `contracts/` (from the paired branch, unchanged)
- `perf/measure/`, `scripts/ci/check_speed.py` (only the lines of `BUDGETS` of PRF-1.5 and PRF-1.6)
- `crates/storage/src/session/`
- `crates/web_door/src/viewing/`
- `crates/web_door/src/capabilities/`
- `crates/activity_log/src/record/recorder.rs`, `crates/activity_log/src/record/tests/receipts.rs` (new)
- `crates/activity_log/src/record/tests/mod.rs` (the record `receipt_failed`)
- `crates/ceyx/src/server/door.rs`
- `crates/ceyx/src/server/asker.rs`
- `crates/web_door/src/events.rs`
- `crates/web_door/src/health.rs`
- `crates/web_door/src/admin/health.rs`
- `crates/web_door/src/routes.rs`
- `crates/web_door/src/route_check.rs`
- `crates/web_door/src/door.rs`
- `crates/web_door/src/lib.rs`
- `crates/web_door/src/tests/`
- `crates/ceyx/src/server/viewing/`
- `crates/ceyx/src/server/mod.rs`
- `crates/ceyx/src/server/shared.rs`
- `crates/ceyx/src/server/handlers.rs`
- `crates/ceyx/src/server/health.rs`
- `crates/ceyx/src/server/library_events.rs`
- `crates/ceyx/src/server/tests/` (of `readiness.rs`, only the routes that get their handler here)
- `conformance/security/test_viewing.py`
- `conformance/security/observed_life.py` (the metrics that are recorded from here on)
- `conformance/security/test_isolation.py`, `conformance/security/isolation.py` (the search by names of the model, CON-16.15)
- `docs/installation.md` (Accipiter: its address, its version and the limits it must give, ADM-9.1; a lane whose `queue_wait_seconds` is above 10 makes a query end before its time, PRF-4.4)
- `coverage-floors.toml` (only the lines of `viewing`, `events`, `sign_in`, `storage`, `web_door`, `activity_log`, `http_server`, `contracts` and `ceyx`)
- `Cargo.lock` (only the foundation libraries of the workspace that `viewing` now names, technology 9.2)

If another file must change, stop and say why in this issue.

## Reference images

None: no screen changes.

## Acceptance criteria

1. Every rule ID above has a test whose name contains its identifier, or a conformance case that names it; every row of their "Test cases" tables that speaks of this area is a test.
2. The first answer of a call does not wait for the last: a test with one slow query sees the others before it.
3. A panel whose receipt is refused shows no figure and its neighbors do; the bytes sent before the verdict never reach the drawing (CON-32.5 is the browser's half).
4. Closing the call, cancelling one ask, the end of the session and the 120 s of PRF-4.11 each cancel in Accipiter what was asked, and leave no task and no memory held.
5. An opening started on one server goes on in another, and an `open` of another person answers as one that does not exist, in the same time.
6. PRF-1.5 is measured by `just speed-absolute` and passes on the reference server; the figures are in the description.
7. The server is "not ready" until Accipiter answered once, and becomes ready by itself.
8. A cancelled ask gets no frame more, is not counted in `end`, and gives back its place among the four open streams (CON-32.2, case 41 of HTTP).
9. `ceyx.health` says the state of Accipiter, its version and whether it is inside the matrix (ADM-3.12).

## Must not do

- Store or log a result (CON-10.3).
- Verify a receipt after its rows were handed over.
- Write a token, a ticket or a result value in a log, a trace, an error or an address.

## Depends on

"Accipiter client", "Receipt check", "Delivery" and "Overload". It takes the plan of the queries by the port of "Shapes"; the real planner is joined to it by the second of the two that merges.

## Wave

3, in parallel with "Planner", "Publishing" and "The folder trees".

---
_Generated by [Claude Code](https://claude.ai/code)_
