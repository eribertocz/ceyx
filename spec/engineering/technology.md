# 9. Technology

## 9.1 Rule for every dependency
A direct dependency is adopted only if it meets all of:
1. **No risk of abandonment:** releases in the last 12 months, security fixes, wide use, and not
   declared passively maintained or abandoned. A company, a foundation or a dedicated team behind
   it is preferred; a project led by one person is accepted only when the rest of the rule holds
   and replacing it is cheap.
2. A permissive open license (Apache-2.0, MIT, ISC, BSD). A tool used only by tests and never
   shipped MAY have a weak copyleft license (MPL-2.0). Fonts use the SIL Open Font License 1.1.
3. Works with no connection to the internet.
4. Approved by the maintainer in the allowlist of the repository.

Ceyx itself is under the Apache License 2.0, like Menura and Accipiter: the file `LICENSE` at the root
of the repository, and `license = "Apache-2.0"` once in the workspace, inherited by every crate.

If none meets the rule, the function is written inside Ceyx. No cryptographic primitive is ever
written inside (ENG-7.2). A library named in this chapter without a version has not been verified
yet: its version is fixed when it enters the approved list (point 4), before the first issue that
uses it.

## 9.2 Every library behind its own door
- The logic of Ceyx (planner, filters, chart format, pivot layout, context calculations, export
  requests) is plain TypeScript or Rust. It never depends on a framework, and it reaches a
  library only through that library's door: the planner, for example, resolves dates through the
  door Dates, not through `jiff`.
- Each library is used only inside one Ceyx module, its **door** (for example `ui/` for the base
  components, `charts/engine-echarts/` for ECharts). The rest of Ceyx uses the door, never the
  library. The doors are modules of 8.5 and 8.6 and have their place in the order of 8.7.
- A CI check rejects any import of a library outside its door (ENG-1.2, `doors`).
- Replacing a library changes only its door.
- Browser libraries are chosen framework-agnostic: they work without a framework, or their core
  does.
- **Foundation libraries** are exempt from the one-door rule, because they give the language its
  basic vocabulary and no module could be written without them. They are these and no others:
  on the server, `serde` (its traits and derives), `tokio` (tasks, channels and locks; its timers
  only inside the door Clock and randomness, ENG-4.2), `tracing` (its macros; the exporter only
  inside the door Telemetry) and the type of `uuid` (a new identifier is made only by Clock and
  randomness); in the browser, the TypeScript standard library and the platform's own APIs.
  Svelte is not one of them: it is imported only by component files and by `ui/` (ENG-1.4).
- The door of every other library is this:

| Library | Door (module of 8.5 or 8.6) |
|---|---|
| `axum`, `hyper` and `hyper-util` as a server, `tokio-rustls`, `flate2` | HTTP server |
| `hyper` and `hyper-util` as a client, `hyper-rustls`, `rustls`, `rustls-native-certs` | HTTP client |
| `aws-lc-rs` | Crypto |
| `serde_json` | Contracts |
| `toml` | Configuration |
| `opentelemetry`, `opentelemetry_sdk`, `opentelemetry-otlp`, `opentelemetry-http` | Telemetry |
| `icu_normalizer`, `icu_collator`, `icu_casemap`, `icu_locale_core` | Text (`text/`) |
| `jiff` | Dates |
| `arrow` | Arrow |
| `parquet`, `rust_xlsxwriter` | Export |
| `zip` | Archive (`archive/`) |
| `image`, `brotli-decompressor`, `read-fonts` | Images (`images/`) |
| Ark UI, Zag.js, TanStack Table and Virtual, Pragmatic drag and drop | Base components (`ui/`) |
| Lucide | Base components (`icons/`) |
| D3 modules | Engines (`charts/engine-own/`) |
| Apache ECharts | Engines (`charts/engine-echarts/`) |
| MapLibre GL JS, PMTiles, deck.gl | Maps (`maps/`) |
| `apache-arrow` | Background work (`arrow/`) |
| Gridstack | Grid (`grid/`) |
| `mdast-util-from-markdown` | Editor (`markdown/`) |
| CodeMirror 6 (`@codemirror/*` packages) | Editor (`code/`) |
| Svelte Flow (`@xyflow/svelte`), `@dagrejs/dagre` | Editor (`diagram/`) |
| Typeface files | Design layer (`design/`) |

Contracts reads JSON for the other modules in two ways only: a contract (CON-1), and a JSON
object that is not a contract, whose members a caller picks by name and whose other members are
ignored, for the answer of the role endpoint (STO-4.21). The size, the depth and the repeated
names are bounded as in strict reading (CON-1.2, CON-1.13).

**Test libraries** (9.3, "Tests of the server") have no door: no module uses them. A crate
declares one only under `[dev-dependencies]`, so that only its tests reach it, and the approved
list writes its door as `tests only`. `doors` fails on a test library declared under
`[dependencies]` or `[build-dependencies]`, and on any other library whose door is `tests only`.

A library that another library uses inside itself (for example `aws-lc-rs` inside `rustls`,
`flate2` inside `zip`) is not an import of Ceyx and needs no door for that use.

## 9.3 Server
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Language | Rust, edition 2024; one executable for Linux x86-64, macOS x86-64, macOS ARM64, Windows x86-64 | Rust project | Same as Accipiter TEC-1 |
| Web server | `axum`, the web framework that routes every request of the doors (CON-27, CON-28), on `hyper` (HTTP/1.1 and HTTP/2) and the `tokio` runtime, with `hyper-util`; TLS by `rustls` through `tokio-rustls` and `hyper-rustls`. It is inside the executable `ceyx`: no separate web server (nginx, Apache) and no Node.js server is installed or needed; a proxy in front is optional (ADM-8.3) | Tokio and Hyperium projects | Accipiter TEC-3 |
| TLS and cryptography | `rustls` with `aws-lc-rs`, the only cryptographic library, behind the door Crypto | rustls organization; AWS | Accipiter TEC-3 |
| Serialization, configuration | `serde`, `serde_json`, `toml` | Ecosystem maintainers | Accipiter TEC-3 |
| Observability | `tracing`, `opentelemetry` with `opentelemetry_sdk`, `opentelemetry-otlp` and `opentelemetry-http` | Tokio project; CNCF | Accipiter TEC-3 |
| Identifiers | `uuid` version 7 | uuid-rs | Accipiter TEC-3 |
| Storage (S3-compatible object storage or local folder) | Written inside Ceyx: a small S3 client (create "only if absent", read, list, delete) over the door HTTP client, with Signature Version 4 through the door Crypto; the local folder is plain files. Its details are in 9.3.2 | Ceyx | No dependency: `object_store` 0.14.2 always brings `chrono` and `humantime` as its own direct dependencies, both declared unmaintained (dependency list read on crates.io, 2026-12-09); in Ceyx `chrono` comes only through `arrow` and `parquet`, and no code of Ceyx uses it. The same decision as Accipiter (TEC-4). Tested against the examples of the AWS documentation and a real S3-compatible server |
| Reading results (receipt check, context calculations, export) | `arrow`, behind the door Arrow | Apache Arrow project | Accipiter TEC-3. It brings `chrono`, declared unmaintained, and `tiny-keccak` (CC0-1.0), used only at build time: both accepted by name in `deny.toml` |
| Excel export | `rust_xlsxwriter`, in its default mode: the workbook is built in memory and saved to a buffer, within the bounds of PRF-3.5 and PRF-3.6. Its constant memory feature is never enabled, because it writes rows to temporary files, which PRI-14 forbids | Its author, maintainer of the XlsxWriter family for many years | 0.105.0 (2026-11-29), MIT or Apache-2.0 |
| Parquet export | `parquet`, of the same project and version line as `arrow` | Apache Arrow project | 60.2.0 (2026-11-21), Apache-2.0. Like `arrow`, it still requires `chrono`; accepted only as their dependency, as Accipiter does (TEC-3.5), until the release without it |
| ZIP (several export files in one download; a dashboard as a file, written and read) | `zip`, inside the door `archive/`. `rust_xlsxwriter` already requires it, so it adds nothing to the dependency tree. Reading applies Ceyx's own limits of count, size and expansion before anything is unpacked (EXP-7) | zip-rs project | 9.9.0 (2026-11-28), MIT |
| Sign-in (OpenID Connect, authorization code with PKCE) | Written inside Ceyx over `hyper`; signatures checked with `aws-lc-rs` | Ceyx | As Accipiter does for tokens |
| Exact decimal arithmetic (the four calculations of PRI-2: difference, percentage difference, percentage of one over another, rank) | Written inside Ceyx on `i128` with a scale, the form of Arrow's 38-digit decimals. Addition, subtraction and comparison are exact; division follows the one rule of ENG-4.5 (scale, rounding, zero and negative base); a value that does not fit is never rounded further | Ceyx | No dependency: `rust_decimal` holds only 28 digits |
| Unicode: NFC check, case and accent folding, collation (CNV-4) | `icu_normalizer` (NFC, NFKC, the decomposition that finds diacritics), `icu_casemap` (default and simple case folding) `icu_collator` (collation) and `icu_locale_core` (the language of a collation, built from constants) of ICU4X, version 2.4, with their data compiled in, behind the door `text/`. The server rejects text that is not NFC; it never changes it. The Unicode version is the one of the pinned release and is stated in the capabilities | Unicode Consortium | Version fixed when it enters the approved list (9.1) |
| Decoding and writing images again (CON-3.3) | `image`, with only its PNG, JPEG and WebP decoders and encoders enabled, behind the door `images/`. No other format is compiled in; SVG is never read | image-rs organization | 0.25.10, MIT OR Apache-2.0 |
| Reading a company typeface (ADM-10.5, DSG-4.11) | The WOFF2 container is read inside Ceyx: its header, its table directory and its one Brotli stream, which is read to no more than the size the header declares and at most 16 MiB. Only the tables `head`, `hhea`, `cmap`, `hmtx` and `GSUB` are read; none of them is ever transformed in WOFF2 except `hmtx`, whose advance widths stay as stored, so no glyph is reconstructed or drawn. Brotli by `brotli-decompressor`, the tables by `read-fonts`, both behind the door `images/`. The file served is the file received (ADM-8.9) | Dropbox; Google Fonts (fontations) | `brotli-decompressor` 6.4.2, BSD-3-Clause OR MIT; `read-fonts` 0.47.0, MIT OR Apache-2.0 |
| Compression of answers | Static files of the browser application are compressed when the application is built, with Brotli and gzip, by a build script that uses the `zlib` module of Node.js; the server sends the file that `Accept-Encoding` allows and compresses none of them itself. JSON answers of 1 KiB or more are compressed with gzip, when the caller accepts it, by `flate2` (pure Rust back end), behind the door HTTP server; Arrow frames, exports and event streams never are (CON-29.8, CON-29.12). Reason: `flate2` is already in the dependency tree through `zip`, so this adds no crate; Brotli at run time and Accipiter's zstd would each add one, and no browser reads zstd without one more library | rust-lang (flate2); Node.js project | Version fixed when it enters the approved list (9.1) |
| Hash of public link passwords | PBKDF2-HMAC-SHA256 of `aws-lc-rs`, at least 600 000 iterations, random salt | AWS | OWASP Password Storage Cheat Sheet (checked 2026-12-07). OWASP prefers Argon2id, but `aws-lc-rs` does not offer it; PBKDF2 keeps one cryptographic library, FIPS-validated |
| Tests of the server, never shipped (ENG-5.6, ENG-5.8, TST-1.9, TST-2.5 kind 15) | Property tests with `proptest`; fuzz targets with `cargo-fuzz` and `libfuzzer-sys`; coverage with `cargo-llvm-cov`. Imported by no module: only by tests and by `fuzz/` | proptest-rs; rust-fuzz; taiki-e | Versions fixed when they enter the approved list (9.1), before the first issue that uses them |

Reason for Rust: the same language, platforms, rules and already approved libraries as Menura and
Accipiter; one executable with the browser application embedded; no runtime to install.

## 9.3.1 Written inside Ceyx
| What | Why there is no dependency | Tested against |
|---|---|---|
| Sign-in (OpenID Connect), token validation and the signing of the host statement (JWS, EdDSA) | As Accipiter (TEC-4.1): a thin layer over `aws-lc-rs` | Examples of RFC 7515, RFC 7636 (PKCE) and RFC 8037; the attack cases of chapter 12 |
| Signature Version 4 of S3 requests | Part of the S3 client | The signed examples of the AWS documentation |
| Encryption of stored sessions (AES-256-GCM, STO-7) | One call of `aws-lc-rs` with the nonce and associated data STO-7 fixes | The vectors of NIST SP 800-38D; round trip and tampering cases |
| Canonical JSON (RFC 8785) | The crates that exist are each kept by one person | Examples of RFC 8785; the same bytes in Rust and in TypeScript |
| Result fingerprint (Accipiter's public algorithm, RCT-2.3) | No official crate | Accipiter's published test cases |
| S3 client and its XML reader | See 9.3 and 9.3.2 | AWS examples; a real S3-compatible server; malformed and hostile XML |
| Exact decimals | See 9.3 and ENG-4.5 | Own cases, at the limits of 38 digits; every rounding case of ENG-4.5 |
| Message format of the text catalog (ENG-3.17) | A closed subset of ICU MessageFormat 1 (argument, `plural`, `select`); no package that meets 9.1 without a framework | Own cases per plural category of each language |

The first three rows are **protocol compositions**: they arrange calls of `aws-lc-rs` as a
standard says and contain no primitive (no hash, cipher, signature or random generator of
Ceyx's own). The list is closed; a new composition enters through a specification pull request
with the vectors it is tested against (ENG-7.2).

## 9.3.2 The S3 client
- **Calls:** create "only if absent" (`PUT` with `If-None-Match: *`), read (`GET`, with a
  range for map files), list (`ListObjectsV2`, followed page by page with its continuation token
  until the end) and delete. Feeds and sequences are followed by reading the next number by
  name, never by listing (STO-3, STO-5).
- **Credentials**, in this order of sources, each chosen in the configuration (ADM-2.2): static
  keys read from a file or from the environment; a web identity token file exchanged at the
  store's token service; the role endpoint of the instance or of the container. Temporary
  credentials are renewed before they expire.
- **Addressing:** path-style or virtual-host style, the region and the endpoint are
  configuration (ADM-2.2); TLS always, except for a local test store.
- **Retries** follow PRF-5, with the waits and the randomness of the ports (ENG-4.2); a create
  is never retried blindly (PRF-5.3). Time limits are those of PRF-4.
- **XML:** one reader written inside Ceyx, for the answer of `ListObjectsV2` and the answer of
  the token service only. It knows a closed list of element names, refuses a document type
  declaration and any entity other than the five predefined ones, and bounds depth and size. An
  error answer of the store is decided by its HTTP status; its body is not parsed.

Contract schemas are checked in CI by scripts in Python with its standard library and
`jsonschema`, pinned, never part of a release (as Accipiter, TEC-5.4). The Rust and
TypeScript types of the contracts are generated from the schemas by a program of the
repository; the server reads documents with those strict types.

`cargo deny` decides in CI: a dependency with an advisory, an unapproved licence or an
unapproved source fails the build (ENG-7.1). The complete tree of each choice above is
checked that way in 0.1.0, before any code depends on it.

## 9.4 Browser
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Language | TypeScript, strict mode | Microsoft | — |
| Framework | Svelte 5, runes mode forced by the compiler (`runes: true`), without SvelteKit | Svelte core team, funded by Vercel | 5.60.2 (2026-12-04), MIT |
| Build | Vite 8, with `@sveltejs/vite-plugin-svelte` | Vite team (VoidZero); Svelte team | 8.4.1 (2026-12-02), MIT; the plugin 7.3.3 (2026-12-03), MIT |
| Base components (menus, dialogs, date pickers, combo boxes, tooltips) | Ark UI, inside the door `ui/` | Chakra Systems Inc.; behavior in Zag.js, shared by four frameworks | `@ark-ui/svelte` 5.25.2 (2026-11-23), MIT |
| Fallback for base components | Zag.js directly, inside the same door | Chakra Systems Inc. | `@zag-js/svelte` 1.49.0 (2026-11-22), MIT |
| Table logic; long lists | TanStack Table v9 and TanStack Virtual (framework-agnostic cores) | TanStack | `@tanstack/table-core` 9.3.1 (2026-10-12); `@tanstack/virtual-core` 3.19.17 (2026-12-03); MIT |
| Own chart engine | D3 modules (scales, shapes, layouts, formats) | D3 project (Observable) | Modules such as `d3-scale` 4.0.3 (2026-11-03); ISC. Their types are the packages `@types/d3-*` (MIT), used at build time only |
| Specialized charts | Apache ECharts 6, tree-shaken | Apache Software Foundation | 6.1.0 (2026-05-19), Apache-2.0 |
| Maps | MapLibre GL JS, in its build for a strict content security policy, with its worker served as a file of Ceyx, never from a `blob:` address (ADM-8.4); PMTiles | MapLibre organization; Protomaps | `maplibre-gl` 6.21.0 (2026-12-04); `pmtiles` 4.5.0 (2026-08-10); BSD-3-Clause |
| Maps with very many points or lines | deck.gl, drawn over MapLibre (`@deck.gl/mapbox` interleaved mode), inside the door `maps/` | vis.gl (OpenJS Foundation) | 9.4.2 (2026-11-24), MIT |
| Results | `apache-arrow` (official JavaScript implementation) | Apache Arrow | 21.2.0 (2026-07-21), Apache-2.0 |
| Text editor of the model (WSP-1.5): line numbers, colors by syntax, folding, find and replace, completion, Menura's diagnostics at their place | CodeMirror 6: `@codemirror/view`, `state`, `language`, `commands`, `search`, `autocomplete`, `lint` and `lang-yaml`, inside the door `code/`. Completion is fed by names the model and the catalog hold; the diagnostics shown are only Menura's (PRI-26) | Marijn Haverbeke and contributors | `@codemirror/view` 6.44.3 (2026-12-10); `lang-yaml` 6.1.3 (2026-03-24); MIT |
| Diagram of the model (WSP-1.6) | Svelte Flow, with `@dagrejs/dagre` for the first layout, inside the door `diagram/`. The diagram only draws: the state of the draft and every change are the text's, kept by State (ENG-1.4); every move has a keyboard and a click alternative (DSG-5.9) | xyflow; dagre maintainers | `@xyflow/svelte` 2.1.0 (2026-12-10); `@dagrejs/dagre` 3.1.5 (2026-12-11); MIT |
| Drag and drop (fields to the pivot table and charts, lists) | Pragmatic drag and drop, core package | Atlassian | 4.0.0 (2026-09-24), Apache-2.0 |
| Dashboard grid (move and resize) | Gridstack, framework-agnostic, inside the door `grid/`. Mouse and touch by Gridstack; keyboard move and resize added by Ceyx through Gridstack's API (Gridstack has no complete keyboard editing); a click or tap alternative to every drag (move and size buttons on the selected chart), as WCAG 2.2 success criterion 2.5.7 asks separately from keyboard use. A test of keyboard, single-pointer and touch use decides; if it fails, the grid is written inside Ceyx on Pragmatic drag and drop | Gridstack project | 14.1.1 (2026-11-17), MIT |
| Numbers, dates and plurals per language | The browser's own `Intl` | Browser vendors | No dependency |
| Interface texts in Spanish and English | Written inside Ceyx: one catalog per language in the message format of ENG-3.17, checked by `texts` (CIN-1.4) | Ceyx | No dependency |
| Tests | Vitest; Svelte components rendered in `jsdom` with `@testing-library/svelte`; Playwright (screenshot comparison, keyboard tests); axe-core, through `@axe-core/playwright`, for automatic accessibility checks | Vitest team (VoidZero); jsdom and Testing Library maintainers; Microsoft; Deque | Vitest 5.1.2 (2026-11-25); `jsdom` 31.2.0 (2026-12-11), MIT; `@testing-library/svelte` 5.4.2 (2026-08-07), MIT; Playwright 1.66.0 (2026-12-10); axe-core 4.14.1 (2026-11-16), MPL-2.0, test only. Property tests with `fast-check` and coverage with `@vitest/coverage-v8`, test only, versions fixed when they enter the approved list (9.1) |

Reasons for Svelte 5:
1. The lightest and fastest of the mainstream frameworks: it compiles to small, direct code.
2. With 9.2, its smaller ecosystem does not matter: every important library is framework-agnostic.
3. Its known risk for AI implementers, writing the old syntax, is removed by the compiler: runes
   mode makes the old syntax an error.

Reasons for Ark UI: maintained by a company with a team; its behavior (keyboard, focus,
accessibility) lives in Zag.js, used by React, Vue, Solid and Svelte, so defects are found and
fixed for all; it brings no look, so Ceyx's design layer stays clean. If its Svelte package were
abandoned, the door `ui/` uses Zag.js directly.

## 9.5 Accessibility level of 1.0
WCAG 2.2 AA (PRI-21). The rules are in chapter 10; in practice they mean:
- colors safe for color blindness, and never color alone to tell things apart (DSG-3);
- everything usable with the keyboard, with a visible focus that nothing covers (NAV-10, DSG-5);
- every action done by dragging (grid, pivot fields, lists) also done with single clicks or taps,
  without dragging (WCAG 2.2 success criterion 2.5.7, checked 2026-12-08);
- no loss of content or function at a width of 320 CSS pixels, which is a zoom of 400 %, and
  with the text spacing of success criterion 1.4.12 (LAY-1.11, DSG-4.7);
- a table view of every chart, and a description of every chart for a screen reader (VIS-14);
- automatic checks (axe-core), scripted checks and keyboard tests in CI, plus the signed manual
  pass (TST-2.2 to TST-2.4).

## 9.6 Not used
- No server-side rendering framework: the Ceyx server only serves files and its API.
- No CSS framework and no ready-made visual kit: the look is Ceyx's own design layer (chapter
  "Interface").
- No global state library: Svelte's own state is enough.
- Nothing loaded from another origin at run time.

## 9.7 Exports are built by the server
CSV, Excel and Parquet are built by the Ceyx server and streamed to the browser, never stored
(8.1, 8.5, 8.6). CSV and Parquet leave as a stream; Excel is built in memory under the bounds of
PRF-3. Values "calculated in Ceyx" (PRI-2) are exported as EXP-2.1 says.

## 9.8 Remaining pieces
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Styles | Plain CSS: design values (colors, type sizes, spacing, radii, shadows) as CSS custom properties in the door `design/`; Svelte's scoped styles per component; Ark UI parts styled by their data attributes. No Tailwind and no CSS framework | Ceyx | No dependency |
| Icons | Lucide, as plain SVG files copied at build time into the door `icons/` (no runtime package) | Lucide project, a team of maintainers | `lucide` 1.88.0 (2026-12-05), ISC |
| Typefaces | The interface typeface, the set for dashboard content, the fallback and the scripts covered are those of DSG-4.1 and DSG-4.8, plus a company typeface the administrator may install after the checks of DSG-4.8. All self-hosted, map label glyphs included; nothing loaded from another origin | Their foundries, through Fontsource | OFL-1.1; Inter 5.3.1 (2026-12-06) for the interface. Every other typeface of DSG-4.8: version fixed when it enters the approved list (9.1). A company typeface is under the company's own license |
| Dashboard state and reactivity | The state of an open dashboard (filters, tab, selection, cross-filter, drill path, pending requests) is a pure TypeScript module: an event and the current state give the next state, tested case by case. Svelte 5 runes (`$state`, `$derived`, `$effect`) only connect that state to the screen, in the door `ui/` | Ceyx; Svelte | No dependency |
| Navigation between screens | Written inside Ceyx on the browser's History API, in the door `router/`: few screens, and every filter and tab kept in the address (SC-3) | Ceyx | No dependency: no framework-agnostic router meets 9.1 |
| Dates and time zones, server | `jiff` with its bundled time zone database, behind the door Dates: the planner resolves relative dates through that door against the session's reference time and time zone | Its author; also used by Menura | 1.1.0 (2026-12-02), MIT or Unlicense |
| Dates in the browser | Only display, with the browser's own `Intl.DateTimeFormat` in the session's time zone; the browser never computes dates and never derives a period: the periods of an axis come from the server (CHT-4) | Browser vendors | No dependency. `Temporal` is not used until every target browser ships it |
| Animation | Svelte's own transitions and CSS; the chart engine animates with D3; reduced motion as DSG-7.3 says | Svelte; D3 | No dependency |
| Typing and pasting text in the editor (SC-7) | The stored form of a text block is the structured blocks and runs of CON-3.3; a string is never read as markup (CON-1.7). Markdown is read only in the editor, by `mdast-util-from-markdown` behind the door `markdown/`, to turn typed or pasted text into that form: only heading, paragraph, list, strong, emphasis and link nodes are kept, and every other node becomes its literal text. The server accepts only the structured form and never parses Markdown | unified collective | 2.1.0 (2026-10-03), MIT |
| Code checks | TypeScript strict and `svelte-check`; from 0.4.0 `oxlint`, including the door rule of 9.2, in place of ESLint, whose TypeScript plugin does not read TypeScript 7; Prettier with `prettier-plugin-svelte` | TypeScript team (Microsoft); Svelte team; Oxc and Prettier projects | `svelte-check` 4.8.2 with `@sveltejs/ts-content-mapper` 0.2.2; `oxlint` 1.99.0; Prettier 3.10.2; all 2026-11 or later |

Not in 1.0:
- A diagram of where a number comes from (lineage). In 1.0 the receipt shows it as text:
  dashboard, chart, query, model and manifest version, data as of, signature. If a diagram comes
  later, it uses the door `diagram/` of the diagram of the model (Svelte Flow and `@dagrejs/dagre`).
  `elkjs` is excluded: EPL-2.0 or GPL-3.0.

Reasons for plain CSS without Tailwind:
1. The look of Ceyx lives in one place, the design values of `design/`, not spread across
   thousands of class names in the markup.
2. Svelte already isolates each component's styles; Tailwind would add a second way to do it.
3. One dependency and one build step less, and a light or dark mode, or a customer's colors, is a
   change of values only.

## Verification
Versions, dates and licenses read from the npm registry and crates.io on 2026-12-07; those of
`image`, `brotli-decompressor`, `read-fonts`, `jsdom`, `@testing-library/svelte` and
`@sveltejs/vite-plugin-svelte` with `cargo info` and `npm view` on 2026-12-13.

## To verify
- That CodeMirror 6 works under `style-src 'self'` (its styles through constructed style sheets,
  never a style element) and that Svelte Flow needs no more than `style-src-attr` (ADM-8.10),
  both under `require-trusted-types-for 'script'`. Before the version of the model editor; a
  library that needs more is a specification defect, not a wider policy.
- The release dates of `image`, `brotli-decompressor` and `read-fonts` (9.1, item 1):
  `cargo info` does not give them. The specification author reads them before issue 1 adds them.
- That `rust_xlsxwriter` in its default mode creates no temporary file, and that saving to a
  buffer is supported by the pinned version. Read in its documentation and proven by a test that
  runs an export on a read-only file system, before 0.8.0 starts.
- That the token service of the S3-compatible stores of TST-3.3 answers in the XML the reader of
  9.3.2 knows. Before 0.1.0 closes.
- The versions and the complete dependency trees of `icu_normalizer`, `icu_collator`,
  `icu_casemap`, `icu_locale_core`, `image` and `flate2` against 9.1, with `cargo deny`. Before the first issue that uses each.
