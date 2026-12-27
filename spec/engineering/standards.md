# 22. Engineering standards

The rules the code of Ceyx must meet. They are Accipiter's, kept under the same identifiers
where they are the same, so that one implementer works the same way in both repositories;
the rules for the browser application are added. Each rule names the check that enforces it;
the checks are those of CIN-1.4.

## ENG-1 One responsibility, behind doors

- **ENG-1.1.** One responsibility per crate, module, file and function (server), and per
  module, file and function (browser).
- **ENG-1.2.** Every library sits behind one door: a Ceyx module that is the only one
  allowed to import it. The doors are the table of 9.2; the foundation libraries 9.2 names are
  the only exemption. Replacing a library changes only its door. The check `doors` rejects an
  import outside its door, in Rust and in TypeScript.
- **ENG-1.3.** Only the Accipiter client names Accipiter; only Storage names the store; only
  the engines name a chart library; only the map door names the map libraries (8.5, 8.6).
  Checked by `doors`.
- **ENG-1.4.** The logic of the browser application (planning what to ask, view state, edit
  operations, formats, scales, layout) is plain TypeScript that does not import the
  framework; the framework only draws. Checked by `doors`.

## ENG-2 Dependencies point one way

- **ENG-2.1.** The modules of the server and of the browser application have the total order
  of 8.7: a module uses only modules with a lower number in 8.5 or 8.6, and the three further
  limits of 8.7 hold. The check `dependency-graph` reads the dependency graph of both and fails
  on any other arrow, on a cycle and on a module that has no number.
- **ENG-2.2.** The order is data of the repository (`architecture/order.toml`), equal to the
  tables of 8.5 and 8.6; the check fails when they differ.

## ENG-3 Code quality

| ID | Rule | Check |
|---|---|---|
| ENG-3.1 | Server: no unsafe code, in any crate | `#![forbid(unsafe_code)]` |
| ENG-3.2 | Server: no `unwrap`, `expect` or `panic!` outside tests; every failure is a typed error with a code of the registry (ERR-1.1) | Lints as errors |
| ENG-3.3 | Clean format and lints: `rustfmt` and `clippy` pedantic; Prettier and the linter of 9.8; warnings are errors | CI |
| ENG-3.4 | Every public item is documented: what it does and its errors | `missing_docs`; lint on exported items |
| ENG-3.5 | Size: a function has at most 50 lines and a code file at most 400, tests not counted. Only the maintainer approves an exception, in `size-exceptions.toml`; no file exceeds 600 lines | CI |
| ENG-3.6 | Names are full English words that state intent | Review: a word that is not a full English word, a term of the glossary or a standard abbreviation it lists is refused |
| ENG-3.7 | No dead code and no commented-out code | Lints and review |
| ENG-3.8 | Invalid states cannot be represented: enums, newtypes and tagged unions, not strings and loose flags | `lint`: a closed list of a contract is a generated enum, never a string (`contracts`); more than two boolean fields in a type or boolean parameters in a function are errors; a public function takes no bare string or integer where a newtype of the contracts exists; review judges the rest |
| ENG-3.9 | No global mutable state and no hidden effects | Review; lint |
| ENG-3.10 | A secret, a token, a ticket or a result value is never printed: the types that hold them show nothing when printed | Review and test |
| ENG-3.11 | Browser: TypeScript in strict mode; no `any`, no non-null assertion, no suppression comment without a written reason on the same line | Compiler and lints as errors |
| ENG-3.12 | Browser: text reaches the page only as text. No API that reads a string as markup or code is used anywhere (PRI-16) | Lint as error; content security policy test |
| ENG-3.13 | Browser: no value of a result is written to any storage of the browser, to the address or to a log (8.1) | Lint on storage APIs; test |
| ENG-3.14 | Browser: every text a person reads comes from the text catalog (ENG-3.17); no sentence is written in code | Lint; `texts` |
| ENG-3.15 | Browser: a color, a size, a typeface or a duration is always a design token, never a literal (10.1) | Lint on style values |
| ENG-3.16 | Browser: every interactive element is a native control or a component of the design system, reachable and usable by keyboard (10.1) | Lint; keyboard tests |
| ENG-3.17 | Texts are messages keyed by stable dotted identifiers (`area.screen.name`), one catalog per language, in a closed subset of ICU MessageFormat 1: plain arguments, `plural` and `select`. No sentence is built by joining pieces. A count uses `plural` with every category of the language; a list uses `Intl.ListFormat`; a range of dates uses `formatRange` of `Intl.DateTimeFormat`; a number or a date inside a message is formatted first by the one rule of DSG-4.5. A name of the model or of an author is inserted only as a quoted or colon-separated label and is never inflected ("Drill down · City: 14"). An error code has one message key (ERR-1) | `texts` fails on: a key missing in a language; placeholders that differ between languages; a missing plural category; a key no code uses; a code that uses no key; a text equal to the English one in another language without an entry in `texts-same.txt` |
| ENG-3.18 | Browser: heavy work stays off the main thread, and no task on it lasts more than the limit of PRF-3.26; the work PRF-3.26 names runs in the module Background work | `speed-absolute` (PRF-7.3); lint that forbids decoding a result outside Background work |

## ENG-4 Determinism

- **ENG-4.1.** Same input, same clock and same randomness give byte-identical output: the
  planner's queries, stored documents, exports, the completion of an intent, the check
  report, on the four platforms.
- **ENG-4.2.** The server reads the time and generates randomness only through the port
  Clock and randomness (8.5). The port offers wall time, monotonic time, waiting (sleep,
  interval, time limit) and random bytes; a test implementation makes all four controllable.
  Every timer, time limit, random delay, identifier and nonce that Ceyx's own code needs comes
  from it: `tokio` timers and the generation of `uuid` version 7 are used only inside the port.
  Exempt, by name, are the internals of three libraries, which Ceyx's code cannot reach: `rustls`
  with `aws-lc-rs` (certificate times, the randomness of TLS and of the keys and nonces the
  door Crypto asks it to make), `hyper` (its connection timers) and `opentelemetry_sdk` (the
  start and end times it writes on the points of a metric). The times of a log record and of a
  span, and the identifiers of traces and spans, come from the port. The browser logic takes time
  and randomness as arguments; only the Shell and the Server client read them. Checked by
  `boundaries`.
- **ENG-4.3.** No output depends on the order of an unordered collection. Every list that
  is delivered has an order defined in this specification.
- **ENG-4.4.** Numbers that are data are never held in binary floating point, on the server
  or in the browser's logic (PRI-2, CON-1.9); drawing may convert to place a mark, never to
  show a figure.
- **ENG-4.5.** Exact decimal arithmetic, for the four calculations of PRI-2, has one rule. A
  difference is exact, at the larger scale of its two inputs. A division (percentage difference,
  percentage of one over another) is computed after the multiplication by 100, to a scale of
  the larger input scale plus 6, rounded half to even. If the result does not fit in 38 digits
  at that scale, the scale is lowered, never below the larger input scale, until it fits; if it
  still does not fit, the value is not computed. A denominator of zero gives no value: the
  place says "no basis for comparison". A negative base gives no percentage: only the
  difference is shown (KPI-1.3). A rank compares exact values and never rounded ones. A value
  that was not computed leaves as "not computed" with its reason (`no_basis`, `negative_base`,
  `overflow`; CON-10.6), never as zero, as empty or as a rounded figure.

## ENG-5 Testing

| ID | Rule |
|---|---|
| ENG-5.1 | Every rule has at least one test with its identifier in the name (`pvt_2_4_...`), or a conformance case; the exempt prefixes and the check each has instead are TST-1.7 |
| ENG-5.2 | The tests of a rule are written before the code and fail first |
| ENG-5.3 | Unit tests live next to the code; conformance cases in the conformance suite (CFS-1) |
| ENG-5.4 | The core is tested with test implementations of the interfaces; concrete components against the real neighbors of TST-3 |
| ENG-5.5 | A defect fix adds a test that fails without the fix |
| ENG-5.6 | Property tests cover determinism (ENG-4), the planner (same panel, same queries), edits and their inverses (CON-5.7), canonical form and round trip (CON-1.18), and the filter writer with hostile values (CON-3.7), each from the version that builds its subject. Each subject has a test named `eng_5_6_<subject>_…` that `rule-coverage` finds; a property test runs at least 10 000 cases in `test` and prints its seed when it fails, and that seed becomes a fixed case |
| ENG-5.7 | Every rule of 10.x that describes something visible has an image test or an interaction test in a real browser |
| ENG-5.8 | Every public function of the Contracts module has an example in its documentation from 0.2.0, and of the doors of Text, Crypto, Configuration, Roles, Limits, Images and Archive from 0.4.0; `test` runs the examples (`cargo test --doc`), and a public function of those modules without an example fails `lint` |
| ENG-5.9 | Threats are mapped: `spec/architecture/threat-model.md` lists the assets, the trust boundaries and their attackers, and, for each route of CON-26 of the version, its threats, the rule that defends it and the case of `security` that attacks it. `spec-structure` fails when a route of the version has no row |

## ENG-6 Decisions and changes

- **ENG-6.1.** Architectural decisions are numbered documents in `spec/decisions/`.
- **ENG-6.2.** A behavior this specification does not define is a specification defect: it
  is reported and decided, never invented in code.
- **ENG-6.3.** A refactor and a behavior change never share a commit.
- **ENG-6.4.** A function is done only when all its tests pass and its quality bar is met.
  There are no patches: a defect is fixed at its cause.

## ENG-7 Dependencies

- **ENG-7.1.** A dependency is added only if it is on the approved list (`deny.toml` for
  Rust, `browser-dependencies.toml` for the browser application and its tools), which belongs
  to the maintainer (FLU-9.1). The rule for approving one is 9.1, with its four conditions, and
  the library gets its door in 9.2 in the same specification pull request. Checked by
  `dependencies`.
- **ENG-7.2.** One cryptographic library on the server (`aws-lc-rs`), used only through the
  door Crypto. No cryptographic primitive is written in Ceyx: no hash, cipher, signature, key
  derivation or random generator. Ceyx writes only the protocol compositions listed in 9.3.1,
  each tested against the vectors of its standard, and the public fingerprint algorithm of
  Accipiter (RCT-2.3), which arranges calls of the library and is tested against Accipiter's
  own cases. In the browser, cryptography is the platform's Web Crypto only. Checked by
  `dependencies` (one cryptographic library) and `doors`.
- **ENG-7.3.** Versions are pinned with lock files; the build uses them exactly. Nothing is
  loaded at run time from another origin (8.8).
- **ENG-7.4.** The size of the browser application is a budget per chunk, and a chunk is
  loaded only when it is needed. The budgets and the loading rule are PRF-3.16 to PRF-3.25;
  `size-budget` measures them on every pull request and a change that goes over fails.

- **ENG-7.5.** **A program that comes from outside is checked before it is opened or run.** Whatever
  CI or the release downloads to run has its SHA-256 in the repository, compared before it is
  unpacked, installed or run; when it differs, the job stops. This holds for a package of `npm`,
  `pip` and Cargo (its lock file has the hash), an image and an action (named by digest and by
  commit), a tool of Cargo that no lock file names, such as `just` (its package is downloaded,
  compared, unpacked and built from there), and the Rust toolchain (the manifest of its version,
  which holds the hash of each part). What the image of the runner already brings is outside this rule.
  A program from a release of another module, or of an earlier Ceyx from 0.4.0, also has its
  signature verified.

  **Where a SHA-256 written by hand comes from** is said in a comment beside it. When its publisher signs a list of
  checksums, it is taken only from that list, once its signature is verified, and the comment says
  of which release, on which day and with which command. When nobody publishes a signed list, the
  comment says that, where the value was obtained, on which day and how. A lock file needs no comment.

  **One exception:** the packages of Ubuntu that `apt` installs have no SHA-256 here, because `apt`
  verifies the signature of its repository. Any other exception is written in this rule first.

## ENG-8 Never

- **ENG-8.1.** Never commit secrets, generated files or commented-out code; never weaken a
  check (no disabled lint, skipped test, widened list or retried flaky test); never touch a
  file the issue does not list; never print or store a token, a ticket, a credential or a
  result value. Checked by `scope`, `lint` and review (FLU-9.2).

## Errors

This chapter defines no error code. A check that fails stops a pull request; it is not an
answer of Ceyx.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A chart library imported outside its door | The check fails | ENG-1.2 |
| 2 | The framework imported from the logic | The check fails | ENG-1.4 |
| 3 | The system time read outside the clock port | The check fails | ENG-4.2 |
| 4 | A file of 401 lines without an exception; of 601 with one | CI fails in both | ENG-3.5 |
| 5 | A string set as markup | The lint fails | ENG-3.12 |
| 6 | A literal color in a style | The lint fails | ENG-3.15 |
| 7 | A sentence written in code | The lint fails | ENG-3.14 |
| 8 | A result value written to the browser's storage | The test fails | ENG-3.13 |
| 9 | A token printed for debugging | Shows nothing | ENG-3.10 |
| 10 | The planner run twice, on two platforms | Identical bytes | ENG-4.1 |
| 11 | A module that uses a module with a higher number in 8.5 | `dependency-graph` fails | ENG-2.1 |
| 12 | A module added to the code without a number | `dependency-graph` fails | ENG-2.1, ENG-2.2 |
| 13 | `serde` imported in any module; `serde_json` imported outside Contracts | Passes; `doors` fails | ENG-1.2 |
| 14 | An identifier `usr_cnt` in a pull request | The review refuses it and asks for full words | ENG-3.6 |
| 15 | A function with three boolean parameters | The lint fails | ENG-3.8 |
| 16 | A message with a count and no `plural`; a placeholder present only in Spanish; an unused key | `texts` fails on each | ENG-3.17 |
| 17 | "and 1 more" / "and 37 more" in Spanish and English | The right plural form in each language | ENG-3.17 |
| 18 | A `tokio` timer created outside the port; a `uuid` generated outside the port | `boundaries` fails on each | ENG-4.2 |
| 19 | A session expiry tested with the test clock moved 2 hours | The session ends without waiting | ENG-4.2 |
| 20 | 1 divided by 3 as a percentage, inputs of scale 2 | 33.33333333 (scale 8), marked "calculated in Ceyx" | ENG-4.5 |
| 21 | Two quotients whose dropped digits are exactly a half, after a last kept digit of 2 and of 3 | The last kept digits are 2 and 4 (half to even) | ENG-4.5 |
| 22 | Percentage difference against a base of 0; against a base of −40 | "No basis for comparison"; only the difference | ENG-4.5 |
| 23 | A quotient that needs more than 38 digits even at the input scale | Not computed, reason `overflow`; never a rounded figure | ENG-4.5 |
| 24 | A dependency absent from the approved list | `dependencies` fails | ENG-7.1 |
| 25 | A SHA-256 written in Ceyx; `aws-lc-rs` imported outside Crypto | Review refuses; `doors` fails | ENG-7.2 |
| 25a | The package of `just` or of `wrangler`, one byte changed; the archive of `ornis` with its SHA-256 and the signature of another workflow | The job stops before it is unpacked, each time | ENG-7.5 |
| 25b | A SHA-256 written by hand without the comment of its origin | `ci-scripts` fails | ENG-7.5 |
| 26 | A result decoded on the main thread | The lint fails | ENG-3.18 |
