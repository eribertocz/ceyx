# 9. Technology (draft)

## 9.1 Rule for every dependency
A direct dependency is adopted only if it meets all of:
1. **No risk of abandonment:** releases in the last 12 months, security fixes, wide use, and not
   declared passively maintained or abandoned. A company, a foundation or a dedicated team behind
   it is preferred; a project led by one person is accepted only when the rest of the rule holds
   and replacing it is cheap.
2. A permissive open license (Apache-2.0, MIT, ISC, BSD). A tool used only by tests and never
   shipped MAY have a weak copyleft license (MPL-2.0).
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
| Storage (object storage or local folder, conditional writes) | `object_store` | Apache Arrow project (Apache Software Foundation) | 0.14.1 (2026-07); conditional write with `PutMode` |
| Reading results for export | `arrow` | Apache Arrow project | Accipiter TEC-3 |
| Excel export | `rust_xlsxwriter`, constant memory mode | Its author, maintainer of the XlsxWriter family for many years | 0.93 [To verify date] |
| Sign-in (OpenID Connect, authorization code with PKCE) | Written inside Ceyx over `hyper`; signatures checked with `aws-lc-rs` | Ceyx | As Accipiter does for tokens |
| Hash of public link passwords | PBKDF2-HMAC-SHA256 of `aws-lc-rs`, 600 000 iterations | AWS | Keeps one cryptographic library; [To verify] current OWASP guidance |

Reason for Rust: the same language, platforms, rules and already approved libraries as Menura and
Accipiter; one executable with the browser application embedded; no runtime to install.

## 9.4 Browser
| For | Choice | Maintained by | Verified |
|---|---|---|---|
| Language | TypeScript, strict mode | Microsoft | — |
| Framework | Svelte 5, runes mode forced by the compiler (`runes: true`), without SvelteKit | Svelte core team, funded by Vercel | 5.57 (2026-10) |
| Build | Vite 8 | Vite team (VoidZero) | Stable since 2026-03 |
| Base components (menus, dialogs, date pickers, combo boxes, tooltips) | Ark UI, inside the door `ui/` | Chakra Systems Inc.; behavior in Zag.js, shared by four frameworks | `@ark-ui/svelte` 5.24.2 (2026-09) |
| Fallback for base components | Zag.js directly, inside the same door | Chakra Systems Inc. | — |
| Table logic; long lists | TanStack Table v9 and TanStack Virtual (framework-agnostic cores) | TanStack | v9 announced 2026-08 |
| Own chart engine | D3 modules (scales, shapes, layouts, formats) | D3 project (Observable) | 7.9; module releases in 2026 |
| Specialized charts | Apache ECharts 6, tree-shaken | Apache Software Foundation | 6.1 (2026-05) |
| Maps | MapLibre GL JS; PMTiles | MapLibre organization; Protomaps | Checked 2026-12-07 |
| Results | `apache-arrow` (official JavaScript implementation) | Apache Arrow | 21.2 (2026-08) |
| Drag and drop (fields to the pivot table and charts, lists) | Pragmatic drag and drop, core package | Atlassian | Apache-2.0; [To verify] latest release date |
| Dashboard grid (move and resize) | Gridstack, if a test of keyboard use and touch passes; otherwise written inside Ceyx on Pragmatic drag and drop | Gridstack: its maintainers | [To verify] release in the last 12 months |
| Numbers, dates and plurals per language | The browser's own `Intl` | Browser vendors | No dependency |
| Interface texts in Spanish and English | Written inside Ceyx: one catalog per language, checked for missing keys | Ceyx | No dependency |
| Exact decimal arithmetic (difference, percentage difference, rank: PRI-2) | Written inside Ceyx on the native `BigInt` | Ceyx | No dependency |
| Tests | Vitest; Playwright (screenshot comparison, keyboard tests); axe-core for automatic accessibility checks | Vitest team (VoidZero); Microsoft; Deque | axe-core is MPL-2.0, test only |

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

## 9.7 Change to the architecture (needs approval)
Exports move to the server: CSV, Excel and Parquet are all built by the Ceyx server and streamed
to the browser, never stored. The server runs the same plan in the same Accipiter session, so
the rows are exactly the ones shown. Reasons: exact values with no conversion in the browser, no
size limit of the browser's memory, one export path for the three formats, and no browser Excel
library meets 9.1. Changes the rows "Browser application" of 8.1 and "Export" of 8.6.

## Open verification
Every row marked [To verify], checked against its official source before this chapter is approved.
