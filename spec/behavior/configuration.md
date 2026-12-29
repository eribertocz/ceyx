# 27. Configuration

Every key of the configuration of an installation: its name, its type, its default, its bounds
and the rule that uses it. ADM-2 says how the file is read and checked; this chapter is the
closed list ADM-2.1 refers to; from 0.4.0, with the keys REL-3 adds and without those of REL-3.9. A value marked [Default] in another chapter is changed only
through the key named here; a limit not listed here is a constant of the specification.

## CFG-1 The file

- **CFG-1.1.** The configuration is one TOML file (read with `toml`, chapter 9), given to `ceyx serve` and
  `ceyx check` by the option `--config` or the environment variable `CEYX_CONFIG`. Its schema
  is published with each release as `ceyx.config.schema.json` (JSON Schema 2020-12, CON-1),
  printed by `ceyx schema` (ADM-7.7) and built from the registry of keys of the version: the
  keys of this chapter whose rule is covered by that version.
- **CFG-1.2.** Keys are lower case words joined by `_`, grouped in the tables of CFG-2 to
  CFG-9. A key or a table that is not in this chapter is refused with
  `CYX_ADM_CONFIG_INVALID` (ADM-2.1); so is a value of the wrong type or outside its bounds.
  The error names the key as a JSON Pointer in `location` (`/session/idle`, an item of a list
  `/roles/authors/0`) and the bounds in `accepted` (both ends of a range, the words of a
  choice, the longest length of a list); it never holds a value written in the file.
- **CFG-1.3.** A key with a default may be left out; a key without one is required when its
  table is used, that is when the file holds that table with at least one key. Durations are
  written as an integer and one unit of `ms`, `s`, `m`, `h` and `d` (`"500ms"`, `"30s"`,
  `"10m"`, `"2h"`, `"30d"`); sizes as an integer and `KiB`, `MiB` or `GiB`, as written. The
  integer is `0` or has no leading zero; no sign, space, fraction or second unit (`"1h30m"` is
  refused). Bounds are inclusive.
- **CFG-1.4.** A secret is never a value of the file: the key holds `{ file = "<path>" }` or
  `{ env = "<NAME>" }` (SGN-2.1), the name of the form `[A-Z_][A-Z0-9_]*`. Keys that hold
  secrets are marked "secret" below. A secret is read after the file is checked; its value is
  the bytes of the file or of the variable without one final line end (`\n` or `\r\n`).
- **CFG-1.5.** The configuration is read once at start; a change takes effect on restart
  (ADM-2.4). Every server of one installation must have the same configuration, except
  `server.name`; a difference is shown in Health (ADM-2.4). What two servers compare is the
  hash of the configuration of STO-7.5. During an upgrade the servers of the newer version
  hold the keys it adds and those of the older one cannot (CFG-1.2): Health shows that
  difference until the last server of the older version stops, and it is no fault.
- **CFG-1.6.** The effective configuration, without secrets, is printed by
  `ceyx check --print` and is part of the support bundle (ADM-7).
- **CFG-1.7.** **Forms of values.** The types of the tables are these:

| Type | Form | `accepted` of a finding |
|---|---|---|
| path | A string of 1 to 4 096 bytes, an absolute path on the platform, used as written. Whether it names what the key needs is checked by the step that uses it (STO-4.10), not when the file is read | Empty |
| address | An absolute `http` or `https` address with a host, an optional port, no path but `/`, and no user, query or fragment | `http`, `https` |
| https address | An address whose scheme is `https` | `https` |
| issuer | An `https` address with a host, an optional port, an optional path and no user, query or fragment, as OpenID Connect Discovery 1.0 section 4 allows an issuer; compared with the `issuer` of the discovery document by exact text (SGN-2.2) | `https` |
| listening address | An IP address and a port, written `<IPv4>:<port>` or `[<IPv6>]:<port>`; the host is never a name; the port 1 to 65 535 | `1`, `65535` |
| destination | The word `stdout`, for `observability.logs` only, or an OTLP address: an `https` address with a host, an optional port, an optional path and no user, query or fragment (ADM-6.8). `http` is accepted only in development mode (ADM-8.8), from the version that brings it | `stdout` (for `observability.logs`), then `https` |
| credentials | One of the words `environment`, `web_identity` and `instance`, or the table `{ file = "<path>" }` naming the file of static keys of STO-4.17, a path; the table holds only `file` | `environment`, `web_identity`, `instance`, `file` |
| bucket, region | 1 to 63 characters of `a`–`z`, `0`–`9`, `-` and `.` | `1`, `63` |
| prefix | Empty, or 1 to 256 characters in the form of an object name (STO-4.11) | `0`, `256` |
| network | An IPv4 or IPv6 address, or a network in CIDR form (`192.0.2.0/24`, `2001:db8::/32`) whose bits after the prefix are zero; never a name | Empty |
| group | A string of 1 to 256 characters, compared by exact text (SGN-6.1) | `1`, `256` |
| shareable group | The table `{ group = "<group>", name = "<text>" }`: the group, and the name people see for it (ROL-1.5); the table holds only these two keys, both required | `group`, `name` |
| text | A string of 1 to 64 characters | `1`, `64` |
| color | `#` and six lowercase hexadecimal digits, `#rrggbb` | Empty |
| version | `MAJOR.MINOR.PATCH`: three decimals without a leading zero, at most 40 characters (CON-12.12) | Empty |
| locale | One of the list of DSG-4.12, in its order: `es-ES`, `es-MX`, `es-AR`, `es-BO`, `es-CL`, `es-CO`, `es-PE`, `es-US`, `en-US`, `en-GB` | The ten, in that order |

A list is checked item by item; an item that fails is a finding at the item (`/server/trusted_proxies/3`).
A list of the subset of a closed set (`identity.algorithms`) refuses an item written twice, at the
later item, and an empty list, at the key, accepting the set. In other lists a repeated item is
not a finding. A role list (CFG-3.7) that is written and empty is a finding at its key, with
`accepted` empty (SGN-2.1); one left out has its default.

- **CFG-1.8.** **Rules over several keys of 0.1.0.** They are checked once every single key is
  valid, in this order, and each that is broken is one finding `CYX_ADM_CONFIG_INVALID`:
  1. The table `storage` is required: without it, the finding is at `/storage`, accepting
     `folder` and `endpoint`.
  2. When the table `storage` is written, exactly one of `storage.folder` and
     `storage.endpoint` is written; otherwise the finding is at `/storage`, accepting `folder`
     and `endpoint`.
  3. With `storage.endpoint`, `storage.bucket` is required (at `/storage/bucket`).
  4. With `storage.folder`, the keys of object storage (`storage.endpoint`, `.bucket`,
     `.prefix`, `.region`, `.addressing`, `.credentials` and `.token_service`) are not
     written: one finding at each one written.

  `storage.folder`, `storage.endpoint` and `storage.bucket` are required only as this rule
  says, not by CFG-1.3. The default of `storage.token_service` is computed: that of CFG-5.14
  for the region in use; the effective configuration (CFG-1.6) shows the computed value.
- **CFG-1.9.** **Rules over several keys of 0.2.0.** They are checked after those of CFG-1.8,
  in this order, each broken one a finding `CYX_ADM_CONFIG_INVALID`:
  1. The tables `server`, `identity`, `keys` and `accipiter` are required: each missing one is
     a finding at its table (`/server`), accepting its required keys.
  2. Exactly one of `identity.client_secret` and `identity.client_key` is written: otherwise
     the finding is at `/identity`, accepting `client_secret` and `client_key`.
  3. Outside development mode (`server.development` false), `server.address` is `https`: an
     `http` address is a finding at `/server/address`, accepting `https` (ADM-8.3).
  4. In development mode, the host of `server.address` is `localhost`, an address of
     `127.0.0.0/8` or `::1`, and `server.listen` is an address of `127.0.0.0/8` or `::1`:
     otherwise the finding is at the key, accepting `localhost`, `127.0.0.1` and `::1`
     (ADM-8.8). A public address is any other.
- **CFG-1.10.** **Where in the file.** In the lines of ADM-7.6, a finding of the configuration says,
  after its place, ` at <file>:<line>`: the file as it was given, with each character that is not
  printable ASCII written `?`, and the line of the key, counted from 1. For a key that is missing it
  is the line of the header of its table, or 1 when the table is missing. A key that
  does not exist gives in `accepted` the keys of its table, in byte order; one retired is like any
  other that does not exist (RDM-8.14), so REL-3.9 leaves with this rule.

## CFG-2 Server and network

| Rule | Key | Type | Default | Bounds | Used by |
|---|---|---|---|---|---|
| CFG-2.1 | `server.address` | address | Required | Absolute, no path; `https` as CFG-1.9 says | ADM-8.3 |
| CFG-2.2 | `server.name` | text | The server's feed identity (CFG-2.15) | 1–64 characters | STO-5.1 |
| CFG-2.3 | `server.trusted_proxies` | list of networks | Empty | At most 32 | ADM-8.3 |
| CFG-2.4 | `server.drain` | duration | `30s` | `5s`–`300s` | ADM-8.6 |
| CFG-2.5 | `server.requests_in_progress` | integer | 2 000 | 100–100 000 | PRF-6.2 |
| CFG-2.6 | `server.event_streams` | integer | 10 000 | 100–100 000 | PRF-6.3 |
| CFG-2.7 | `server.overload_retry_after` | duration | `1s` | `1s`–`60s` | PRF-6.4 |
| CFG-2.8 | `server.shed_thresholds` | list of 6 percentages | 70, 75, 80, 85, 90, 100 | Rising, each 50–100, the last 100. Findings: another length, at the key (`6`); an item out of its bounds, at the item (`50`, `100`); one not greater than the one before, at the item (empty); a last one that is not 100, at the item (`100`) | PRF-6.5 |
| CFG-2.9 | `observability.logs`, `.traces`, `.metrics` | destination | Standard output; none; none | As ADM-6 | ADM-6 |
| CFG-2.10 | `server.listen` | listening address | `127.0.0.1:8443` | — | ADM-8.3 |
| CFG-2.11 | `server.tls_certificate`, `server.tls_key` | secret; secret | Required | As CFG-2.14 | ADM-8.3, ADM-8.11 |
| CFG-2.12 | `server.tls_1_2` | boolean | `false` | — | ADM-8.3 |
| CFG-2.13 | `server.development` | boolean | `false` | — | ADM-8.8 |

- **CFG-2.14.** Ceyx always serves TLS itself (ADM-8.11), behind a proxy or not. The
  certificate is PEM with 1 to 10 `CERTIFICATE` blocks, the server's own first; text outside
  the blocks is ignored. The key is exactly one PKCS#8 `PRIVATE KEY` block: RSA of 2 048 to
  8 192 bits, P-256, P-384 or Ed25519, and the key of the first certificate. Each is at most
  64 KiB; the dates of the certificate are not checked. Both are read in the step `secrets`
  (ADM-2.3): one that cannot be read is `CYX_ADM_SECRET_UNREADABLE`, one that fails its form
  `CYX_ADM_CONFIG_INVALID` at its key, with `accepted` empty. Configuration reads the form, the
  algorithm, the curve and the size from the DER; whether the key is the key of the first
  certificate is checked by Crypto (ENG-2.1) right after the step `secrets`, at start and in
  `ceyx check` alike, and one that is not is the same finding at `/server/tls_key`. TLS 1.3 only, and also 1.2 when
  `server.tls_1_2` is true.
- **CFG-2.15.** The default of `server.name` is the server's feed identity (STO-5.1), the 36
  characters of its uuid, new at each start: Rust's standard library cannot read the host
  name on the four platforms without `unsafe` or a new dependency. The installation guide
  recommends setting it (ADM-9.1).

## CFG-3 Sign-in and people

| Rule | Key | Type | Default | Bounds | Used by |
|---|---|---|---|---|---|
| CFG-3.1 | `identity.issuer` | issuer | Required | — | SGN-2.2 |
| CFG-3.2 | `identity.client_id`, `identity.client_secret` | text; secret | `client_id` required; `client_secret` as CFG-1.9 | — | SGN-2.3 |
| CFG-3.3 | `identity.algorithms` | list | `RS256`, `PS256`, `ES256`, `EdDSA` | A non-empty subset of the four | SGN-2.3 |
| CFG-3.4 | `identity.logout_hint` | boolean | `false` | — | SGN-2.3, SGN-7.1 |
| CFG-3.5 | `identity.groups_claim` | text | `groups` | 1–64 characters | SGN-2.4 |
| CFG-3.6 | `identity.groups_from` | `id_token` or `userinfo` | `id_token` | — | SGN-2.4 |
| CFG-3.7 | `roles.administrators`, `.authors`, `.readers` | lists of groups | Empty (left out); written, at least one group (CFG-1.7) | At most 1 000 groups each | ROL-1, SGN-2.5 |
| CFG-3.8 | `roles.shareable_groups` | list of shareable groups | Empty | At most 10 000; no two with one group, and no two with one name compared as CNV-4.2 says (a finding at the later item, at its `group` or its `name`) | ROL-1.5, ROL-3, SGN-2.5 |
| CFG-3.9 | `roles.wall_displays` | list of groups | Empty | At most 100 | SGN-4.9 |
| CFG-3.10 | `session.idle` | duration | `2h` | `5m`–`24h` | SGN-2.10 |
| CFG-3.11 | `session.longest` | duration | `12h` | `1h`–`7d`, and not under `session.idle` | SGN-2.10 |
| CFG-3.12 | `session.warn_idle` | duration | `2m` | `20s`–`10m` | SGN-2.10, SGN-4.7 |
| CFG-3.13 | `session.warn_longest` | duration | `5m` | `1m`–`30m` | SGN-2.10, SGN-4.7 |
| CFG-3.14 | `session.wall_display_longest` | duration | `30d` | `1d`–`90d` | SGN-2.10, SGN-4.9 |
| CFG-3.15 | `sign_in.attempt_life` | duration | `10m` | `2m`–`30m` | SGN-3.2 |
| CFG-3.16 | `sign_in.starts_per_address` | integer per minute | 20 | 5–1 000 | SGN-3.19 |
| CFG-3.17 | `sign_in.pending_attempts` | integer | 10 000 | 1 000–1 000 000 | SGN-3.19 |
| CFG-3.18 | `accipiter.invalid_token_brake` | integer per 60 s | 10 | 3–100 | SGN-5.7 |
| CFG-3.19 | `programs.enabled` | boolean | `false` | — | ADM-2.2, SGN-8 |
| CFG-3.20 | `programs.resource` | text | Required when `programs.enabled` | — | SGN-2.8 |
| CFG-3.21 | `programs.invalid_tokens`, `programs.refusal` | integer per 60 s; duration | 20; `5m` | 5–1 000; `1m`–`1h` | SGN-8.6 |
| CFG-3.22 | `public.enabled`, `public.issuer`, `public.client_id`, `public.client_secret` | boolean; address; text; secret | `false`; the rest required when enabled | — | SGN-2.7, SGN-9 |
| CFG-3.23 | `keys.signing` | list of secrets | Required | 1–4 keys, each one PKCS#8 `PRIVATE KEY` block, at most 64 KiB: Ed25519, which signs with `EdDSA`, or P-256, which signs with `ES256`; the `kid` of a key is the JWK thumbprint of its public key (RFC 7638, SHA-256, base64url without padding), never configured; no two with one `kid`, a finding at the later item; the first signs, the others are only published | SGN-11.1, SGN-11.2 |
| CFG-3.24 | `keys.sessions` | list of secrets | Required | 1–4 keys of 256 bits, each 64 lowercase hexadecimal digits, no two with one identifier; the first seals (SGN-4.12) | SGN-4.2, SGN-4.12 |
| CFG-3.25 | `identity.client_key` | secret | None; exactly one of it and `identity.client_secret` (CFG-1.9) | One PKCS#8 `PRIVATE KEY` block, at most 64 KiB: RSA of 2 048 to 8 192 bits, P-256 or Ed25519 | SGN-2.3, SGN-2.12 |

## CFG-4 Accipiter

| Rule | Key | Type | Default | Bounds | Used by |
|---|---|---|---|---|---|
| CFG-4.1 | `accipiter.address` | https address | Required | — | ADM-4.1 |
| CFG-4.2 | `accipiter.resource` | text | Required | — | SGN-2.6 |
| CFG-4.3 | `accipiter.version` | version | Required | Inside the matrix of RDM-4, checked from 0.5.0 (ADM-4.1) | ADM-4.1, RDM-4.5 |
| CFG-4.4 | `accipiter.background` | boolean | `false` | `true` only if the issuer grants `accipiter:background` | SGN-2.6, EXP-6.3 |
| CFG-4.5 | `accipiter.capabilities_refresh` | duration | `5m` | `1m`–`1h` | ADM-4.1 |
| CFG-4.6 | `accipiter.news_interval` | duration | `15s` | `5s`–`5m` | PRF-6.19 |
| CFG-4.7 | `accipiter.timeouts` | table of the durations of PRF-4.2 to PRF-4.11 | As PRF-4 | Each from half to four times its default | PRF-4.1 |
| CFG-4.8 | `accipiter.reference_time_step` | duration | `1m` | `0s` (off) to `1h` | PRF-6.18 |

## CFG-5 Storage

| Rule | Key | Type | Default | Bounds | Used by |
|---|---|---|---|---|---|
| CFG-5.1 | `storage.folder` | path | — | As CFG-1.8; a local folder of STO-4.10 | STO-4.9 |
| CFG-5.2 | `storage.endpoint`, `.bucket`, `.prefix` | address; bucket; prefix | —; —; empty | As CFG-1.8 | STO-4.7, STO-4.17 |
| CFG-5.3 | `storage.region` | region | `us-east-1` | — | STO-4.7 |
| CFG-5.4 | `storage.addressing` | `path` or `virtual_host` | `path` | — | STO-4.7 |
| CFG-5.5 | `storage.credentials` | credentials | `environment` | — | STO-4.7 |
| CFG-5.6 | `storage.fail_closed` | duration | `10s` | `5s`–`60s` | STO-5.10 |
| CFG-5.7 | `storage.feed_round` | duration | `2s` | `500ms`–`2s` | STO-5.3 |
| CFG-5.8 | `storage.snapshot_every`, `storage.snapshot_records` | duration; integer | `10m`; 5 000 | `1m`–`1h`; 500–100 000 | STO-5.5 |
| CFG-5.9 | `storage.sign_of_life` | duration | `30s` | `10s`–`60s` | STO-7.5 |
| CFG-5.10 | `storage.cleaning` | `server` or `command` | `server` | — | STO-9.9 |
| CFG-5.11 | `storage.removal_wait` | duration | `24h` | `1h`–`30d` | STO-9.3, STO-9.7 |
| CFG-5.12 | `storage.verify_every` | duration | `30d` | `1d`–`90d` | STO-11.6 |
| CFG-5.13 | `storage.draft_snapshot_edits` | integer | 50 | 10–1 000 | STO-6.1 |
| CFG-5.14 | `storage.token_service` | https address | `https://sts.<region>.amazonaws.com`, with the region of CFG-5.3 (CFG-1.8) | — | STO-4.20 |
| CFG-5.15 | `storage.cleaning_every` | duration | `24h` | `1h`–`7d` | STO-9.9 |

## CFG-6 Keeping times

| Rule | Key | Default | Bounds | Used by |
|---|---|---|---|---|
| CFG-6.1 | `keep.activity` | `400d` | `30d`–`3650d` | CON-15.5 |
| CFG-6.2 | `keep.trash` | `30d` | `1d`–`365d` | CON-16.8, ROL-5.4 |
| CFG-6.3 | `keep.draft_history` | `90d` | `7d`–`3650d` | STO-6.3 |
| CFG-6.4 | `keep.proposals` | `30d` | `1d`–`365d` | CON-5.10, STO-2.1 |
| CFG-6.5 | `keep.pending_exports` | `7d` | `1d`–`30d` | STO-2.1 |
| CFG-6.6 | `keep.link_uses` | `400d` | `30d`–`3650d` | CON-18.6, STO-2.1 |
| CFG-6.7 | `keep.feeds_after_snapshot` | `24h` | `1h`–`7d` | STO-2.1 |
| CFG-6.8 | `keep.browser_bundles` | `30d` | `1d`–`365d` | STO-2.1 |
| CFG-6.9 | `keep.stored_view_states` | `395d` (13 months) | `30d`–`3650d` | CON-8.6 |
| CFG-6.10 | `keep.unused_personal_folders` | `90d` | `7d`–`3650d` | ADM-3.7, ROL-8.3 |

## CFG-7 Limits of use

| Rule | Key | Default | Bounds | Used by |
|---|---|---|---|---|
| CFG-7.1 | `limits.requests_per_minute` | 300 | 30–10 000 | ADM-5.1 |
| CFG-7.2 | `limits.program_requests_per_minute` | 300 | 30–10 000 | ADM-5.1 |
| CFG-7.3 | `limits.panel_calls` | 2 | 1–8 | ADM-5.1 |
| CFG-7.4 | `limits.exports_running`, `limits.exports_waiting` | 2; 3 | 1–8; 0–20 | ADM-5.1, EXP-6.9 |
| CFG-7.5 | `limits.queries_waiting` | 500 | 50–5 000 | CON-9.13 |
| CFG-7.6 | `limits.event_streams_per_session` | 4 | 1–16 | CON-14.10 |
| CFG-7.7 | `limits.refused_acts_recorded` | 10 per minute | 1–100 | CON-15.9 |
| CFG-7.8 | `limits.excel_rows`, `limits.excel_cells` | 200 000; 1 000 000 | 10 000–1 048 575; 100 000–10 000 000 | EXP-4.5 |
| CFG-7.9 | `limits.excel_memory`, `limits.excel_at_once` | `256MiB`; 2 | `64MiB`–`2GiB`; 1–16 | EXP-4.5 |
| CFG-7.10 | `limits.imports_at_once` | 2 per server | 1–8 | EXP-7.5 |
| CFG-7.11 | `limits.catalog_cache`, `limits.catalog_recheck` | `256MiB`; `5m` | `32MiB`–`4GiB`; `1m`–`1h` | PRF-3.7 |
| CFG-7.12 | `limits.selection_members` | 1 000 | 100–10 000 | SEL-1.7 |
| CFG-7.13 | `limits.personal_views` | 50 per person and dashboard | 1–500 | CON-16.19, NAV-11.3 |
| CFG-7.14 | `limits.folder_depth` | 8 | 2–16 | CON-17.8 |
| CFG-7.15 | `limits.recent_dashboards` | 50 | 10–200 | CON-19.5 |
| CFG-7.16 | `limits.visit_gap` | `30m` | `5m`–`24h` | CON-19.7 |
| CFG-7.17 | `limits.opening_life` | `30m` | `5m`–`24h` | CON-9.10 |
| CFG-7.18 | `limits.fragment_length` | 1 500 characters | 500–4 000 | CON-8.5 |
| CFG-7.19 | `limits.capabilities_keep` | `5m` | `1m`–`15m` | CON-12.5 |
| CFG-7.20 | `limits.pivot_rows_per_page`, `limits.pivot_columns`, `limits.pivot_columns_most` | 200; 200; 1 000 | 50–1 000; 50–1 000; 200–5 000 | PVT-4.1 |
| CFG-7.21 | `limits.order_by_value_rows`, `limits.copy_cells` | 100 000; 100 000 | 10 000–1 000 000; 10 000–1 000 000 | PVT-3.2, PVT-4.1 |
| CFG-7.22 | `limits.print_rows`, `limits.print_panels` | 5 000; 60 | 500–50 000; 10–200 | LAY-2.3, LAY-2.7 |

## CFG-8 Drawing, maps and the browser

| Rule | Key | Default | Bounds | Used by |
|---|---|---|---|---|
| CFG-8.1 | `charts.most` | The "Most" column of CHT-6.2 | Each from a tenth to its default | CHT-6.2 |
| CFG-8.2 | `maps.points` | 250 000 | 1 000 to 1 000 000, never above the lane's `max_rows` | MAP-6.4, MAP-6.6 |
| CFG-8.3 | `maps.points_phone` | 50 000 | 1 000 to `maps.points` | MAP-6.4 |
| CFG-8.4 | `maps.detail_points`, `maps.flows`, `maps.regions` | 50 000; 10 000; 20 000 | Each from a tenth to its default | MAP-6.4 |
| CFG-8.5 | `maps.boundary_set_size`, `maps.boundary_set_shapes` | `50MiB`; 20 000 | `1MiB`–`500MiB`; 100–200 000 | MAP-4.6 |
| CFG-8.6 | `maps.tile_index_memory` | `64MiB` | `8MiB`–`1GiB` | MAP-3.7 |
| CFG-8.7 | `maps.live_per_page` | 8 | 1–16 | PRF-3.13 |
| CFG-8.8 | `browser.results_memory`, `browser.results_memory_phone` | `150MiB`; `50MiB` | `50MiB`–`1GiB`; `20MiB`–`300MiB` | PRF-3.9 |
| CFG-8.9 | `drawing.vector_marks`, `drawing.motion_chart`, `drawing.motion_page` | 2 000; 1 000; 3 000 | Each from a quarter to four times its default | PRF-3.28 to PRF-3.30 |
| CFG-8.10 | `screen_mode.jitter` | `60s` | `0s`–`600s` | PRF-5.6 |

## CFG-9 Content of the installation

| Rule | Key | Type | Default | Bounds | Used by |
|---|---|---|---|---|---|
| CFG-9.1 | `language.default` | language | `es` | A language of DSG-9 | DSG-9.2 |
| CFG-9.2 | `language.locale` | locale | `es-ES` | One of the list of DSG-4.12 | DSG-4.5, DSG-4.12 |
| CFG-9.3 | `brand.name`, `brand.logo_light`, `brand.logo_dark`, `brand.color`, `brand.typeface` | text; path; path; color; list of 2 to 4 paths | None (Ceyx's own look) | As ADM-10 and DSG-2.5 | ADM-10 |
| CFG-9.4 | `links.allowed_hosts` | list of host names | Empty | At most 200 | ADM-2.2, CON-3.12 |
| CFG-9.5 | `help.address` | https address | None (the Help entry is not shown) | — | NAV-1.5 |
| CFG-9.6 | `modules.manifests` | list of manifest addresses | Empty | At most 20 | CON-20.4 |
| CFG-9.7 | `modules.ready_wait`, `modules.statement_life`, `modules.search_wait` | durations | `5s`; `60s`; `800ms` | `1s`–`30s`; `10s`–`300s`; `200ms`–`5s` | CON-22.3, CON-22.4, CON-24.3 |
| CFG-9.8 | `modules.request_body`, `modules.messages_per_second` | size; integer | `1MiB`; 50 | `64KiB`–`16MiB`; 5–500 | CON-22.10 |
| CFG-9.9 | `public.link_requests`, `public.address_requests`, `public.queries` | integers per minute | 600; 60; 20 | 10–10 000; 5–1 000; 1–600 | CON-18.12 |
| CFG-9.10 | `public.password_life`, `public.password_failures`, `public.password_hashes` | duration; integer per 15 minutes; integer | `12h`; 10; 4 | `10m`–`7d`; 3–100; 1–32 | CON-18.9, CON-18.11 |
| CFG-9.11 | `brand.chart_palette_light`, `brand.chart_palette_dark` | lists of colors | None (no `company` palette) | Eight `#rrggbb` each, both or neither; accepted by DSG-3.11 | DSG-3.11 |

## Errors

This chapter defines no code. A configuration that cannot be read is refused with the codes of
ADM-2.1: `CYX_ADM_CONFIG_INVALID` and `CYX_ADM_SECRET_UNREADABLE`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A file with an unknown key `session.idel` | `CYX_ADM_CONFIG_INVALID` naming the key | CFG-1.2 |
| 2 | `session.idle = "3m"` | Refused, naming the bound `5m` | CFG-1.2, CFG-3.10 |
| 3 | `session.longest = "1h"` with `session.idle = "2h"` | Refused | CFG-3.11 |
| 4 | `identity.client_secret = "abc"` written as a value | Refused: a secret must be `file` or `env` | CFG-1.4 |
| 5 | A minimal file: the required keys only | Starts; `ceyx check --print` shows every default of this chapter | CFG-1.3, CFG-1.6 |
| 6 | `maps.points = 2000000` | Refused, naming the bound | CFG-8.2 |
| 7 | Two servers whose `roles.administrators` differ | Shown in Health within 2 minutes | CFG-1.5 |
| 8 | `ceyx check --print` with a secret configured | The key is shown as `file` or `env`, never its value | CFG-1.6 |
| 9 | Every `[Default]` of the specification | Has a key in this chapter (a test of the build, against the generated index) | CFG-1.2 |
| 9a | A file without the table `keys` | `CYX_ADM_CONFIG_INVALID` at `/keys`, accepting `sessions` | CFG-1.9 |
| 9b | Both `identity.client_secret` and `identity.client_key`; neither | One finding at `/identity` each time | CFG-1.9 |
| 9c | `server.address = "http://ceyx.example.com"` without development mode | Refused at `/server/address`, accepting `https` | CFG-1.9 |
| 9d | Development mode with `server.address = "http://ceyx.example.com"`; with `server.listen = "0.0.0.0:8443"` | Refused at the key each time | CFG-1.9 |
| 9e | Development mode, `http://localhost:8443` and `127.0.0.1:8443` | Accepted | CFG-1.9 |
| 9f | `server.listen = "ceyx.example.com:443"`; `"[::1]:0"`; `"[::1]:8443"` | Refused; refused; accepted | CFG-1.7, CFG-2.10 |
| 9g | A key file holding two `PRIVATE KEY` blocks; an RSA key of 1 024 bits; a key that is not the key of the first certificate | `CYX_ADM_CONFIG_INVALID` at `/server/tls_key`, each | CFG-2.14 |
| 9h | A certificate file of 11 blocks; of 65 KiB | `CYX_ADM_CONFIG_INVALID` at `/server/tls_certificate`, each | CFG-2.14 |
| 9i | No `server.name` | The effective configuration shows the feed identity of this start | CFG-2.15 |
| 9j | `identity.client_key` holding a P-384 key | `CYX_ADM_CONFIG_INVALID` at `/identity/client_key` | CFG-3.25 |
| 9k | `server.trusted_proxies = ["10.0.0.1/8", "proxy.example.com", "10.0.0.0/8"]` | Findings at `/server/trusted_proxies/0` and `/1`; the third accepted | CFG-1.7 |
| 9l | `identity.algorithms = ["RS256", "RS256"]`; `= []` | A finding at `/identity/algorithms/1`; one at `/identity/algorithms` accepting the four | CFG-1.7, CFG-3.3 |
| 9m | `roles.authors = []`; `roles.readers = ["", "Sales"]`; the three role keys left out | A finding at `/roles/authors`; one at `/roles/readers/0`; accepted | CFG-1.7, CFG-3.7, SGN-2.1 |
| 9n | `language.locale = "es-UY"`; `brand.color = "#1A73E8"`; `brand.typeface` with one path | Refused at each key; the first accepting the ten locales | CFG-1.7, CFG-9.2, CFG-9.3 |
| 9o | `identity.issuer = "https://id.example.com/realms/ceyx"`; `= "https://id.example.com/realms/ceyx?x=1"`; `= "http://id.example.com"` | Accepted; refused at `/identity/issuer`, accepting `https`; refused the same way | CFG-1.7, CFG-3.1 |
| 9p | `roles.shareable_groups = [{ group = "bi-sales", name = "Sales" }, { group = "bi-sales-eu", name = "sales" }]`; an item without `name`; an item with a third key | A finding at `/roles/shareable_groups/1/name`; one at the item, accepting `group` and `name`; the same | CFG-1.7, CFG-3.8 |
| 9q | `keys.signing` holding an RSA key; a P-384 key; the same Ed25519 key twice; five keys | `CYX_ADM_CONFIG_INVALID` at `/keys/signing/0`; at `/keys/signing/0`; at `/keys/signing/1`; at `/keys/signing`, each | CFG-3.23, SGN-11.1 |
| 9r | Two servers that differ only in `server.name`; in the order of `roles.readers`; in a key of `keys.signing` | The same hash, no difference in Health; different hashes, shown; different hashes, shown | CFG-1.5, STO-7.5 |
| 10 | `storage.region = "EU West"; `storage.prefix = "a//b"`; `storage.credentials = { file = "relative" }` | Refused at each key, naming what is accepted | CFG-1.7 |
| 11 | No table `storage`; both `storage.folder` and `storage.endpoint`; `storage.endpoint` without `storage.bucket`; `storage.folder` with `storage.region` | One finding each, at `/storage`, `/storage`, `/storage/bucket` and `/storage/region` | CFG-1.8 |
| 12 | `observability.traces = "http://collector:4318"` outside development mode; `observability.metrics = "stdout"` | Refused at each key | CFG-1.7 |
| 13 | A file `ceyx.toml` with `server.listen` in its line 4; one without the table `keys`; one whose path has a `ñ` | `at ceyx.toml:4` and the keys of `server`; `at …:1`; `?` in its place | CFG-1.10 |

## To verify

- Whether every value marked [Default] in the other chapters has its row here is checked by
  `spec-structure` (CIN-1.5) once the index script reads this chapter.
