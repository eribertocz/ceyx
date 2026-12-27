# 28. Delivery

How Ceyx is delivered so that `ornis` installs, configures, starts, checks, backs up and upgrades
it, under the delivery contract C6 1.1 of `ornis` (its rules are named `DLV-…` there). Every rule
here enters with 0.4.0. Where one of them changes a key, a line or a file of an earlier chapter,
it says so, and wins from 0.4.0 on. The sign-in with several issuers is REL-5; the format of the
sheet itself belongs to C6 and is not repeated.

## REL-1 The files of a release

- **REL-1.1.** From 0.4.0 a release attaches exactly the files below, in place of the table of
  CIN-4.5; `<platform>` is `linux-x86-64`, `macos-x86-64`, `macos-arm64` or `windows-x86-64`,
  built for the targets of CIN-4.5:

| File | What it is |
|---|---|
| `ceyx-<version>-<platform>.tar.gz`, `.zip` on Windows | The archive (REL-1.2) |
| `ceyx-<version>-<platform>.cdx.json` | The bill of materials of the archive (REL-1.4) |
| `ceyx-<version>-linux-x86-64.oci.tar` | The container image (REL-1.6) |
| `ceyx-<version>-release.json` | The release sheet (REL-2) |
| `ceyx-<version>-sha256sums.txt` | The checksums (DLV-4.1): every other file of this table but the bundles |
| `<file>.sigstore.json` | One for each file above: its signature and provenance (REL-1.5) |
| `ceyx-<version>-contracts.tgz`, `ceyx-<version>-conformance.tgz` | `contracts/` and `conformance/` |
| `ceyx-<version>-image-components.json` | The bill of materials of the image, the base image included (CIN-4.6) |
| `ceyx-<version>-traceability.md` | The table of TST-1.4 |
| `ceyx.design_tokens.json` | The design tokens |

  The last four rows are not files of C6: their names never have an ending DLV-3.4 reserves, and
  the checksums list them.
- **REL-1.2.** **The archive** holds, at its root and nothing else, in this order: `LICENSE` (the
  file of the repository), `NOTICES` (REL-1.3), `ceyx` (`ceyx.exe` on Windows) and
  `ceyx.config.schema.json` (what `ceyx schema` prints under that name, CFG-1.1). Owner and group
  0, the time of every entry that of the commit of the tag, mode 0755 for the program and 0644 for
  the rest: two builds of one commit give the same bytes on Linux (CIN-4.5).
- **REL-1.3.** **`NOTICES`** is UTF-8 text written by the release workflow from what the program
  of that platform holds: every crate it links and every package of npm inside the browser
  application. For each, ordered by name and then by version, compared byte by byte: the name, the
  version, the SPDX expression and the text of each license or notice file its package carries; a
  package that carries none gets the standard text of its license, kept in
  `scripts/release/licenses/`. The standard library of Rust is a component too: `std`, the version
  of the toolchain, `MIT OR Apache-2.0` and the notices of the toolchain. In the license of a crate
  the old separator `/` is written ` OR `, as Cargo defines it. A component whose license is not an SPDX expression, or has no
  text, stops the release.
- **REL-1.4.** **The bill of materials** is CycloneDX 1.5 JSON. `components` holds the program
  `ceyx` with its version and its license, and each component of REL-1.3 with its name, version,
  package URL and one license written as `expression`, never as `license.name` (DLV-4.5).
- **REL-1.5.** **Signature.** Each file has its own Sigstore bundle, whose only subject is that
  file by name and SHA-256, with SLSA Provenance 1 as predicate, made without a key by the
  identity of `.github/workflows/release.yml` for the tag, and recorded in the public transparency
  log (DLV-4.2). It replaces the attestation of CIN-4.5. The path of that workflow never changes
  without `ornis` having recorded the new one first (DLV-4.3).
- **REL-1.6.** **The image** holds at `/ceyx` the same program, byte for byte, as the archive of
  `linux-x86-64`. The rules of CIN-4.6 stay, with this difference: it is also pushed to
  `ghcr.io/eribertocz/ceyx` under the tag `<version>`, and no other tag; the digest of the
  manifest in the registry equals `image_digest` of the sheet. A tag is never pushed twice.
- **REL-1.7.** **Old systems.** The Linux program needs no symbol of the GNU C library
  later than 2.34 (DLV-2.3) and no library that a minimal Ubuntu 22.04, Debian 12 and Red Hat
  Enterprise Linux 9 lacks. The workflow reads the symbols and runs `ceyx version` and
  `ceyx schema` in a minimal image of each of the three. The macOS programs are
  built for macOS 14 and the Windows one for Windows 11 and Windows Server 2022: the workflow reads
  from each file the oldest system it accepts, and stops when it is later.
- **REL-1.8.** **The order of the release.** Build; archives, image and bills of materials; the
  sheet; the checksums; the bundles; `ornis-delivery check` over the folder (DLV-14.2), whose exit
  code must be 0; the restore of CIN-4.7; the push of the image; and last the attachment of every
  file at once (CIN-4.4). `ornis-delivery` comes from a release of `ornis` whose version and
  SHA-256 the repository pins, and its bundle is verified before it runs. On a pull request
  nothing is signed, pushed or attached: the check runs too, and passes only when its findings are
  all `ORN_DLV_SIGNATURE_MISSING`.
- **REL-1.9.** **The previous release.** The restore of CIN-4.7 takes the program of the previous
  release from its files: for 0.3.0 the executable and `SHA256SUMS` of CIN-4.5; from 0.4.0, the
  archive of `linux-x86-64` and its checksums, whose signature is verified first, for the tag of
  that version (ENG-7.5).

## REL-2 The release sheet

- **REL-2.1.** The sheet is written by `scripts/release/release_sheet.py` from the files of the
  release and from the constants below, and is valid against the schema `release-sheet-1` of
  `ornis`, of which the repository keeps the copy of the pinned version. The same files give the
  same bytes.
- **REL-2.2.** Its constants:

| Field | Value |
|---|---|
| `delivery_contract`, `module`, `kind` | `1.1`, `ceyx`, `service` |
| `programs` | `ceyx`, role `main` |
| `commands.start` | `serve --config {configuration}` |
| `commands.check_configuration` | `check --config {configuration}` |
| `commands.version` | `version` |
| `commands.probe` | `probe --config {configuration}` |
| `commands.backup` | `backup --config {configuration} --to {destination}` |
| `commands.restore` | `restore --config {configuration} --from {source} --confirm` |
| `commands.verify_backup` | `backup verify --from {source}` |
| `configuration.reference` | `https://github.com/eribertocz/ceyx/blob/v<version>/spec/behavior/configuration.md` |
| `configuration.schema` | `ceyx.config.schema.json` |
| `configuration.bindings` | REL-2.3 |
| `stop_seconds` | 60 (REL-4.5) |
| `exit_codes` | 0 `Every step passed`, 1 `A check or a step failed`, 2 `The command could not run` (ADM-7.2) |
| `state` | One place: `name` `store`, `role` `durable`, `configuration_key` `storage.folder`, `places` `directory` |
| `backup.method`, `backup.while` | `commands`, `both`: a backup is a consistent cut while people work (STO-11.4), so `ornis` never stops Ceyx to make one (DLV-10.8) |
| `upgrade.reads_state_from` | `>=0.1.0, <=<version>` |
| `upgrade.migration`, `upgrade.downgrade` | `automatic`, `restore_only` |
| `upgrade.configuration_changes` | The rows of REL-3.9 for 0.4.0: `server.listen` as two rows `removed`, one for each key that replaces it; the keys of `identity` as `renamed` to `identity.issuers.<name>`. Empty afterwards unless a version adds one |
| `accepts` | `accipiter`, versions `>=0.2.0, <1.0.0`, no contract; from 0.5.0, the range of the matrix (CIN-5.1) |
| `provides` | Every schema of `contracts/schemas/` with its `contract_version`, by name |
| `resources` | `memory_mib` 256, `disk_mib` 512 |
| `identity.several_issuers` | `true` |
| `advisories` | `https://github.com/eribertocz/ceyx/security/advisories` |

  The image has `program_path` `/ceyx` and `user` `65532:65532`.
- **REL-2.3.** The bindings:

| Binding | Key |
|---|---|
| `listen_address`, `listen_port` | `server.listen_address`, `server.listen_port` |
| `public_url` | `server.address` |
| `tls_certificate`, `tls_key`, `tls_reload` | `server.tls_certificate`, `server.tls_key`, `restart` |
| `tls_trust_bundle` | `server.trusted_authorities` |
| `issuers` | `identity.issuers` |
| `issuer_keys` | `client_id`, `client_secret`, `groups_claim`; `scope_ceiling` `null` |
| `role_mapping` | `roles.mapping`, with `administrator`, `author` and `reader` |
| `generated_secrets` | `keys.sessions` and `keys.signing`, 32 bytes each |
| `peers` | `accipiter`: `accipiter.address` |
| `language` | `language.default` |
| `secret_reference` | `file_table` |

- **REL-2.4.** A file that holds only the keys of REL-2.3 and `storage.folder` passes
  `ceyx check` and starts (DLV-6.6). A test builds that file from the sheet itself, not from a
  copy of the keys.
- **REL-2.5.** **Advisories.** Every security fault is published as an advisory of the repository
  no later than the release that fixes it (DLV-13), and `ornis` is told first on #614. The release
  notes name each one it fixes under "Security", and `fixes_advisories` is read from there; an
  identifier written there that has no advisory stops the release.

## REL-3 The configuration of 0.4.0

- **REL-3.1.** **New and changed keys**, added to the tables of CFG-2 to CFG-5; every other key
  stays as it is:

| Key | Type | Default | Bounds |
|---|---|---|---|
| `server.listen_address` | IP address, never a name | `127.0.0.1` | — |
| `server.listen_port` | integer | 8443 | 1–65 535 |
| `server.tls_certificate`, `server.tls_key` | path, or secret | Required | As CFG-2.14 |
| `server.trusted_authorities` | path | None | REL-3.3 |
| `identity.issuers` | list of issuer entries (REL-3.4) | Required | 1–8 entries |
| `roles.mapping` | table of role names by group | Empty | REL-3.5 |
| `keys.sessions`, `keys.signing` | secret, or list of secrets | Required | REL-3.6 |
| `accipiter.resource` | text | The value of `accipiter.address` | — |
| `accipiter.version` | version | None | REL-3.7 |

- **REL-3.2.** **A path in place of a secret.** `server.tls_certificate = "/etc/ceyx/tls.pem"` is
  the same as `{ file = "/etc/ceyx/tls.pem" }`, and `ceyx check --print` shows it as `file`. A
  string that is not an absolute path is refused at its key, and never written in the finding.
- **REL-3.3.** **`server.trusted_authorities`** names a PEM file of 1 to 200 `CERTIFICATE` blocks,
  at most 1 MiB. Ceyx trusts them besides the authorities of the platform in every call it makes:
  the issuers, Accipiter, the store, the destinations of OTLP and, from 0.17.0, the backends of
  hosted modules (CON-22.8). It is read in the step `secrets`
  with the codes of CFG-2.14; a block that is not a certificate stops the start there with
  `CYX_ADM_CONFIG_INVALID` at `/server/trusted_authorities`.
- **REL-3.4.** **An issuer entry** is a table with these keys: `id` (the form of an `id` of
  the contracts, `[a-z][a-z0-9_]{1,63}`; required), `name` (text; without it, the host of `issuer`),
  `issuer`, `client_id`, `client_secret`, `client_key`, `algorithms`, `logout_hint`,
  `groups_claim`, `groups_from`, each of these eight as CFG-3.1 to CFG-3.6 and CFG-3.25 say of the
  key of that name under `identity`, and `group_prefix` (0 to 64 characters, empty by default,
  REL-5.3). Two entries with the same `id`, or with the same `issuer`, are a finding at that key of
  the later entry. The rule 2 of CFG-1.9 holds for each entry, its finding at the entry
  (`/identity/issuers/0`). An entry that is not a table is a finding at the entry, accepting
  `client_id`, `id` and `issuer`; a required key left out and an unknown key are each a finding at
  that key, with `accepted` empty; an `id` out of its form accepts `2` and `64`.
- **REL-3.5.** **`roles.mapping`** gives a role to a group: `"bi-admins" = "administrator"`, the
  role one of `administrator`, `author` and `reader`; at most 1 000 groups. It adds to the lists of
  CFG-3.7: a group written in both has every role either gives it. SGN-2.1 reads both: an
  installation where no group gives `administrator` starts, and `ceyx check` passes. In "Groups
  used" (CON-67.3) its groups come after those of the three lists and before the shareable groups,
  in byte order.
- **REL-3.6.** **Keys made by the installer.** One secret alone is a list of one. A key of
  `keys.signing` is a block of CFG-3.23 or 64 lowercase hexadecimal digits, which are the 32 bytes
  of an Ed25519 private key (RFC 8032, 5.1.5); its `kid` is made as that of any other.
- **REL-3.7.** **`accipiter.version`** may be left out: Ceyx then takes the version Accipiter
  itself states, from the version of Ceyx that reads it (ADM-4.1).
- **REL-3.8.** **Rules over several keys of 0.4.0**, checked after those of CFG-1.9: with
  `server.development`, `server.listen_address` is an address of `127.0.0.0/8` or `::1`, the
  finding at that key as CFG-1.9, rule 4, says.
- **REL-3.9.** **Keys that leave.** Each of these is refused as an unknown key (CFG-1.2), with the
  JSON Pointer of the key that replaces it in `accepted` (`/server/listen_address` and
  `/server/listen_port`; `/identity/issuers/0/client_id`). While the file writes one of the keys of
  `identity`, a missing `identity.issuers` is not one more finding. The keys of `accipiter` are
  required only when its table is written (CFG-1.3), and `accipiter.address` not even then while
  the file writes `accipiter.resource`, so a file of 0.3.0 needs nothing more:

| Key of 0.3.0 | Replaced by |
|---|---|
| `server.listen` | `server.listen_address` and `server.listen_port` |
| `identity.issuer`, `identity.client_id`, `identity.client_secret`, `identity.client_key`, `identity.algorithms`, `identity.logout_hint`, `identity.groups_claim`, `identity.groups_from` | The same name in the first entry of `identity.issuers` |

  The installation guide shows one file of 0.3.0 and the same installation in 0.4.0.

## REL-4 Running

- **REL-4.1.** **`ceyx version`** prints one line, `ceyx <version>`, and ends with exit code 0. It
  takes no option and reads nothing.
- **REL-4.2.** **`ceyx probe`** asks `/readyz` of the server that runs with the same
  configuration: at `server.listen_address`, or at the loopback address of its family when it is
  `0.0.0.0` or `::`, and at `server.listen_port`. It reads only those two keys, no secret; it
  accepts any certificate, since it sends nothing, reads only a status and calls the machine it
  runs on. It prints `passed` and ends with 0 when the answer is 200; otherwise, within 5 seconds
  and whatever the reason, an unreadable configuration or none named included, it prints `failed` and ends with
  1. A wrong value in any other key changes nothing. An option it does not have is ADM-7.5.
- **REL-4.3.** **Backup to a folder.** `ceyx backup --to <folder>` writes the archive of
  STO-11.17 as `ceyx-backup.zip` inside an existing folder; `ceyx restore --from <folder>` reads
  that file. Each of the two commands takes exactly one of its folder option and `--archive`;
  otherwise the arguments are refused (ADM-7.5). The value of these options is a path; `--from`
  and `--to` of `activity verify` stay days.
- **REL-4.4.** **`ceyx backup verify`** checks a backup without a configuration, a store or the
  network: it takes `--from <folder>` or `--archive <file>`, and its one step is `archive.read`
  (ADM-7.12), which verifies all that STO-11.10 names, and that no byte of the file changed: its
  objects give the same bytes again (STO-11.16), compared piece by piece, never the whole archive
  in memory. It writes nothing. An archive that is not
  there is `FAIL archive.read CYX_STO_ARCHIVE_INVALID`.
- **REL-4.5.** **Stopping in time.** With `server.drain` at its default, a server told to stop
  ends within 60 seconds with exit code 0, with streams open, requests in course and a store that
  no longer answers. An installation that raises `server.drain` raises the wait of its service
  manager by as much; the installation guide says it.
- **REL-4.6.** **The log line.** It replaces the first members of ADM-6.9: `timestamp` (the `time`
  of ADM-6.9, always present; a clock outside 1970 to 9999 is written as the nearest end of that
  range), `level` (`error`, `warn` or `info`) and `message` (the fixed name that was `event`).
  Then the others, unchanged. OTLP records follow: the attribute `event` is now `message`, and
  their severity does not change.
- **REL-4.7.** **`ceyx serve` writes only log lines.** Each line of ADM-7.6 that `serve` prints,
  the arguments refused included, is one record of REL-4.6 with `message` the text of that line
  (`ok storage.proof`), `level` `error` for `FAIL`, `failed` and `not run` and `info` for the rest,
  and no other member. It goes to standard output whatever `observability.logs` says. The other
  commands print as before. Nothing else ever reaches standard output or standard error: a fault of
  the program is one record too, `error`, `message` `panicked`, `code` `CYX_INTERNAL` and `place`
  its line in the source.
- **REL-4.8.** **Where it writes.** With the folder of its program and every other folder read
  only, Ceyx runs whole: it writes in `storage.folder` and in no other place, a temporary folder
  included, except the archive of `ceyx backup`.
- **REL-4.9.** **What each metric counts** (ADM-6.11). A storage request is one call as it leaves:
  each page of a list, each retry and each call of a proof; on a folder, one operation. The answers
  404 and 412 are `ok`; a call that ends without a clear answer is `unavailable`, and one this
  server leaves before its answer is `cancelled`. A conflict is a step this server wanted to write
  and another writer had created. A sign-in is each return, and each start that fails. A
  maintenance turn is one this server took, or one that failed. An import is each request with
  valid parameters. The records of the activity log are those of acts and refusals, not the marks
  the log writes of itself. A counter without labels is sent from the start, as 0; one with labels,
  from its first event, except `ceyx_telemetry_dropped_total`: 0 from the start for each signal
  with a destination, so that an alert on it has a value before anything is lost.

## REL-5 Several issuers

- **REL-5.1.** Every entry of `identity.issuers` signs people in at the same time. The rules of
  SGN that speak of the configured issuer mean the entry of the attempt, of the session or of the
  token at hand. Each entry has its own discovery document, keys and refresh, and the failure of
  one changes nothing for the others.
- **REL-5.2.** **People never mix.** The person is the pair (issuer, `sub`) (SGN-3.7): the same
  `sub`, name or e-mail at two issuers are two people, with their own roles, preferences and
  personal folder.
- **REL-5.3.** **Groups of an issuer.** The groups a person brings are read with the
  `group_prefix` of the entry written before each: an issuer whose administrators must not give
  roles by choosing the name of a group gets a prefix. The installation guide says it where it
  explains a second issuer.
- **REL-5.4.** **The start.** `GET /signin` takes the parameter `issuer`, the `id` of an entry.
  With one entry it is not needed and never read. With several, a request where it is absent,
  repeated or unknown starts nothing: it answers the page of CON-45.3 to `/#signin`, with no code.
  The attempt keeps the `id` of its entry.
- **REL-5.5.** **The return.** The return address of the first entry is `/signin/return`; that of
  every other, `/signin/return/<id>`. An answer that arrives at the return address of an entry that
  is not the one of its attempt is refused (`CYX_SIGN_FAILED`), as is any failure of SGN-3.4: so an
  issuer can never have Ceyx send it the code of another (RFC 9700, 4.4). Adding an entry after
  the first changes no address already registered. An `<id>` of no entry, or of the first, is an
  unknown path. An attempt that a server of 0.3.0 began has no `id`: with one entry it is of that
  entry, with several it is refused.
- **REL-5.6.** **Later.** A renewal, a sign-out and its `client_id` go to the entry of the
  session. `POST /backchannel-logout` picks the entry whose `issuer` is the `iss` of the token
  before any other check, and refuses a token of none. A session whose issuer is no longer
  configured ends at its next use (`CYX_SIGN_SESSION_ENDED`). A sign-out without a valid session
  has no `address` when there are several entries, since none is known to be that person's.
- **REL-5.7.** **Starting with one down.** The step `identity.discovery` has one problem for each
  entry that fails, at `/identity/issuers/<index>/issuer` or `/client_key`. `ceyx check` fails with
  any. `ceyx serve` goes on when at least one entry passed and every failure is
  `CYX_SIGN_PROVIDER_UNAVAILABLE`: it writes those lines and starts. "Ready" needs the keys of at
  least one entry (ADM-6.1). An entry that failed is asked again at its next sign-in and by the
  refresh of SGN-2.2.
- **REL-5.8.** **What the browser receives.** `ceyx.installation` has `issuers` only when there
  are several: a list, in the order of the configuration, of `id` and `name`, never an address.
  `ceyx.health` has `identity_providers`, one item per entry in the same order: `id`, `name`,
  `state` and `checked_at` as `identity_provider`, which stays and describes the first.

## REL-6 The screens

- **REL-6.1.** **The Sign-in screen with several issuers.** The `h1` is `signin.choose` and, under it, in place
  of `signin.what` (NAV-21.14), the name of the installation. In place of the one button of NAV-13.2 there is
  one card (`surface`, `border`, `shadow.raised`, corners of 20 px: `radius.panel` and `space.8`) with a list: one row for each issuer, in the
  order received, all alike. The second sketch, which the maintainer approved on 2026-12-24, is
  the least it must be: the finish goes beyond it (DSG-12, UXQ-6). The maintainer approved the real
  screen on 2026-12-24 (FLU-6.7).
  1. **A row** is one button as wide as the card and at least 68 px high: a square of 48 px with round corners and the
     initials of the name (NAV-3.11) in `chip-filter`, for decoration; the name, whole, on as many lines as it needs;
     and `chevron-right`. A thin line in `border` parts it from the next, from where the names start. Its accessible name is
     `signin.with` ("Sign in with {name}").
  2. **Pointed at or focused,** a row takes the surface of `chip-filter`, its square the light of the hero (`hero-glow` to
     `hero-surface`), which grows to its size from 0.92, and its chevron moves 4 px to the end. That surface is one for the whole card: it slides from row to row (UXQ-5.1) and
     fades when the pointer leaves. With the keyboard the row has the focus ring too; Tab goes from row to row.
  3. **Pressed,** it goes to `GET /signin` with its `issuer`. Until the page leaves, it keeps that surface, its
     chevron turns into the mark of waiting with a fade, and the other rows are disabled and fade back. After "Could not sign in" the texts do not change; during "Too many attempts" every
     row is disabled until the count reaches 0.
  4. **At the start** the `h1`, the name of the installation and the rows come one after another (UXQ-5.1), and each
     row can be pressed from its first frame.
  5. **A light follows the choice.** While a row has the surface, a soft light in `hero-glow` stands behind the card at the
     height of that row, wider than the card and 224 px high, at 28 % in the light theme and 60 % in the dark one, and, where the hero is one half of the screen (NAV-21.14), another stands in
     it at the same height, and its drawing moves 6 px up and to the end. Both go with the surface from row to row and fade
     with it. They are decoration: hidden from assistive technology, never in the way of the pointer, never a reason to
     scroll, and every text over them keeps its contrast; the help line stands 32 px under the card. Under high contrast and forced colors there is none.
     Under reduced motion they fade in at their place and nothing else moves.

  With one issuer the screen is that of NAV-21.14.
- **REL-6.2.** **Whose person.** Where Administration lists or opens a person and there are
  several issuers, the host of the person's issuer is shown under their name in `text-muted`.
  Health then shows one row for each identity provider, with its `name`; with one issuer it stays
  as it is.
- **REL-6.3.** **Read-only on every screen** (ADM-6.6). While the server that answers is
  read-only, every screen inside the frame shows one line across the content, right under the top
  bar, where it stays in sight while the content moves: the icon `lock`, `frame.read_only`, in the
  look of a `warning`. It pushes the content down, which slides to its place (UXQ-5.1), never covers
  it at rest, cannot be closed, and is announced once by the polite live region. It goes away by itself when the mode ends. Nothing typed is lost meanwhile.
- **REL-6.4.** **How the browser knows.** The event `read_only_changed`, with the member
  `read_only`, is sent by a server on each stream it holds when its mode changes, and as the first
  event of every stream opened, in either mode, so that the browser never guesses; it is not
  replayed, and it never moves the cursor past an event not yet sent (CON-14.2). Until the first one
  arrives the line stays as it was; at the start there is none. An act refused with
  `CYX_STO_READ_ONLY` shows the line at once: another server may have refused it, so the line goes
  with the next `read_only_changed` that says `false` or the next act a server accepts.
- **REL-6.5.** **The texts:**

| Key | English | Spanish |
|---|---|---|
| `signin.choose` | Choose your company | Elija su empresa |
| `signin.with` | Sign in with {name} | Entrar con {name} |
| `frame.read_only` | Ceyx is read-only now: nothing can be saved | Ceyx está en modo de solo lectura: no se puede guardar nada |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The files of a release, made on a pull request | `ornis-delivery check` finds only `ORN_DLV_SIGNATURE_MISSING`, one for each file of C6 | REL-1.1, REL-1.8 |
| 2 | A file of the release changed by one byte after the checksums | The check fails; nothing is pushed or attached | REL-1.8 |
| 3 | The archive of one commit built twice on Linux | The same bytes | REL-1.2 |
| 4 | A crate without a license file; a package whose license is not an SPDX expression | The standard text in `NOTICES`; the release stops and names it | REL-1.3 |
| 5 | A program that needs `GLIBC_2.35` | The release stops and names the symbol | REL-1.7 |
| 5a | A macOS program built for a later system than macOS 14 | The release stops | REL-1.7 |
| 5b | Release notes that name an advisory that does not exist | The release stops | REL-2.5 |
| 6 | The file built from the bindings of the sheet and `storage.folder` | `ceyx check` passes; the server is ready | REL-2.4 |
| 7 | Every command of the sheet, run as the sheet writes it | Each does its work | REL-2.2 |
| 8 | `server.tls_key` holding the text of a key | Refused at `/server/tls_key`; the text is in no output | REL-3.2 |
| 9 | An issuer signed by an authority of `server.trusted_authorities` only; the same without the key | Sign-in works; `CYX_SIGN_PROVIDER_UNAVAILABLE` | REL-3.3 |
| 10 | Two entries with one `id`; with one `issuer`; nine entries; none | Refused at `/identity/issuers/1/id`; at `/identity/issuers/1/issuer`; at `/identity/issuers`, both | REL-3.4 |
| 11 | A group as `reader` in `roles.mapping` and in `roles.authors` | Author | REL-3.5 |
| 12 | `keys.signing` a file of 64 hexadecimal digits; of 63 | The test vector 1 of RFC 8032 gives its public key; refused at `/keys/signing/0` | REL-3.6 |
| 13 | A file of 0.3.0 | One finding for each key of REL-3.9, with the key that replaces it | REL-3.9 |
| 14 | `ceyx version` without a configuration | `ceyx 0.4.0`, exit code 0 | REL-4.1 |
| 15 | `ceyx probe` with the server ready; not ready; stopped; a server that never answers; no configuration | 0; 1; 1; 1 within 5 seconds; 1 | REL-4.2 |
| 16 | `ceyx backup --to` a folder, then `ceyx backup verify` and `ceyx restore --from` it | The same store; a second backup there is refused with `CYX_STO_ARCHIVE_EXISTS` | REL-4.3, REL-4.4 |
| 16a | A backup made on Windows, restored on Linux and on macOS; the same the other way | The same store, and each `ceyx storage check` passes | REL-4.3 |
| 16b | Every byte of a backup searched for each secret of the configuration | None found | REL-4.3 |
| 17 | `ceyx backup --to` with `--archive`; with neither | `CYX_ADM_ARGUMENTS_INVALID`, both | REL-4.3 |
| 18 | One byte of a backup changed | `ceyx backup verify` ends with 1 | REL-4.4 |
| 19 | The stop signal with 100 streams open and a store that no longer answers | Exit code 0 within 60 seconds | REL-4.5 |
| 20 | Every line `ceyx serve` writes in a start, a request and a stop, and in a start that fails | One JSON object with `timestamp`, `level` and `message` | REL-4.6, REL-4.7 |
| 21 | A whole run with only `storage.folder` writable | Everything works | REL-4.8 |
| 22 | The same `sub` signs in at two issuers | Two people, two personal folders | REL-5.2 |
| 23 | The group `admins` from the issuer with `group_prefix` `partner/` and `admins` an administrator | No role from it | REL-5.3 |
| 24 | `GET /signin` without `issuer` with two entries; with an unknown one | The Sign-in screen; nothing stored | REL-5.4 |
| 25 | An attempt at the second issuer whose answer arrives at `/signin/return` | `CYX_SIGN_FAILED` | REL-5.5 |
| 26 | A back-channel sign-out of the second issuer with a `sid` that a session of the first also has | Only the session of the second ends | REL-5.6 |
| 27 | An entry removed and the server restarted | Its sessions end at their next use; the others go on | REL-5.6 |
| 28 | A start with the second issuer down; with both down | It starts and signs in with the first, and with the second once it answers; it does not start | REL-5.7 |
| 29 | `GET /installation` with one issuer; with two | No `issuers`; the two in order, with no address | REL-5.8 |
| 30 | The Sign-in screen with 1, 2 and 8 issuers at 390 and 1 440 px | Equal to its images; the keyboard reaches each row in order | REL-6.1 |
| 30a | A row pressed; a row pressed while the rows still come; reduced motion | It waits and the others are disabled; it goes at once; every row is there from the first frame | REL-6.1, UXQ-5.1 |
| 30b | The light with the first and the last of 8 rows, at 390 and 1 440 px, in the four appearances and under reduced motion | At the height of its row and in its half; the page does not scroll more than without it; every text keeps its contrast; none under high contrast and forced colors | REL-6.1, UXQ-5.1 |
| 31 | The server goes read-only with a screen open, and comes back | The line within 5 seconds, announced once; it goes by itself | REL-6.3, REL-6.4 |
| 32 | A stream opened on a server that writes; on one that is read-only; one opened again with the cursor of 3 events ago | `read_only_changed` first, with `false`; with `true`; first, and then the 3 events | REL-6.4 |
| 33 | An act refused by a read-only server while the stream is held by one that writes; then an act accepted | The line at once; it goes | REL-6.4 |

## Open verification

- That the first push of a package leaves it private until the maintainer makes it public in its
  settings: to check with the maintainer before the tag of 0.4.0 (REL-1.6). [To verify]
