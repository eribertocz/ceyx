# 9. Technology (approved 2026-12-07; storage client, Parquet, ZIP and what is written inside added 2026-12-09, D-32)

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

If none meets the rule, the function is written inside Ceyx. Cryptography is never written inside.

## 9.2 Every library behind its own door
- The logic of Ceyx (planner, filters, chart format, pivot layout, context calculations, export
  requests) is plain TypeScript or Rust and never depends on a framework or a library.
- Each library is used only inside one Ceyx module, its **door** (for example `ui/` for the base
  components, `charts/engine-echarts/` for ECharts). The rest of Ceyx uses the door, never the
  library.
- A CI check rejects any import of a library outside its door.
- Replacing a library changes only its door.
- Browser libraries are chosen framework-agnostic: they work without a framework, or their core
  does.

## 9.3 Server
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Language | Rust, edition 2024; one executable for Linux x86-64, macOS x86-64, macOS ARM64, Windows x86-64 | Rust project | Same as Accipiter TEC-1 |
| Async runtime, HTTP | `tokio`, `axum`, `hyper` | Tokio and Hyperium projects | Accipiter TEC-3 |
| TLS and cryptography | `rustls` with `aws-lc-rs`, the only cryptographic library | rustls organization; AWS | Accipiter TEC-3 |
| Serialization, configuration | `serde`, `serde_json`, `toml` | Ecosystem maintainers | Accipiter TEC-3 |
| Observability | `tracing`, `opentelemetry` | Tokio project; CNCF | Accipiter TEC-3 |
| Identifiers | `uuid` version 7 | uuid-rs | Accipiter TEC-3 |
| Storage (S3-compatible object storage or local folder) | Written inside Ceyx: a small S3 client (create "only if absent", read, list, delete) over `hyper`, with Signature Version 4 on `aws-lc-rs`; the local folder is plain files | Ceyx | No dependency: `object_store` 0.14.2 always brings `chrono` and `humantime`, both declared unmaintained (dependency list read on crates.io, 2026-12-09). The same decision as Accipiter (TEC-4). Tested against the examples of the AWS documentation and a real S3-compatible server |
| Reading results for export | `arrow` | Apache Arrow project | Accipiter TEC-3 |
| Excel export | `rust_xlsxwriter`, constant memory mode | Its author, maintainer of the XlsxWriter family for many years | 0.105.0 (2026-11-29), MIT or Apache-2.0 |
| Parquet export | `parquet`, of the same project and version line as `arrow` | Apache Arrow project | 60.2.0 (2026-11-21), Apache-2.0. Like `arrow`, it still requires `chrono`; accepted only as their dependency, as Accipiter does (TEC-3.5), until the release without it |
| ZIP (several export files in one download; a dashboard as a file, written and read) | `zip`, inside the door `archive/`. `rust_xlsxwriter` already requires it, so it adds nothing to the dependency tree. Reading applies Ceyx's own limits of count, size and expansion before anything is unpacked (EXP-7) | zip-rs project | 9.9.0 (2026-11-28), MIT |
| Sign-in (OpenID Connect, authorization code with PKCE) | Written inside Ceyx over `hyper`; signatures checked with `aws-lc-rs` | Ceyx | As Accipiter does for tokens |
| Exact decimal arithmetic (difference, percentage difference, rank: PRI-2; D-4) | Written inside Ceyx on `i128` with a scale, the form of Arrow's 38-digit decimals; overflow is a typed error, never a rounded value | Ceyx | No dependency: `rust_decimal` holds only 28 digits |
| Hash of public link passwords | PBKDF2-HMAC-SHA256 of `aws-lc-rs`, at least 600 000 iterations, random salt | AWS | OWASP Password Storage Cheat Sheet (checked 2026-12-07). OWASP prefers Argon2id, but `aws-lc-rs` does not offer it; PBKDF2 keeps one cryptographic library, FIPS-validated |

Reason for Rust: the same language, platforms, rules and already approved libraries as Menura and
Accipiter; one executable with the browser application embedded; no runtime to install.

## 9.3.1 Written inside Ceyx
| What | Why there is no dependency | Tested against |
|---|---|---|
| Sign-in, token validation and the signing of the host statement (JWS, EdDSA) | As Accipiter (TEC-4.1): a thin layer over `aws-lc-rs` | Examples of RFC 7515 and RFC 8037; the attack cases of chapter 12 |
| Canonical JSON (RFC 8785) | The crates that exist are each kept by one person | Examples of RFC 8785; the same bytes in Rust and in TypeScript |
| Result fingerprint (Accipiter's public algorithm, RCT-2.3) | No official crate | Accipiter's published test cases |
| S3 client | See 9.3 | AWS examples; a real S3-compatible server |
| Exact decimals | See 9.3 | Own cases, at the limits of 38 digits |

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
| Build | Vite 8 | Vite team (VoidZero) | 8.4.1 (2026-12-02), MIT |
| Base components (menus, dialogs, date pickers, combo boxes, tooltips) | Ark UI, inside the door `ui/` | Chakra Systems Inc.; behavior in Zag.js, shared by four frameworks | `@ark-ui/svelte` 5.25.2 (2026-11-23), MIT |
| Fallback for base components | Zag.js directly, inside the same door | Chakra Systems Inc. | `@zag-js/svelte` 1.49.0 (2026-11-22), MIT |
| Table logic; long lists | TanStack Table v9 and TanStack Virtual (framework-agnostic cores) | TanStack | `@tanstack/table-core` 9.3.1 (2026-10-12); `@tanstack/virtual-core` 3.19.17 (2026-12-03); MIT |
| Own chart engine | D3 modules (scales, shapes, layouts, formats) | D3 project (Observable) | Modules, e.g. `d3-scale` 4.0.3 (2026-11-03); ISC |
| Specialized charts | Apache ECharts 6, tree-shaken | Apache Software Foundation | 6.1.0 (2026-05-19), Apache-2.0 |
| Maps | MapLibre GL JS; PMTiles | MapLibre organization; Protomaps | `maplibre-gl` 6.21.0 (2026-12-04); `pmtiles` 4.5.0 (2026-08-10); BSD-3-Clause |
| Maps with very many points or lines | deck.gl, drawn over MapLibre (`@deck.gl/mapbox` interleaved mode), inside the door `maps/` | vis.gl (OpenJS Foundation) | 9.4.2 (2026-11-24), MIT |
| Results | `apache-arrow` (official JavaScript implementation) | Apache Arrow | 21.2.0 (2026-07-21), Apache-2.0 |
| Drag and drop (fields to the pivot table and charts, lists) | Pragmatic drag and drop, core package | Atlassian | 4.0.0 (2026-09-24), Apache-2.0 |
| Dashboard grid (move and resize) | Gridstack, framework-agnostic, inside the door `grid/`. Mouse and touch by Gridstack; keyboard move and resize added by Ceyx through Gridstack's API (Gridstack has no complete keyboard editing); a click or tap alternative to every drag (move and size buttons on the selected chart), as WCAG 2.2 success criterion 2.5.7 asks separately from keyboard use. A test of keyboard, single-pointer and touch use decides; if it fails, the grid is written inside Ceyx on Pragmatic drag and drop | Gridstack project | 14.1.1 (2026-11-17), MIT |
| Numbers, dates and plurals per language | The browser's own `Intl` | Browser vendors | No dependency |
| Interface texts in Spanish and English | Written inside Ceyx: one catalog per language, checked for missing keys | Ceyx | No dependency |
| Tests | Vitest; Playwright (screenshot comparison, keyboard tests); axe-core for automatic accessibility checks | Vitest team (VoidZero); Microsoft; Deque | Vitest 5.1.2 (2026-11-25); Playwright 1.65.2 (2026-12-01); axe-core 4.14.1 (2026-11-16), MPL-2.0, test only |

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
WCAG 2.2 AA, applied in practice as:
- colors safe for color blindness, and never color alone to tell things apart;
- everything usable with the keyboard, with a visible focus;
- every action done by dragging (grid, pivot fields, lists) also done with single clicks or taps,
  without dragging (WCAG 2.2 success criterion 2.5.7, checked 2026-12-08);
- zoom up to 200 % and text spacing without loss;
- a table view of every chart;
- automatic checks (axe-core) and keyboard tests in CI.
Narrative descriptions of charts for screen readers come after 1.0.

## 9.6 Not used
- No server-side rendering framework: the Ceyx server only serves files and its API.
- No CSS framework and no ready-made visual kit: the look is Ceyx's own design layer (chapter
  "Interface").
- No global state library: Svelte's own state is enough.
- Nothing loaded from another origin at run time.

## 9.7 Exports are built by the server
CSV, Excel and Parquet are built by the Ceyx server and streamed to the browser, never stored
(8.1, 8.5, 8.6; decision D-3). Whether values "calculated in Ceyx" (PRI-2) are exported, and how,
is decided in the chapter "Export".

## 9.8 Remaining pieces (approved 2026-12-08)
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Styles | Plain CSS: design values (colors, type sizes, spacing, radii, shadows) as CSS custom properties in the door `design/`; Svelte's scoped styles per component; Ark UI parts styled by their data attributes. No Tailwind and no CSS framework | Ceyx | No dependency |
| Icons | Lucide, as plain SVG files copied at build time into the door `icons/` (no runtime package) | Lucide project, a team of maintainers | `lucide` 1.88.0 (2026-12-05), ISC |
| Typefaces | Interface of Ceyx: one variable typeface with tabular figures. Dashboard content (titles, text blocks, labels): a set of typefaces chosen in the chapter "Interface" (sans, serif, condensed, monospace), plus a company typeface the administrator may install, like map resources. All self-hosted; nothing loaded from another origin | Their foundries, through Fontsource | OFL-1.1; candidates Inter and IBM Plex Sans, 5.3.1 (2026-12-06). A company typeface is under the company's own license |
| Dashboard state and reactivity | The state of an open dashboard (filters, tab, selection, cross-filter, drill path, pending requests) is a pure TypeScript module: an event and the current state give the next state, tested case by case. Svelte 5 runes (`$state`, `$derived`, `$effect`) only connect that state to the screen, in the door `ui/` | Ceyx; Svelte | No dependency |
| Navigation between screens | Written inside Ceyx on the browser's History API, in the door `router/`: few screens, and every filter and tab kept in the address (SC-3) | Ceyx | No dependency: no framework-agnostic router meets 9.1 |
| Dates and time zones, server | `jiff` with its bundled time zone database: relative dates are resolved by the planner against the session's reference time and time zone | Its author; also used by Menura | 1.1.0 (2026-12-02), MIT or Unlicense |
| Dates in the browser | Only display, with the browser's own `Intl.DateTimeFormat` in the session's time zone; the browser never computes dates | Browser vendors | No dependency. `Temporal` is not used until every target browser ships it |
| Animation | Svelte's own transitions and CSS; the chart engine animates with D3; everything still when the system asks for reduced motion | Svelte; D3 | No dependency |
| Text blocks (simple formatting, no HTML: SC-7) | A Markdown subset parsed into a tree by `mdast-util-from-markdown` and drawn by Ceyx components; raw HTML is never rendered | unified collective | 2.1.0 (2026-10-03), MIT |
| Code checks | TypeScript strict and `svelte-check`; ESLint with `eslint-plugin-svelte`, including the door rule of 9.2; Prettier with `prettier-plugin-svelte` | TypeScript team (Microsoft); Svelte team; ESLint and Prettier projects | `svelte-check` 4.7.9; ESLint 10.16.0; Prettier 3.10.2; all 2026-11 or later |

Not in 1.0:
- A diagram of where a number comes from (lineage). In 1.0 the receipt shows it as text:
  dashboard, chart, query, model and manifest version, data as of, signature. If a diagram comes
  later, the candidates are `@xyflow/system` (framework-agnostic core, MIT, xyflow) and
  `@dagrejs/dagre` for the layout. `elkjs` is excluded: EPL-2.0 or GPL-3.0.

Reasons for plain CSS without Tailwind:
1. The look of Ceyx lives in one place, the design values of `design/`, not spread across
   thousands of class names in the markup.
2. Svelte already isolates each component's styles; Tailwind would add a second way to do it.
3. One dependency and one build step less, and a light or dark mode, or a customer's colors, is a
   change of values only.

## Verification
Versions, dates and licenses read from the npm registry and crates.io on 2026-12-07.
