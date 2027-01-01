# The laboratory of speed

The same data, the same Accipiter and the same machine each time a speed is measured (PRF-2). A
workspace of its own, with its lock file: no crate of the server depends on it, and nothing here is
ever in the executable or the image. Only `measure/` depends on crates of the server, those it
measures; the fixtures and the laboratory share no code with them, so neither hides a defect of the
other.

| Folder | What it holds |
|---|---|
| `fixtures/` | The fixtures of PRF-2.7 to PRF-2.11, made by code from a fixed seed. Never committed |
| `laboratory/` | The test implementation of Accipiter (PRF-2.12) |
| `measure/` | What `just speed-absolute` measures (PRF-7.3): the laboratory itself, and the fingerprint of the reference map (PRF-1.6) |
| `reference-machine.toml` | The machines on which a budget is judged (PRF-2.1). Of the maintainer |
| `counts/` | The committed counts of instructions (PRF-7.2) and the SHA-256 of each fixture (PRF-2.13). Of the maintainer |

## The commands

    just laboratory        builds the programs in target/perf/release
    just speed-budgets     the counts, against the committed ones: needs valgrind
    just speed-absolute    the times, judged only on the reference machine

`target/perf/release/fixtures describe` says what each fixture holds and its SHA-256,
`fixtures compare perf/counts/fixtures.json` fails when one has other bytes than the committed ones,
as the night runs it on macOS and Windows, and `fixtures definition dashboard_a` prints the
definition of a dashboard.

## How a test uses the laboratory

`just test` and `just coverage` build it and give its path in `CEYX_LABORATORY`. A test of any
crate starts that program, which first writes one line of JSON with its two addresses:

    {"address":"http://localhost:45959","control":"http://localhost:43357"}

| Argument | What it does |
|---|---|
| `--fixtures <name>,<name>` | The fixtures it answers from: `dashboard_a`, `dashboard_b` (these two when nothing is said, ready at once), `reference_table`, `reference_pivot`, `reference_map`. The table and the map take 10 to 30 seconds to be built, and the table 1.5 GB of memory |
| `--port <port>` | The port of Accipiter; a free one when nothing is said |
| `--certificate <file> --key <file>` | HTTPS with that certificate: one that Ceyx trusts, or not. Without them, plain HTTP. HTTP/1.1 and HTTP/2 either way |
| `--with-parent` | It ends when its standard input does, so that no test leaves it running |

It answers the published API of Accipiter 0.9.0: `query`, the status, the cancellation and the
receipt of a request, the sessions with their news, the catalog, the values of a field, the
freshness, the capabilities, the receipt keys and the health checks. A result is found by the
canonical form (RFC 8785) of the member `query`; a query that no fixture has is refused as Menura
refuses one, and no result is ever invented. The batch answers "not available yet", as Accipiter
0.9.0 does: its form is not published. A query without a session may ask one of five time zones:
`America/La_Paz`, which is that of the business, `America/New_York`, `Asia/Tokyo`, `Europe/Madrid`
and `UTC`. Any other name is refused as unknown.

The limits of a person are the defaults of Accipiter, 120 requests a minute and 8 at once, and it
refuses what passes them. A test that asks more says other limits in its case.

## What a case may ask

`PUT /case` at the control address takes a JSON document, in the place of the one before.
`DELETE /case` puts everything as at the start: it forgets the requests, those in course included,
the sessions, the results in the cache and what was seen, and leaves the first receipt key alone. A
case that could do nothing is refused with status 400 and the reason, and changes nothing: a
question no fixture in use has, a fault its function does not do, a code nobody knows without its
class and its status. Every member is optional:

| Member | What it does |
|---|---|
| `failures` | What goes wrong: see below |
| `limits` | `requests_per_minute`, `concurrent_requests`, `timeout_seconds`, `max_rows`, `max_result_bytes`: what the capabilities say; the first two are also enforced |
| `people` | By the subject of the access token: `token`, the one expected of that person, after which any other token is refused; `hidden`, the references its catalog does not have. A token that is no JWT is of `anybody` |
| `stopped` | Nothing listens at the address of Accipiter, from an instant after the answer; `false` brings it back at the same address |
| `not_ready` | `/readyz` answers 503 |
| `accipiter_version`, `model`, `manifest_id` | The version it says it has, the active model and the current publication; a session that pinned others has news |
| `receipt_key` | The number of the test key that signs from now on, from 0: a new number turns the keys, and those before stay published with their end. A case that names none leaves the one in force; one that names a replaced key is refused |
| `revoked_receipt_keys` | By the number of a key, the instant from which it is revoked |
| `members` | By function, members added to its document, or put in the place of its own. Not of a query, a receipt or an answer without a document |
| `receipt_members` | The same for every receipt of a query, before it is signed |

A failure names its function by its identifier in Accipiter's description of the API
(`operation`), and may name a `question` by its name in the fixtures (`p_kpi_01/value`), a
`person` and how many `times` it happens. Its `fault` is one of these:

| `fault` | What happens |
|---|---|
| `"wrong_signature"` | The receipt names a published key, and another one signed it |
| `"changed_value"` | The last value of the first row is not the one the receipt signs |
| `"cut"` | The answer stops in the middle, without its end, and has no receipt |
| `{"silence": 30000}` | Nothing is sent for those milliseconds in the middle of the answer, which then goes on |
| `{"slow": 250}` | The answer starts those milliseconds later |
| `"unreachable"` | The connection is closed without an answer |
| `{"refusal": {"code": "ACC_LIM_RATE", "retry_after_seconds": 2}}` | Any code of Accipiter's registry, with its class, its status and its message. A code nobody knows says also its `class` and its `status` |

    {"failures": [{"operation": "receiptKeys", "times": 1, "fault": "unreachable"}]}

`GET /seen` says the requests of each function by person, the most of each person at once, those
the limits refused, those the caller left or cancelled, and how many had a token that was not
expected. Its `running` has the identifier of each query in course and its person, so a test can
cancel one that has not started to answer. A query that is cancelled frees its place at once: its
answer is `ACC_REC_CANCELLED`, or stops without its end when it had started, and it has no receipt.
No token is ever kept there or printed.

## What it is made from

`laboratory/accipiter/` holds what Accipiter 0.9.0 publishes: the example of its capabilities, and
its registry of codes with their classes and messages. The vectors of its fingerprint, in
`fixtures/src/tests/accipiter/`, are its own. The keys are test keys, made from texts of the source.
