# 6. Place in the platform

## 6.1 Context
```mermaid
flowchart LR
  person[Person<br/>browser] --> ceyx[Ceyx<br/>web application and its server]
  visitor[Public visitor<br/>browser] --> ceyx
  ceyx -->|sign-in of people;<br/>token of the public identity| idp[Company identity provider]
  ceyx -->|API v1| acc[Accipiter]
  ceyx --> store[(Ceyx storage)]
  acc --> menura[Menura]
  acc --> data[(DuckLake / ClickHouse<br/>published by Mergus)]
  program[Program acting<br/>for a person] -->|program door| ceyx
  ceyx -->|requests of a hosted piece,<br/>with a signed statement| module[Another module<br/>whose pieces Ceyx hosts]
  nuc[Nucifraga, later] -.side panel.-> ceyx
  nuc -.HTTP door.-> acc
```

## 6.2 Who Ceyx talks to
| System | For | How |
|---|---|---|
| Browser of the person or visitor | Show the application | HTTPS; nothing installed |
| Company identity provider | Sign-in and groups of people; the token of the public identity (a machine client) | OAuth 2.1 and OpenID Connect |
| Accipiter | Everything about data and the model: catalog, sessions, queries, receipts, values, freshness, jobs | API `/v1` and its published contracts |
| Ceyx storage | Everything of STO-2: definitions, views, folders, links, map resources, activity log, sessions, minimal data about people | S3-compatible object storage or a local folder |
| A program acting for a person | Build and check drafts, read what the person may read | The program door, with the person's own token (SGN-8) |
| A module whose pieces Ceyx hosts (Mergus first) | Relay the requests of its pieces, with a statement signed by Ceyx of who acts (11.7) | The module's own API, from the Ceyx server |

## 6.3 Who Ceyx never talks to
- Menura, DuckLake, ClickHouse or any data store: every figure and everything about the
  model comes through Accipiter, the drafts of the model editor included (6.9). Ceyx reaches
  another module only to relay the requests of that module's own pieces (11.7); it never
  reads that module's data for itself.
- Any third-party service on the internet: no usage analytics, no external fonts, no external map
  tiles, no content delivery networks. A Ceyx installation works inside a closed network.
- Mail services on the internet: Ceyx sends email only through the company's own mail
  service (SMTP), configured by the administrator, for alerts and subscriptions (0.18.0). It
  keeps no copy of what it sends.

## 6.4 One installation, one Accipiter
- A Ceyx installation works with exactly one Accipiter, that is, one environment (an Accipiter
  session belongs to one environment).
- Test and production are separate installations. A dashboard moves between them as a file
  (export and import).

## 6.5 What an installation needs from its neighbors
| Neighbor | Needs |
|---|---|
| Identity provider | OpenID Connect sign-in with authorization code and PKCE; a claim with the person's groups. If public links are used: a machine client for the public identity, on its own issuer, separate from the people's issuer |
| Accipiter | Ceyx's issuer accepted; scopes `accipiter:discover` and `accipiter:query` for readers and authors. If public links are used: the public issuer declared with `user_type = external` and `allow_external_machines = true`, the public client's `client_id` in `machine_clients`, its own roles; its traffic goes through the `external` lane. No `allowed_origins`: the browser never calls Accipiter (8.2) |
| Menura model | Permissions for the public identity, if public links are used |
| A hosted module | Its manifest accepted by the administrator; Ceyx's public keys, to check the signed statement (CON-22.3) |
| Programs | A client of their own at the same identity provider; tokens whose audience names this Ceyx, with the scopes `ceyx:read` or `ceyx:edit` (SGN-8) |

- Ceyx is tested with the identity providers Accipiter uses as reference (Keycloak and Ory Hydra).

## 6.6 When a neighbor is down
| Down | What happens |
|---|---|
| Identity provider | Nobody can sign in; sessions already open continue until their token expires; public links keep working while the public token is valid |
| Accipiter | Dashboards and folders can still be browsed; every chart shows "Data not available now" with its reason; no old figure is shown as current |
| Ceyx storage | Ceyx does not start, or refuses to save; nothing is saved halfway |
| A hosted module | Its pieces show "not available now"; everything else works (CON-20.6) |

## 6.7 Nucifraga, later
- Nucifraga never depends on Ceyx. Ceyx shows its assistant as a side panel.
- Nucifraga reaches data only through Accipiter (its HTTP door), with the person's own identity and
  permissions.
- Ceyx is built so that an assistant can build and change dashboards and analyze data (decision
  D-9): whatever an author can build, a program can build through the same dashboard definition,
  the same edit operations and the same checks. An assistant builds; a person publishes.
- What Ceyx passes to the panel (the dashboard, tab, filters and selection being viewed), the
  actions the panel may ask for, and proposed changes shown one by one to accept or reject, are
  specified with the version of Ceyx that brings each (#828 holds what Nucifraga asked, the answers
  and their versions). Nothing in Ceyx depends on Nucifraga.
- The assistant belongs to the whole platform, in every module where it can help, and not to the
  building of dashboards alone (the maintainer, 2026-12-23).
- The maintainer expects Menura and Accipiter to offer an ontology of the business, once a first
  version of it is released in Apache Ossie, the format of the model (6.9). Until then no rule of
  Ceyx names it. When it is released, Ceyx reads it through Accipiter, as the rest of the model.

## 6.8 Between the browser and Accipiter
- The browser never calls Accipiter: the Ceyx server stands between them and holds the access
  tokens (8.2).

## 6.9 Every screen is Ceyx's
This section applies PRI-25 and PRI-26.

- Every screen a person uses in the platform belongs to Ceyx: its own, and the
  pieces of other modules it hosts (11.7). A module without screens of its own (Menura,
  Accipiter) gets its screens in Ceyx; Mergus keeps the screens of its loads, hosted by Ceyx.
- The OSSIE model has three owners, one part each. Menura owns the format, its
  rules and `validate`. Ceyx owns writing it: the model editor, its drafts, its history and
  who may edit it. Mergus owns publishing it with the data (`ossie/<model_hash>.yaml`): it
  validates again with Menura and publishes nothing that fails.
- The model editor (0.19.0, RDM-2) talks to Accipiter alone. Each draft is validated by
  Menura through Accipiter, which registers nothing for it (RDM-5.32). Publishing a version
  registers it in Accipiter and proposes it for activation, with the token of the person who
  publishes, who holds Accipiter's scope `accipiter:admin` (RDM-5.33); Accipiter validates it
  again and keeps its own copy. Ceyx hands nothing to Mergus: a published version can be
  downloaded as a file, and whoever operates Mergus places it in the project Mergus reads.
  Until the editor exists the model is written as a file, registered with Accipiter's own
  command, and Ceyx reads it through Accipiter.

## Verification
- Keycloak and Ory Hydra as reference providers: confirmed in the Accipiter specification
  (TST-3.2: Keycloak 26.4 or later and Ory Hydra 2, run in CI). How each one gives Ceyx the
  person's groups is in chapter 12.
