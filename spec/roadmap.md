# 21. Roadmap

The order in which Ceyx is built, from 0.1.0 to 1.0.0: what enters each version, what it needs
from Accipiter, and the gates a version must pass. It applies D-6 (complex features have
their own versions), D-7 (premium everywhere), D-8 (the maintainer approves each milestone
and each issue before work starts) and D-27 (hosting is part of 1.0).

## RDM-1 Principles

- **RDM-1.1.** Semantic versioning. Before 1.0.0 a minor version may change the contracts,
  listed in its release notes; at 1.0.0 they are frozen (CON-1.3).
- **RDM-1.2.** A version is released only when all its gates pass in CI (RDM-3).
- **RDM-1.3.** Every version leaves something a person can use end to end. No version
  delivers half a function; what does not exist yet answers "not yet available" with the
  version that brings it.
- **RDM-1.4.** Security and the receipt are never postponed: from the first version that
  shows a figure (0.4.0), every figure has a verified receipt (RCT-1.1), and no version
  relaxes a rule of sign-in, isolation or silence to arrive sooner.
- **RDM-1.5.** Quality is never postponed either (D-7): a version closes with its quality
  bar met, not with a list of things to polish later.
- **RDM-1.6.** One version, one theme. A complex feature never shares a version with
  unrelated work (D-6).
- **RDM-1.7.** Ceyx is built against what Accipiter has published and tested with a test
  implementation of its contracts; a version is released only after its tests pass against
  the real Accipiter version it names (4.5).
- **RDM-1.8.** The order of the versions does not change without the maintainer's approval.

## RDM-2 Path to 1.0.0

| Version | Theme | What enters | Specification | Needs Accipiter | At the end a person can |
|---|---|---|---|---|---|
| 0.1.0 | Foundations | Repository, CI, architecture rules and doors, contracts with schemas, examples and test kit, configuration and `ceyx check`, storage and its measurement (STO-12) | 8, 9, 11.1, 13, 19 (part), 22 to 24 | — | Validate contracts and a configuration; storage proven under load |
| 0.2.0 | Sign-in and frame | Sign-in, sessions, roles, sign-out; the application frame, the design system and its tokens, languages, light and dark, error screens, health checks | 12, 10.1, 10.4 (frame), 20 | 0.2.0 | Sign in and move around an empty Ceyx |
| 0.3.0 | Library | Folders and grants, entries, drafts, publish, history, trash, search, favorites and recents, activity log, the Administration screen for them | 2, 11.6, 11.5 (activity), 19 (part) | 0.2.0 | Organize, share and find dashboards (imported as files) |
| 0.4.0 | First figure | Accipiter client, planner for values, panel request and result, receipt checks, KPI card, the eight panel states, the receipt in plain words | 8.3, 8.4, 11.4, 17 (part), 10.3, 10.5 (states, receipt) | 0.3.0 | Open a dashboard of KPI cards with verified receipts |
| 0.5.0 | Chart engine | Own engine; bar, line, area, pie, table view; every quality rule and motion rule with image tests | 14 (part), 10.6 | 0.3.0 | Read dashboards with the core charts at full quality |
| 0.6.0 | The dashboard | Layout and sizes, the four navigation layouts, groups, the single-page rules, sessions and "new data", "see as of", view state in the address, command palette, screen mode, print | 10.2, 10.4, 11.4 (view state) | 0.4.0 | Use a complete dashboard as a reader |
| 0.7.0 | Receipt and export | Verify online, compare, receipt of the dashboard; "What changed"; CSV and Excel export; definition as a file | 17, 18 (part), 25 | 0.6.0 | Prove and take away any figure |
| 0.8.0 | Filters | Every control, the four scopes, chips, reach in view, cascades, personal views | 10.5 (filters), 11.2 (filters) | 0.8.0 | Filter any dashboard and save views |
| 0.9.0 | Editor I | Catalog, building a panel, suggestion, canvas, properties, structure, edit operations, undo, draft safety, check and publish; read-only model explorer | 10.8 (part), 10.10, 11.2, 11.3, 14 (suggestion) | 0.8.0 | Build and publish a dashboard |
| 0.10.0 | Pivot table | The whole of the pivot table: structure, totals, blocks, order, format, selection, Excel with structure | 10.7 (table), 15 (PVT-1 to PVT-5, PVT-7) | 0.11.0 | Analyze very large tables |
| 0.11.0 | Drill and cross-filter | Drill in its three ways, path, "break down by", linked panels, breakdown tree; cross-filter; exploration without saving | 10.7 (drill), 10.9, 15 (PVT-6) | 0.11.0 | Go from a figure to its detail anywhere |
| 0.12.0 | Chart catalog II | Combined, scatter, waterfall, bullet, slope, rank over time, heatmap, calendar, treemap, funnel, flow, radar, small multiples; notes on charts | 14 | 0.11.0 | Use the whole chart catalog |
| 0.13.0 | Maps | Regions, points, density, flows; base map and boundaries; starter pack | 16 | 0.11.0 | See data on maps |
| 0.14.0 | Editor II and programs | Library of panels, choices for the reader, conditions, buttons, detail window by the author, "see the states", speed, patterns, add by typing; the program door, intents and proposals; Parquet export | 10.8 (rest), 11.2 (intent), 11.3 (propose), 12 (programs), 18 (rest) | 0.11.0 | Build advanced dashboards, by hand or through a program |
| 0.15.0 | Public and phone | Public links end to end; the phone experience of every screen | 2.6, 11.6 (links), 12 (public), 10.x (phone) | 0.11.0 | Share with the public; read on a phone |
| 0.16.0 | Host | Pieces of other modules mounted in the frame: manifest, messages, tokens, search, references, the signed statement | 11.7 | 0.11.0 | Use Mergus's screens inside Ceyx |
| 0.17.0 | Hardening | Every speed target measured, full accessibility review, injected failures, upgrade from every earlier version, security review | 4 (speed), 24 | 0.15.0 | Release candidate |
| **1.0.0** | — | Nothing new. Every gate; contracts frozen | — | 1.0.0 | **Ceyx 1.0** |

- **RDM-2.1.** Exactly which rules enter each version is its coverage scope
  (`spec/coverage/<version>.md`), which is the authority: every rule enters exactly one
  version.
- **RDM-2.2.** Before each version starts, the specification author presents it to the
  maintainer: what it delivers, its quality bar (reference mockups to approve), its issues
  (D-8). Work starts only after approval.

## RDM-3 Gates

| Gate | Checkable criterion | Since |
|---|---|---|
| Conformance | Every rule in the version's scope has a passing test that names it; every row of the "Test cases" tables is a passing test | 0.1.0 |
| Contracts | Every example meets its schema; the test kit passes; a changed schema raised its version; every example of earlier versions is still read (CON-1.15) | 0.1.0 |
| Security | Sign-in attack cases, requests from other sites, isolation between people, silence ("not found" equals "someone else's"), nothing secret in logs | 0.2.0 |
| Receipt | No figure reaches a screen or a file without a verified receipt; tested with a wrong signature, a changed value and Accipiter's keys unreachable | 0.4.0 |
| Quality bar | The reference mockups of the version approved by the maintainer; image tests against them; every rule of 10.x in scope has its test | 0.2.0 |
| Accessibility | Automatic checks without findings; keyboard tests of every function; the manual checklist of WCAG 2.2 AA signed for the version | 0.2.0 |
| Speed | The targets of the scope that apply, measured on the reference machine | 0.4.0 |
| Parity | Every editor function has a case that builds the same result from the definition alone; browser and program door give the same answers | 0.9.0; doors from 0.14.0 |
| Real neighbors | The suite passes against the real Accipiter version named, Keycloak and Ory Hydra, and a real object store | 0.2.0 |
| Compatibility | Version N+1 reads the storage and the documents of N; N and N+1 serve together | 0.3.0 |
| Platforms | The server builds and passes on the four platforms; the browser application passes on the last two versions of Chromium, Firefox and Safari | 0.1.0; browsers from 0.2.0 |

## RDM-4 What a version leaves out

- **RDM-4.1.** Before 1.0.0, a function that does not exist yet answers
  `CYX_NOT_YET_AVAILABLE` with its name and version, and the interface does not offer it.
- **RDM-4.2.** A function is delivered in a smaller form only if that form meets every rule
  that applies to it. Never a looser rule.
- **RDM-4.3.** Until the Accipiter version that brings a call is adopted, Ceyx uses the form
  below. Each form obeys every rule; it is only slower or says less. The planner hides the
  difference behind one interface (8.3), so adopting the call changes no dashboard.

| Call of Accipiter (its version) | Form until then |
|---|---|
| Batch (0.11.0) | The queries of a screen go one by one, in parallel within the limits, each with its receipt |
| Check and estimate (0.11.0) | Validity from the catalog and "what can be combined"; the cost is shown as "not known", never invented |
| Pages (0.11.0) | A table asks only what one query answers within Accipiter's limits; above them it refuses with the limit and offers a filter (PRI-1). The pivot table enters with pages |
| Background jobs and export (0.11.0) | An export is built from one query within the limits; a larger one is refused with the limit until background jobs exist |
| Capabilities (0.8.0) | The Accipiter version comes from the configuration and is confirmed by its health answer |
| External lane (0.9.0) | Public links enter after it (0.15.0) |

## RDM-5 What Ceyx needs from others

| From | What | For |
|---|---|---|
| # | From | What | For | Until then |
|---|---|---|---|---|
| RDM-5.1 | Accipiter | The version of each row of RDM-2; 1.0.0 for Ceyx 1.0.0 | Everything that shows data | RDM-4.3 |
| RDM-5.2 | Menura, through Accipiter | Stable `id` and `business` data of items (Menura 1.4.0) | Renames without breaks; unit, owner, certification | Matched by name; values absent |
| RDM-5.3 | Menura, through Accipiter | How a metric adds, in the catalog | Part-of-whole charts that state it | Totals are their own query; a part-of-whole chart warns (CHT-1.4) |
| RDM-5.4 | Menura, through Accipiter | Subtotals of several levels in one request | A faster pivot table | One query per level (PVT-2) |
| RDM-5.5 | Menura, through Accipiter | Row listings | "See the rows" one by one | Drill stops at the finest grouped level |
| RDM-5.6 | Menura, through Accipiter | Filter on the result of a metric | "Only products above 1 000" | Not offered |
| RDM-5.7 | Menura, through Accipiter | Windows, ranking, top N; hierarchies | Running totals, "top 10 and the rest", uneven hierarchies | Not offered; rank of what is on screen only (PRI-2) |
| RDM-5.8 | Menura | A structured form of filter, values apart from the text | No producer writes expression text | Ceyx writes the expression with bound values (CON-3) |
| RDM-5.9 | Menura | Marks on a field: ordered; latitude, longitude, region | Suggestions for charts and maps | The author chooses the fields |
| RDM-5.10 | Accipiter | The metadata field of the receipt in Parquet and Arrow files; test cases of the result fingerprint | RCT-2, CON-11.4 | Ceyx's own field name, changed when Accipiter fixes one |
| RDM-5.11 | Mergus | Its pieces and manifest; agreement on the sandboxed frame, the request relay and the signed statement | 0.16.0 | — |
| RDM-5.12 | Identity provider | What 6.5 lists | 0.2.0 | — |

A need that is not met when its version starts does not stop the version: the function that
depends on it stays out, named in the release notes, and the rule for it stays in the
specification for the version that can deliver it.

## RDM-6 After 1.0

In this order unless the maintainer changes it: the model editor, in several
versions of its own; two authors editing at once; comments on dashboards; texts in several
languages; a whole dashboard as PDF or image; the optional MCP door; custom chart types.

## RDM-7 What 1.0.0 guarantees

Contracts frozen in major version 1; every rule of this specification with its test; the
speed targets of the scope met; WCAG 2.2 AA; upgrade from any 0.x that the release notes
name; and the three promises of the vision.
