# 6. Place in the platform (approved 2026-12-07)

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
  nuc[Nucifraga, later] -.side panel.-> ceyx
  nuc -.MCP door.-> acc
```

## 6.2 Who Ceyx talks to
| System | For | How |
|---|---|---|
| Browser of the person or visitor | Show the application | HTTPS; nothing installed |
| Company identity provider | Sign-in and groups of people; the token of the public identity (a machine client) | OAuth 2.1 and OpenID Connect |
| Accipiter | Everything about data and the model: catalog, sessions, queries, receipts, values, freshness, jobs | API `/v1` and its published contracts |
| Ceyx storage | Dashboard definitions, map resources, activity log, minimal data about people | Object storage or a local folder |

## 6.3 Who Ceyx never talks to
- Menura, Mergus, DuckLake, ClickHouse or any data store: everything goes through Accipiter.
- Any third-party service on the internet: no usage analytics, no external fonts, no external map
  tiles, no content delivery networks. A Ceyx installation works inside a closed network.
- Mail services: Ceyx 1.0 sends no email.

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

- Ceyx is tested with the identity providers Accipiter uses as reference (Keycloak and Ory Hydra).

## 6.6 When a neighbor is down
| Down | What happens |
|---|---|
| Identity provider | Nobody can sign in; sessions already open continue until their token expires; public links keep working while the public token is valid |
| Accipiter | Dashboards and folders can still be browsed; every chart shows "Data not available now" with its reason; no old figure is shown as current |
| Ceyx storage | Ceyx does not start, or refuses to save; nothing is saved halfway |

## 6.7 Nucifraga, later
- Nucifraga never depends on Ceyx. Ceyx shows its assistant as a side panel.
- Nucifraga reaches data only through Accipiter (its MCP door), with the person's own identity and
  permissions.
- Ceyx is built so that an assistant can build and change dashboards and analyze data (decision
  D-9): whatever an author can build, a program can build through the same dashboard definition,
  the same edit operations and the same checks. An assistant builds; a person publishes.
- What Ceyx passes to the panel (the dashboard, tab, filters and selection being viewed), the
  actions the panel may ask for, and proposed changes shown one by one to accept or reject, are
  specified when Nucifraga 1.0 exists. Nothing in Ceyx 1.0 depends on it.

## 6.8 Decided in level 2
- The browser never calls Accipiter: the Ceyx server stands between them and holds the access
  tokens (8.2).

## Open verification
- Keycloak and Ory Hydra as reference providers: confirmed in the Accipiter specification
  (TST-3.2: Keycloak 26.4 or later and Ory Hydra 2, run in CI). Still to verify in the chapter
  "Sign-in": how each one gives Ceyx the person's groups (Hydra through its token hook).
