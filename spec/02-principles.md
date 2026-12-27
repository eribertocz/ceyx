# 5. Principles

Every implementer reads this page. The principles add no behavior of their own: each one
summarizes rules written elsewhere. The last column names where it comes from. If a rule
seems to contradict a principle, that is a specification defect: the implementer stops and
reports it (PRI-22).

## Numbers
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-1** | Exact or error | Ceyx shows exactly the result Accipiter delivered, or an error. Never a partial, approximate or truncated result, and never an old figure as if it were current. | Vision 1; SC-9; SC-12 |
| **PRI-2** | Every aggregated number comes from Accipiter | Every aggregated number on screen or in an exported file (values, subtotals, totals, shares, prior periods, running figures) is a value Accipiter delivered; a total is always its own query, never a sum of rows. Context calculations (prior period, period to date, running figures) are context metrics of the Menura model or their own query. Ceyx computes only these four itself, from values it shows with their receipt: the difference and the percentage difference between two of them; the percentage of one over another (of a target, or of a total that is itself the answer of its own query); and the rank by the value shown, only over a complete set Ceyx holds. Ceyx never adds or averages, not even as a hidden check. The four are computed by the Ceyx server, never by the browser, in exact decimal arithmetic (9.3), and are marked "calculated in Ceyx" with their formula. Drawing is not computing: bar lengths, slice sizes and axis scales may be derived from the values. | Vision 1; 4.3; CON-10.6 |
| **PRI-3** | Rounding is only display | Ceyx MAY round a number for display, following the format of the language. The exact value is always reachable (tooltip, table view) and exported files carry the exact value. | SC-5; SC-9 |
| **PRI-4** | No receipt, no number | A result is shown only after its receipt is obtained, its signature verified and the result found to be the one the receipt signs (RCT-2). Otherwise the panel shows an error. | Vision 1; SC-6 |
| **PRI-5** | No semantics of its own | Ceyx defines no metrics, calculated fields or joins, and does not change the meaning of what the catalog says. | Vision; 4.3 |

## Access and silence
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-6** | Closed by default | Nothing is shown before sign-in, except through a public link. A person in no configured group does not get in. On doubt or failure, access is refused. | 2.1 |
| **PRI-7** | Roles never grant data | Ceyx roles decide what a person can do in Ceyx. What data they see is decided only by Accipiter and Menura, with that person's identity. Nobody, the administrator included, sees data with someone else's permissions. | 2.1; 2.2; 4.3 |
| **PRI-8** | Silence about what is hidden | Nothing reveals what a person may not see: references removed from definitions, the same message for "not allowed" and "does not exist", no names, counts or reasons. | Vision 4; 2.4 |
| **PRI-9** | Public only on purpose | Nothing is public unless an administrator publishes it. The public sees only a pinned version, with the data of the public identity, within limits of use. | 2.6; SC-11 |

## Time and coherence
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-10** | A dashboard is coherent | All the charts of a dashboard use one session: one model, one publication, one "today", one time zone (the session's, never the device's). Where the session has live tables, which have no fixed moment, the dashboard says so. Figures change only all at once, when the person decides or the session is renewed, saying what changed. | Vision 3; SC-4 |
| **PRI-11** | Always say from when | Every dashboard states the moment of its data ("Data as of") and marks past or stale data visibly. | SC-2; SC-4 |
| **PRI-12** | Time comes from the session | Relative dates and "today" come from the Accipiter session, never from the device clock. | SC-3 |
| **PRI-13** | Same address, same figures | The address of a view that names its moment (dashboard, version, view state, "as of" and reference date: "these exact figures", NAV-8) reproduces the same figures while its data can still be read. An address without a moment is a live view: it follows the data. | SC-3; SC-4 |

## Safety
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-14** | No data kept | Ceyx stores dashboard definitions, personal views, folders and links, map resources, the activity log, sessions and the minimum about each person (STO-2). It never stores results: not in its server, and in the browser only in the memory of the open window. A downloaded export belongs to the person who downloads it. | Vision; 2.8; 4.3 |
| **PRI-15** | Secrets and values are never shown | Access tokens, session tickets and link passwords never appear in addresses, logs, errors or exported files. Result values never appear in logs or errors. | 2.6 |
| **PRI-16** | Content is never code | Nothing written by an author or delivered by the model (titles, texts, descriptions, AI context) is executed: it is always shown as text. | SC-7 |
| **PRI-17** | Nothing is lost silently | No change overwrites another without notice; every publication stays in the history; deleting goes to a trash bin. | 2.5 |

## Behavior as a client
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-18** | One failure stays local | A chart that fails does not stop the others; a part that fails does not stop the application. | SC-2; SC-12 |
| **PRI-19** | Considerate client | Ceyx asks only for what is visible, groups the queries of a dashboard, respects the waiting time Accipiter states and never retries in a loop. | SC-2; SC-12 |
| **PRI-20** | A consumer of Accipiter | Ceyx uses only what Accipiter has published, asks for needs, and never works around a refusal. | 4.5 |

## Quality
| ID | Principle | Rule | Comes from |
|---|---|---|---|
| **PRI-21** | For everyone | WCAG 2.2 level AA; every chart readable as a table; Spanish and English. | 4.1 |
| **PRI-22** | What is undefined is not invented | A behavior this specification does not define is a specification defect: it is reported and decided, never settled in code. | — |
| **PRI-23** | Standards at the edges | OAuth 2.1 and OpenID Connect, HTTP, Apache Arrow, JSON Schema, JSON canonical form (RFC 8785), JWS, RFC 9457 errors, Server-Sent Events, OpenTelemetry, the Design Tokens format, WCAG 2.2, BCP 47, PMTiles. | — |
| **PRI-24** | Parity | Whatever an author can build in the editor, a program can build through the same dashboard definition, the same edit operations and the same checks; the editor has no private function. A program builds drafts; only a person publishes, shares or creates links. | 6.7; CON-5; TST-2 |
| **PRI-25** | Every screen is Ceyx's | Every screen a person uses in the platform belongs to Ceyx, reading or editing: its own, and the pieces of other modules it hosts as their host. A module without screens gets them in Ceyx; Ceyx never answers that a screen is another module's. | 6.9 |
| **PRI-26** | One owner per part of the model | Menura owns the OSSIE format and its validation; Ceyx owns writing the model (its editor, drafts, history and who may edit); Mergus owns publishing it with the data. | 6.9 |
| **PRI-27** | One form only | Before 1.0.0 what is replaced is retired in the same version, with all its code: nothing reads the old form, warns of it or converts it. From 1.0.0 it goes on working, with a notice, until the next major version. The stored data follows the same rule: only the current form is known, and anything else is invalid. A contract another project reads never breaks without a new version of its own. | RDM-8.14 to RDM-8.16 |
