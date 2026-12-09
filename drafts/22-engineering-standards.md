# 22. Engineering standards (level 3, approved 2026-12-09 under D-26)

The rules the code of Ceyx must meet. They are Accipiter's, kept under the same identifiers
where they are the same, so that one implementer works the same way in both repositories;
the rules for the browser application are added. CI enforces most of them (24).

## ENG-1 One responsibility, behind doors

- **ENG-1.1.** One responsibility per crate, module, file and function (server), and per
  module, file and function (browser).
- **ENG-1.2.** Every library sits behind one door: a Ceyx module that is the only one
  allowed to import it (D-2). Replacing a library changes only its door. A check rejects an
  import outside its door, in Rust and in TypeScript.
- **ENG-1.3.** Only the Accipiter client names Accipiter; only Storage names the store; only
  the engines name a chart library; only the map door names the map libraries (8.5, 8.6).
- **ENG-1.4.** The logic of the browser application (planning what to ask, view state, edit
  operations, formats, scales, layout) is plain TypeScript that does not import the
  framework; the framework only draws (D-2).

## ENG-2 Dependencies point one way

The directions of 8.7, for the server and for the browser. A test reads the dependency
graph and fails on a cycle or on an arrow against the direction.

## ENG-3 Code quality

| ID | Rule | Check |
|---|---|---|
| ENG-3.1 | Server: no unsafe code, in any crate | `#![forbid(unsafe_code)]` |
| ENG-3.2 | Server: no `unwrap`, `expect` or `panic!` outside tests; every failure is a typed error with a code of the registry (ERR-1.1) | Lints as errors |
| ENG-3.3 | Clean format and lints: `rustfmt` and `clippy` pedantic; Prettier and ESLint; warnings are errors | CI |
| ENG-3.4 | Every public item is documented: what it does and its errors | `missing_docs`; lint on exported items |
| ENG-3.5 | Size: a function has at most 50 lines and a code file at most 400, tests not counted. Only the maintainer approves an exception, in `size-exceptions.toml`; no file exceeds 600 lines | CI |
| ENG-3.6 | Names are full English words that state intent | Review |
| ENG-3.7 | No dead code and no commented-out code | Lints and review |
| ENG-3.8 | Invalid states cannot be represented: enums, newtypes and tagged unions, not strings and loose flags | Review |
| ENG-3.9 | No global mutable state and no hidden effects | Review; lint |
| ENG-3.10 | A secret, a token, a ticket or a result value is never printed: the types that hold them show nothing when printed | Review and test |
| ENG-3.11 | Browser: TypeScript in strict mode; no `any`, no non-null assertion, no suppression comment without a written reason on the same line | Compiler and lints as errors |
| ENG-3.12 | Browser: text reaches the page only as text. No API that reads a string as markup or code is used anywhere (PRI-16) | Lint as error; content security policy test |
| ENG-3.13 | Browser: no value of a result is written to any storage of the browser, to the address or to a log (8.1) | Lint on storage APIs; test |
| ENG-3.14 | Browser: every text a person reads comes from the language files; no sentence is written in code | Lint; test of missing keys |
| ENG-3.15 | Browser: a color, a size, a typeface or a duration is always a design token, never a literal (10.1) | Lint on style values |
| ENG-3.16 | Browser: every interactive element is a native control or a component of the design system, reachable and usable by keyboard (10.1) | Lint; keyboard tests |

## ENG-4 Determinism

- **ENG-4.1.** Same input, same clock and same randomness give byte-identical output: the
  planner's queries, stored documents, exports, the completion of an intent, the check
  report, on the four platforms.
- **ENG-4.2.** The server reads the time and generates randomness only through its ports
  (8.5). The browser logic takes time and randomness as arguments; only the outermost layer
  reads them.
- **ENG-4.3.** No output depends on the order of an unordered collection. Every list that
  is delivered has an order defined in this specification.
- **ENG-4.4.** Numbers that are data are never held in binary floating point, on the server
  or in the browser's logic (PRI-2, CON-1.9); drawing may convert to place a mark, never to
  show a figure.

## ENG-5 Testing

| ID | Rule |
|---|---|
| ENG-5.1 | Every rule has at least one test with its identifier in the name (`pvt_2_4_...`), or a conformance case |
| ENG-5.2 | The tests of a rule are written before the code and fail first |
| ENG-5.3 | Unit tests live next to the code; conformance cases in the conformance suite (24) |
| ENG-5.4 | The core is tested with test implementations of the interfaces; concrete components against the real neighbors of 24 |
| ENG-5.5 | A defect fix adds a test that fails without the fix |
| ENG-5.6 | Property tests cover determinism (ENG-4), the planner (same panel, same queries), edits and their inverses (CON-5.7), canonical form and round trip (CON-1.18), and the filter writer with hostile values (CON-3.7) |
| ENG-5.7 | Every rule of 10.x that describes something visible has an image test or an interaction test in a real browser |

## ENG-6 Decisions and changes

- **ENG-6.1.** Architectural decisions are numbered documents in `spec/decisions/`.
- **ENG-6.2.** A behavior this specification does not define is a specification defect: it
  is reported and decided, never invented in code.
- **ENG-6.3.** A refactor and a behavior change never share a commit.
- **ENG-6.4.** A function is done only when all its tests pass and its quality bar is met
  (D-7). There are no patches: a defect is fixed at its cause.

## ENG-7 Dependencies

- **ENG-7.1.** A dependency is added only if it is on the approved list (`deny.toml` for
  Rust, the approved list of the browser), which belongs to the maintainer. The rule for
  approving one is D-2: no risk of abandonment, independent of a framework, replaceable
  behind its door.
- **ENG-7.2.** One cryptographic library on the server (`aws-lc-rs`). No cryptography is
  written in Ceyx, except the public fingerprint algorithm of Accipiter (RCT-2.3), tested
  against Accipiter's own cases.
- **ENG-7.3.** Versions are pinned with lock files; the build uses them exactly. Nothing is
  loaded at run time from another origin (8.8).
- **ENG-7.4.** The size of the browser application is a budget per screen, measured in CI:
  a change that goes over fails.

## ENG-8 Never

Never commit secrets, generated files or commented-out code; never weaken a check (no
disabled lint, skipped test, widened list or retried flaky test); never touch a file the
issue does not list; never print or store a token, a ticket, a credential or a result value.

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
