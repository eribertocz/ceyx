# 11.7 Host: pieces of other modules

Ceyx is the host of the platform (D-18): it owns the frame, sign-in, search, notifications and
theme; other modules keep their own screens and contribute them as pieces. These contracts are
what a module (Mergus first) and its own small host for standalone use must follow, so that
the same piece works in both. The server module "Host" and the browser module "Host frame"
are in 8.5 and 8.6.

## CON-20 Rules of hosting

- **CON-20.1.** The host is the only owner of the experience. A piece draws only inside the
  area the host gives it; the frame, the navigation, the palette, dialogs of confirmation and
  notices are drawn by the host.
- **CON-20.2.** Isolation that holds. Every piece runs in a frame sandboxed as CON-20.10 says,
  so its origin is opaque: it cannot read the host's page, cookies or storage, and the host's
  content security policy stays as strict as before (8.8). A custom element inside the host's
  page is not accepted for another module's piece: it would run with the person's session.
- **CON-20.3.** No token reaches a piece (8.2). A piece talks only to the host, by messages.
  When it needs its own module's data it asks the host, which sends the request from the Ceyx
  server to that module with the person's identity (CON-22.3, CON-22.8).
- **CON-20.4.** Only declared pieces. A module is mounted only when the administrator added
  its manifest to the Ceyx configuration, with the SHA-256 hash of each file; a file whose
  hash differs is not served (`CYX_HOST_FILE_HASH`) and its piece is shown as failed. Nothing
  is mounted because a page or a message asked for it.
- **CON-20.5.** What cannot be seen does not appear: a piece, its entry in the navigation,
  its commands and its search results exist for a person only when the person holds the
  permission the piece declares. No piece is mounted before sign-in or on a public link.
- **CON-20.6.** A piece that fails, is slow or misbehaves never harms the frame or another
  piece: the host shows the piece's error state, with retry, and keeps working. A piece is
  stopped (`CYX_HOST_PIECE_STOPPED`) when the host refuses 10 of its messages within 60
  seconds; its frame is removed and its open requests are cancelled.
- **CON-20.7.** Ceyx's own screens do not use these contracts; they are part of the
  application. A module never imports another module's code or reads its internal data.
- **CON-20.8.** The browser loads a piece from Ceyx and from nowhere else (8.8). The Ceyx
  server takes each file of a piece from the module's `backend`, checks it against the hash
  of the manifest and serves it itself, with the headers of CON-20.9. A piece has no network:
  everything it needs goes through `request` (CON-22.8).
- **CON-20.9.** Every answer that carries a file of a piece has exactly these headers, so
  that the file never runs in Ceyx's origin, even when opened outside the frame:

| Header | Value |
|---|---|
| `Content-Security-Policy` | `sandbox allow-scripts; default-src 'none'; script-src <mount>; style-src <mount>; img-src <mount>; font-src <mount>; connect-src 'none'; worker-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'self'`, where `<mount>` is the mount address of CON-20.11 |
| `Cross-Origin-Resource-Policy` | `same-origin` |
| `X-Content-Type-Options` | `nosniff` |
| `Content-Type` | The type the manifest declares for the file |
| `Access-Control-Allow-Origin` | `null`; `Access-Control-Allow-Credentials` is never sent |
| `Cache-Control` | `no-store` |
| `Referrer-Policy` | `no-referrer` |

- **CON-20.10.** The `sandbox` attribute of the frame is exactly `allow-scripts`. Never
  `allow-same-origin`, `allow-top-navigation`, `allow-top-navigation-by-user-activation`,
  `allow-popups`, `allow-forms`, `allow-modals` or `allow-downloads`. The frame has no `allow`
  permission (camera, microphone, location, clipboard, full screen: none).
- **CON-20.11.** Piece files are fetched under a mount address: a path of Ceyx (`/pieces/{mount}/`, CON-27.3) that
  holds 256 random bits from the randomness port. The host creates one at each mount, bound
  to the person's session and to the piece, valid for 60 seconds; the server keeps only its
  SHA-256. Under it are the piece's declared files and the host's files of CON-20.12, and
  nothing else. These routes take no cookie and are exempt from the header check, as the
  closed list of CON-29.2 says. An address that is unknown, expired, of an ended session or of a file the
  manifest does not declare answers `not_found` (`CYX_HOST_FILE_NOT_FOUND`), the same in
  every case (CON-13.4).
- **CON-20.12.** The piece's document is served only to a request whose `Sec-Fetch-Dest` is
  `iframe`; any other gets `CYX_HOST_FILE_NOT_FOUND`. A piece asks for all its other files
  with CORS (module scripts; `crossorigin` on style sheets, images and fonts) and within the
  60 seconds of CON-20.11; a request without CORS is blocked by the browser (CON-20.9).
- **CON-20.13.** Fonts. Under the mount address the host serves `_host/fonts.css` and the
  font files it names: the interface typeface, the content set and the company typeface in
  use (DSG-4.8). A piece links that style sheet and uses the families `start` names
  (`fonts`); it loads no other font.
- **CON-20.14.** Language. A piece is started in the person's interface language when its
  manifest lists it (`languages`); otherwise in the installation's default language, and
  when the manifest lacks that too, in the first language it lists. The frame element
  carries that language as `lang` (NAV-6.5) and a `title` in the interface language.
- **CON-20.15.** The schemas, examples and test kit of these contracts (CON-1.16) are
  published with every release, before Ceyx itself mounts pieces (RDM-2), so that a module
  can build its own small host.

## CON-21 `ceyx.ui_manifest`

- **CON-21.1.** A piece has exactly these fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | Text, an `id` (CON-1.6) of at most 32 characters | Yes | Unique in the manifest |
| `kind` | `section`, `side_panel`, `command` | Yes | `section`: a whole screen with its entry in the navigation; `side_panel`: a panel beside a screen; `command`: entries of the palette |
| `title` | List of 1 to 16 objects of `language` (CON-1.23) and `text` (1 to 80 characters) | Yes | Shown by the host as text |
| `icon` | Name of the host's icon set (DSG-8), 1 to 64 characters | For `section`, and only then | |
| `document` | Path of one of `files` | Yes | The document the frame loads |
| `files` | List of 1 to 64 objects of `path` (1 to 256 characters), `sha256` (64 lowercase hexadecimal digits) and `type` (media type, 1 to 255 characters) | Yes | Every file the piece may load |
| `permission` | Name of one of `permissions` | Yes | CON-20.5 |
| `routes` | List of at most 32 path templates, 1 to 256 characters each | For `section`, and only then | The routes the piece answers inside the frame's address |
| `budgets` | `bytes` (compressed size of `files`), `first_draw_ms`: integers, 1 or more | Yes | CON-21.2 |

- **CON-21.2.** The host refuses a manifest (`CYX_HOST_MANIFEST_REFUSED`, with the place as
  CON-1.19) that fails its schema or CON-21.5, that asks for a host version it does not have,
  that names a `document`, `permission` or reference piece it does not declare, or whose
  piece declares budgets over the host's [Default: 300 kB compressed; first draw in 1 000 ms
  on the reference machine of PRF-2]. `ceyx check` (ADM-2.3) fetches every file and refuses
  the manifest when a hash or the compressed size differs from what is declared.
- **CON-21.3.** Pieces are loaded only when opened.
- **CON-21.4.** The manifest has exactly these fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | Text | Yes | `ceyx.ui_manifest` (CON-1.1) |
| `module` | Text, an `id` (CON-1.6) of at most 32 characters | Yes | The module's name; `ceyx` is refused |
| `version` | Semantic version | Yes | The module's version |
| `host` | Integer, 1 to 999 | Yes | The major version of the host contracts it needs |
| `backend.base` | `https` address without query or fragment, 9 to 2 000 characters | Yes | The base address of the module's API as the Ceyx server reaches it. Fixed by the configuration; no message changes it |
| `backend.paths` | List of 1 to 128 objects of `template` (1 to 256 characters), `methods` (1 to 5), `query` (at most 16 names of 1 to 64 characters) and `stream` (boolean, default `false`) | Yes | What a piece may ask for (CON-22.8): a path template with `{name}` segments, the methods among `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, the names of the query parameters allowed, and whether the answer is a stream |
| `permissions` | List of 1 to 64 objects of `name` (an `id`), `title` and `description` (each a list as the `title` of a piece; a description 1 to 400 characters) | Yes | The permissions the module defines. The administrator gives each to groups in Ceyx (ROL-2.4); the module keeps no accounts and no roles |
| `pieces` | List of pieces | Yes | CON-21.1 |
| `references` | List of at most 32 objects of `kind` and `piece` (each an `id` of at most 32 characters) and `route` (1 to 256 characters) | No | For each kind of object of the module, the piece and the route template (with `{id}` and `{version}`) that open a `ceyx.reference` to it |
| `search` | `path` (1 to 256 characters) and `kinds` (1 to 32, each an `id` of at most 32 characters) | No | Present when the module answers the common search (CON-24): one of `backend.paths` and the kinds it returns |
| `languages` | List of 1 to 16 BCP 47 tags, in the form `language` (CON-1.23) | Yes | The languages the pieces speak (CON-20.14) |

- **CON-21.5.** Limits of a manifest (constants): 256 KiB; depth 6; 32 pieces; 64 files and
  32 routes per piece; 128 `backend.paths`; 16 query names per path; 64 permissions; 32
  `references`; 16 `languages`; a path or template 256 characters; a description 400
  characters; one file 2 MiB. A manifest is read with the findings of CON-1.19 (`CYX_CON_*`, at their
  places); the host refuses it with `CYX_HOST_MANIFEST_REFUSED`, whose `findings` are those
  findings (CON-21.2). The schema checks the forms and the counts; the host checks the rest of
  CON-21.2 (`ceyx`, an `https` base, the references between fields, the budgets).

## CON-22 `ceyx.ui_message`

- **CON-22.1.** One private channel per piece, opened by the host when it mounts the piece
  (CON-22.6). Every message has `id`, `kind`, `body` and, for an answer, `reply_to`
  (CON-22.7); each kind has a schema, and both sides refuse a message that does not match or
  that the list does not name. The host answers a refused message with `failed` and
  `CYX_HOST_MESSAGE_REFUSED`. A message also carries `contract` and `contract_version` (`ceyx.ui_message`,
  CON-1.1); `id` and `reply_to` are 1 to 64 characters. `reply_to` is required in `answer`,
  `part`, `end`, `failed` and `cancel`, optional in `leaving` (present in the piece's answer),
  and absent in every other kind. A message is read with the findings of CON-1.19; a refused
  one gets `CYX_HOST_MESSAGE_REFUSED` with those findings. The forms of the bodies follow
  the table of CON-22.7.
- **CON-22.2.** A piece receives about the person only what `start` carries: language,
  formats and permissions. No name, e-mail, token, identifier or group.
- **CON-22.3.** A `request` is sent by the Ceyx server with a statement signed by Ceyx, one
  per request, in the header `Ceyx-Host-Statement`. The statement is a JWS in compact form
  with the header `typ: ceyx-host-statement+jwt`, the `kid` and the algorithm of SGN-11, and
  exactly these claims:

| Claim | Type | Detail |
|---|---|---|
| `iss` | Text | The public address of this Ceyx |
| `aud` | Text, exactly one | The `module` of the manifest |
| `sub` | Text | The person's stable identifier (CON-19) |
| `actor` | `person`, `program` | Who acts: the person, or a program for the person (SGN-8) |
| `permissions` | List of `<module>:<name>` | The permissions of that module the person holds |
| `iat`, `exp` | NumericDate | `exp` at most 60 seconds after `iat` [Default; at most 300] |
| `jti` | Text | 128 random bits, base64url |
| `req` | Text | SHA-256, in lowercase hex, of the method, a line feed, the path and query as sent, a line feed, and the lowercase hex SHA-256 of the body bytes (of no bytes when there is none) |

- **CON-22.4.** A piece that does not say `ready` within 5 seconds [Default] of the frame's
  `load` is shown as failed, with retry (`CYX_HOST_PIECE_NOT_READY`). Requests count in the
  person's limits of use (ADM-5). A stream is cancelled when the piece is hidden or closed.
- **CON-22.5.** Keyboard and screen reader. The frame of a piece has a title (CON-20.14);
  focus enters and leaves it in reading order; `key` lets the palette and the host's
  shortcuts work while focus is inside a piece, within CON-22.9.
- **CON-22.6.** The channel. After the frame's `load` event the host creates a
  `MessageChannel` and transfers one port to the frame in a single `postMessage` that holds
  nothing else (target origin `*`, the only one an opaque origin allows). The host accepts
  messages only on its own port, never on `window`, and sends `start` first. A second frame
  load closes the channel and the piece is mounted again.
- **CON-22.7.** The closed list of kinds and the body of each:

| From | Kind | Body |
|---|---|---|
| Host | `start` | `language`, `formats` (the locale of DSG-4.5), `theme`, `density`, `tokens` (CON-23.3), `fonts` (family names, CON-20.13), `route`, `permissions` (names the person holds for this module), `host` (version) |
| Host | `route` | `route` |
| Host | `theme` | `theme`, `density`, `tokens` |
| Host | `shown`, `hidden` | Empty: the visibility changed |
| Host | `leaving` | Empty; the piece answers `leaving` with `unsaved` (boolean) within 1 second, else the host takes it as `false` |
| Host | `answer` | `status`, `content_type`, `body`: the whole answer to a `request` |
| Host | `part`, `end` | `body`: one part of a streamed answer (at most 256 KiB); `end` closes it |
| Host | `failed` | `error` (a `ceyx.error`): the message named by `reply_to` was refused or could not be done |
| Piece | `ready` | Empty: it has drawn; the host removes the skeleton |
| Piece | `route`, `title` | `route`; `title` (text, at most 80 characters) for the frame |
| Piece | `request` | `method`, `path`, `query`, `content_type`, `body` (CON-22.8) |
| Piece | `cancel` | `reply_to` of the request it no longer waits for |
| Piece | `open` | `reference`: a `ceyx.reference` of any module |
| Piece | `notice` | `level` (`info`, `success`, `warning`, `error`), `text` |
| Piece | `confirm` | `text`, `confirm_label`, `destructive` (boolean); the host answers `answer` with `confirmed` (boolean) |
| Piece | `size` | `height` in CSS pixels, for a side panel |
| Piece | `key` | `key`, `ctrl`, `alt`, `shift`, `meta`: a key combination it did not use |

  The forms of the bodies. An empty body is `{}`, and any field in
  it is unknown. `language` and `formats` have the form `language` (CON-1.23); `theme` is one
  of the four themes of CON-23.1; `density` is `comfortable` or `compact`; `tokens` is an
  object of token name to value, not checked by the schema (CON-23.3); `fonts` at most 8
  family names of 1 to 200 characters; `route` at most 512 characters; `permissions` at most 64
  `id`; `host` an integer 1 to 999. In `answer`, `status` is an integer 100 to 599,
  `content_type` 1 to 255 characters, `body` the answer as text, at most 1 MiB, and
  `confirmed` the answer to a `confirm`; every field is optional, and the host sends either
  the first three or `confirmed`. `part` holds `body`, at most 256 KiB. `failed` holds `error`,
  a whole `ceyx.error`. In `request`, `method` is one of `GET`, `POST`, `PUT`, `PATCH`,
  `DELETE`; `path` 1 to 512 characters; `query` at most 16 objects of `name` (1 to 64
  characters) and `value` (at most 2 000), in the order sent; `content_type` and `body` as in
  `answer`. `open` holds `reference`, 1 to 320 characters, checked as CON-25.6. `notice`
  holds `level` and `text` (1 to 200); `confirm` holds `text` (1 to 200), `confirm_label`
  (1 to 80) and `destructive`; `size` holds `height`, an integer 0 to 100 000; `key` holds
  `key` (1 to 32 characters) and the four booleans, all required; `title` holds `title`
  (1 to 80).

- **CON-22.8.** The relay. The Ceyx server sends a `request` only when all of this holds;
  otherwise it sends nothing and answers `CYX_HOST_REQUEST_REFUSED`:
  - `path` starts with `/`, is no absolute address, and after one percent-decoding holds no
    `..` segment, no `\`, no encoded `/` and no control character;
  - the path matches one template of `backend.paths` segment by segment, and `method` is one
    that template declares;
  - every name of `query` is one the template declares.

  The address asked is `backend.base` plus the path, always `https`. The relay follows no
  redirect (a redirect answer is `CYX_HOST_MODULE_UNAVAILABLE`). It sends no cookie, no
  `Authorization` and no header of the piece except `Content-Type`; it adds only the
  statement of CON-22.3, `Accept-Language` and the request identifier (ERR-6.1). It returns
  to the piece only the status, `Content-Type` and the body. It checks the person's
  permission for the piece again at every request.
- **CON-22.9.** What a piece may cause in the host:
  - `key` triggers only commands that capabilities mark `navigation` (CON-12), never one that
    changes, confirms or sends something;
  - `notice` and `confirm` are drawn by the host, always under the module's name, with the
    piece's text shown as text (PRI-16), at most 200 characters; at most 6 notices per
    minute and one open confirmation per piece;
  - `title` changes only the title of the frame and of the piece's own entry;
  - `open` takes only a `ceyx.reference` (CON-25.6); an address of any scheme is refused.
- **CON-22.10.** Limits of the channel. Constants: a message 256 KiB, not counting the
  `body` of a `request` or of an `answer`; `id` 64 characters;
  depth 8; a route 512 characters; 8 requests open at once per piece. Configurable
  [Default]: the body of a `request` 1 MiB; 50 messages per second per piece. The times of
  the relay (connect, whole answer, silence and length of a stream) are those of PRF-4. An open
  stream counts among the 8 requests. Over a size
  limit the answer is `CYX_HOST_REQUEST_TOO_LARGE`; over a rate,
  `CYX_HOST_TOO_MANY_MESSAGES`; over a time, `CYX_HOST_MODULE_TIMEOUT`.
- **CON-22.11.** What a module does with a statement. It checks the signature against Ceyx's
  published keys (SGN-11.1) and refuses a statement with another `typ` or `iss`, an `aud`
  that is not its own name, an `exp` in the past, a `jti` it has already seen, or a `req`
  that does not match the request received. It checks the permission again at every action.
  A piece cannot name an actor. The contract test kit (CON-1.16) carries one case per
  refusal.

## CON-23 `ceyx.design_tokens`

- **CON-23.1.** The design system of 10.1 as tokens in the Design Tokens Format Module
  2025.10. The document holds every value the design system names and nothing else: the
  groups of CON-23.4, in one set per theme (`light`, `dark`, `high-contrast-light`,
  `high-contrast-dark`; DSG-1.6) and, for the tokens that depend on it, per density
  (`comfortable`, `compact`; DSG-5.4).
- **CON-23.2.** A piece uses only these tokens by their role names, never a fixed color,
  typeface, size, duration or breakpoint, so that it follows the theme, the density and the
  company's palette. Under forced colors (DSG-1.7) and reduced motion (DSG-7.3) a piece
  follows the same rules as the host.
- **CON-23.3.** Token names are a contract: removing or renaming one is a major change
  (CON-1.3). Each release publishes the file; `start` and `theme` deliver, as a flat object
  of name to value, the values in use for the person's theme, density and company brand
  (DSG-2.5).
- **CON-23.4.** The groups of tokens. The values are fixed by the rule in the last column;
  a test proves that every value those rules name is a token and every token is named there:

| Group | Tokens | Values in |
|---|---|---|
| `color` | The semantic roles; the declared pairs of text and surface | DSG-2.3, DSG-2.4, DSG-12.1 |
| `color.chart` | Categorical, sequential and diverging palettes; states; highlight and dimmed | DSG-3, DSG-6.2 |
| `pattern` | The patterns that tell series apart without color | VIS-14.7 |
| `font` | Families (interface, content set, fallback), the six sizes and that of a large KPI value (`display`), with their weight and line height | DSG-4.2, DSG-4.8, DSG-5.10 |
| `space` | The spacing scale, `space.2` included | DSG-5.1, DSG-5.10 |
| `radius` | Controls, panels, marks, full | DSG-5.2, DSG-5.10 |
| `stroke` | Stroke widths; the focus ring and its offset | DSG-5.5, DSG-5.10 |
| `layer` | The three layers | DSG-5.3 |
| `shadow` | The three shadows, per theme, from 0.4.0 | DSG-12.2 |
| `mark` | Smallest and largest bar thickness | DSG-5.10 |
| `map` | The colors of the base map | DSG-5.10, MAP-3.1 |
| `grid` | The row height and gap of the dashboard grid | DSG-5.10, LAY-1.1 |
| `duration`, `easing`, `delay` | The three durations; `enter`, `exit`, `move`; `feedback`, `rest`, `long-wait`, `notice` | DSG-7.1, DSG-5.10 |
| `row`, `panel-header` | Heights per density | DSG-5.4, DSG-5.10 |
| `breakpoint` | The screen widths | DSG-5.6, DSG-5.10 |
| `icon` | The three icon sizes | DSG-8.1, DSG-5.10 |
| `dialog` | The widest a dialog is | DSG-10.4, DSG-5.10 |
- **CON-23.5.** **The file.** The tokens document is
  `contracts/design-tokens/ceyx.design_tokens.json`. It has one group per theme (`light`, `dark`, `high-contrast-light`, `high-contrast-dark`)
  holding what changes with the theme: `color`, with the roles of DSG-2.3 (a pair "a / b" as two
  tokens, `<role>-surface` and `<role>-text`), `color.chart.<palette>.<slot>` (DSG-3.1), `color.chart.<palette>.outline.<slot>` for the
  slots that have an outline step (DSG-3.6), `shadow` (DSG-12.2), and
  `map` (DSG-5.10), whose tokens are aliases of that theme's roles where DSG-5.10 says so. Each
  theme group declares in `$extensions.ceyx.pairs` the pairs of DSG-2.4, each with
  `foreground`, `background` and `kind` (`text`, `large_text` or `mark`). Every other group is at
  the top level, the same in every theme; `row` and `panel-header` have one token per density
  (`comfortable`, `compact`). Colors are written as the format writes them, in `srgb` with
  their `hex`; sizes in `px`, or in `rem` where DSG-4.7 asks for it (type, rows, headers);
  durations in `ms`. A group of CON-23.4 whose rules enter in a later version enters the file
  with that version.

## CON-24 `ceyx.search_entry`

- **CON-24.1.** The common search asks each module that declares it (`search`, CON-21.4),
  through the relay of CON-22.8 with the person's statement, and joins the answers. The host
  keeps no copy of a module's content, so a result can never show what the person may not
  see or what no longer exists.
- **CON-24.2.** An entry has exactly these fields and no data value:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | Text | Yes | `ceyx.search_entry` (CON-1.1) |
| `reference` | `ceyx.reference`, 1 to 320 characters, checked as CON-25.6 | Yes | What the entry opens; its module is the answering module |
| `title` | Text, 1 to 200 characters | Yes | Shown as text |
| `kind` | One of the `search.kinds` of the manifest: an `id` of at most 32 characters | Yes | |
| `summary` | Text, one line, 1 to 200 characters | No | |
| `module` | Text, an `id` of at most 32 characters | Yes | Set by the host, never by the module |

- **CON-24.3.** Order is fixed: exact name, then start of name, then the rest, matched as
  CNV-4 says; ties by the order of the modules in the configuration, then by title. A module
  that has not answered in 800 ms [Default] is added when it does. One that fails or passes
  the time of PRF-4 is named in one line under the results ("<module> did not answer"); the
  others still show.
- **CON-24.4.** Limits (constants): the search text 200 characters; at most 20 entries per
  module and answer, the rest dropped by the module; an answer 256 KiB. An entry that fails
  its schema is dropped and counted in a metric; the others show.

## CON-25 `ceyx.reference`

- **CON-25.1.** A stable name for an object of any module: module, kind and identifier, and
  optionally a version. Written as text `ornis:<module>/<kind>/<id>`, with `@<version>` at
  the end when a version is named.
- **CON-25.2.** It uses the object's stable identifier, never its name or place, so links
  between modules survive renames and moves.
- **CON-25.3.** Opening one goes to the piece and route the owner's manifest declares
  (`references`, CON-21.4); for the module `ceyx`, CON-25.5 applies. A reference to
  something that does not exist, or that the person may not see, or whose module is not
  mounted for the person, gives the same `not_found` answer (CON-13.4).
- **CON-25.4.** The kinds of Ceyx are this closed list: the kinds of an entry (`dashboard`,
  `pattern`, `library_panel`, `view`; CON-16), the parts of a dashboard (`tab`, `panel`) and
  the items of the catalog (`metric`, `field`, `dataset`; MDL-1.9). With them a module can link to a
  dashboard, and Ceyx can link a panel's "data as of" to the run of another module that
  published the data, when that module is mounted and the person may see it.
- **CON-25.5.** Ceyx's own kinds need no manifest. A reference whose module is `ceyx` is
  opened by Ceyx's own navigation: a dashboard, a tab, a panel (the dashboard at its tab,
  with the panel focused) or a view at the address NAV-5 gives it; a library panel at its
  entry; a metric, a field or a dataset in the model explorer (MDL-1.9). With a version it
  opens that version, when the person may see it.
- **CON-25.6.** Form and limits (constants). `<module>` and `<kind>`: `[a-z][a-z0-9_]*`, at
  most 32 characters; `<id>` and `<version>`: `[A-Za-z0-9._~-]`, at most 128 characters; the
  whole text at most 320. Any other text is refused with `CYX_HOST_REFERENCE_INVALID`. A
  reference is never an address and is never fetched.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_HOST_MANIFEST_REFUSED` | A manifest fails its schema, its limits, the host version or the budgets | `invalid_document` | The manifest of a module is not valid. | CON-21.2 |
| `CYX_HOST_FILE_HASH` | A file of a piece differs from the hash of its manifest | `unavailable` | This part of the application could not be loaded. | CON-20.4 |
| `CYX_HOST_FILE_NOT_FOUND` | A piece address is unknown, expired, of another or an ended session, undeclared, or the document was not asked by a frame | `not_found` | Not found. | CON-20.11 |
| `CYX_HOST_PIECE_NOT_READY` | A piece did not say `ready` in time | `timeout` | This part of the application did not start in time. | CON-22.4 |
| `CYX_HOST_PIECE_STOPPED` | A piece was stopped after 10 refused messages in 60 seconds | `limit` | This part of the application was stopped. | CON-20.6 |
| `CYX_HOST_MESSAGE_REFUSED` | A message has an unknown kind, fails its schema or breaks CON-22.9 | `invalid_document` | The message is not valid. | CON-22.1 |
| `CYX_HOST_REQUEST_REFUSED` | A `request` names a path, method or query the manifest does not declare | `not_allowed` | This request is not allowed. | CON-22.8 |
| `CYX_HOST_REQUEST_TOO_LARGE` | A message or the body of a `request` is over its limit | `limit` | The request is larger than the limit. | CON-22.10 |
| `CYX_HOST_TOO_MANY_MESSAGES` | A piece is over a rate of CON-22.9 or CON-22.10 | `too_many_requests` | Too many requests. Try again in a moment. | CON-22.10 |
| `CYX_HOST_MODULE_UNAVAILABLE` | The module's backend cannot be reached, answers a redirect or breaks the connection | `unavailable` | This part of the application is not available now. | CON-22.8 |
| `CYX_HOST_MODULE_TIMEOUT` | The module's backend passed a time of PRF-4 | `timeout` | This part of the application took too long to answer. | CON-22.10 |
| `CYX_HOST_REFERENCE_INVALID` | A text is not a `ceyx.reference` | `invalid_document` | The reference is not valid. | CON-25.6 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Each piece document opened as a top-level address, in a new tab and in a frame of another page | `CYX_HOST_FILE_NOT_FOUND`; when forced, an opaque origin and no cookie | CON-20.9, CON-20.12 |
| 2 | The headers of every piece file | Byte for byte those of CON-20.9 | CON-20.9 |
| 3 | The frame element of every mounted piece | `sandbox="allow-scripts"`, no `allow`, a `title` and a `lang` | CON-20.10, CON-20.14 |
| 4 | A mount address after 60 seconds, from another session, after sign-out, or with one bit changed | `CYX_HOST_FILE_NOT_FOUND`, same body in each | CON-20.11 |
| 5 | A file under the mount address that the manifest does not declare | `CYX_HOST_FILE_NOT_FOUND` | CON-20.11 |
| 6 | A file changed at the backend after the manifest was added | `CYX_HOST_FILE_HASH`; the piece shows its error state; the frame works | CON-20.4, CON-20.6 |
| 7 | A person without the piece's permission | No entry, command or search result; its addresses answer `not_found` | CON-20.5 |
| 8 | A piece tries `fetch`, a WebSocket, a form post, a popup, top navigation and reading `document.cookie` | Each blocked by the browser; the frame is unharmed | CON-20.2, CON-20.9, CON-20.10 |
| 9 | A piece links `_host/fonts.css` | Text is drawn in the host's typefaces; no other font request leaves | CON-20.13 |
| 10 | A piece without the person's language | Started in the default language; the frame carries that `lang` | CON-20.14 |
| 11 | A manifest with host version 99, with a budget of 400 kB, with an undeclared `document`, with 33 pieces | `CYX_HOST_MANIFEST_REFUSED` with the place, for each | CON-21.2, CON-21.5 |
| 12 | A message posted to the host's `window`, and one of an unknown kind on the port | The first ignored; the second `CYX_HOST_MESSAGE_REFUSED` | CON-22.6, CON-22.1 |
| 13 | `request` with `..`, `%2F`, an absolute address, an undeclared method, an undeclared query name | `CYX_HOST_REQUEST_REFUSED`; nothing reaches the backend | CON-22.8 |
| 14 | The backend answers 302 to another server | `CYX_HOST_MODULE_UNAVAILABLE`; no second request | CON-22.8 |
| 15 | The headers the backend receives and the piece gets back | Only those of CON-22.8; no cookie, no `Authorization`, no `Set-Cookie` | CON-22.8 |
| 16 | A statement read by the test module | The claims of CON-22.3; `req` matches; signature valid with the published key | CON-22.3 |
| 17 | The same statement sent twice, sent to another module, or with another body | Refused by the module of the test kit, each time | CON-22.11 |
| 18 | `key` for a command that publishes or deletes | Nothing happens; `CYX_HOST_MESSAGE_REFUSED` | CON-22.9 |
| 19 | 7 notices in one minute; a notice of 201 characters; `open` with an `https` address | The 7th `CYX_HOST_TOO_MANY_MESSAGES`; the others `CYX_HOST_MESSAGE_REFUSED` | CON-22.9 |
| 20 | A piece that never says `ready`; a piece that sends 10 invalid messages | `CYX_HOST_PIECE_NOT_READY`; `CYX_HOST_PIECE_STOPPED`; other pieces work | CON-22.4, CON-20.6 |
| 21 | A piece hidden during a stream | The stream to the backend is cancelled | CON-22.4 |
| 22 | The tokens document against the design system | Every value DSG names is a token and the reverse, in the four themes and two densities | CON-23.1, CON-23.4 |
| 23 | The theme or density changes while a piece is open | `theme` carries the new values; the piece follows | CON-23.3 |
| 24 | A token removed between two releases of one major version | CI fails | CON-23.3 |
| 25 | The pairs of the file of 0.4.0 in the four themes | 74 pairs per theme, 296 in all, each passing DSG-2.1 or DSG-1.5 | CON-23.5, DSG-2.4 |
| 26 | The file of 0.2.0 holds a token of `pattern` (VIS-14.7) | The test of CON-23.4 fails: its rule enters in 0.6.0 | CON-23.5 |
| 25 | One module answers the search after 2 seconds, another fails | The first is added when it answers; the second is named in one line | CON-24.3 |
| 26 | A search entry with an unknown field or a title of 201 characters | Dropped; the others show | CON-24.4 |
| 27 | A reference to a missing object, to one the person may not see, to a module not mounted | The same `not_found` answer | CON-25.3 |
| 28 | `ornis:ceyx/dashboard/<id>`, `…/metric/<id>` and a dashboard with `@<version>` | The dashboard; the model explorer at the metric; that version | CON-25.5 |
| 29 | `ornis:ceyx/dashboard/../x`, a text of 321 characters | `CYX_HOST_REFERENCE_INVALID` | CON-25.6 |
| 30 | A manifest whose `module` has 33 characters; 33 pieces; a section without `icon`; a side panel with `routes`; the method `TRACE`; no `languages` | `CYX_HOST_MANIFEST_REFUSED` with `CYX_CON_LIMIT` at `/module`, at `/pieces`; `CYX_CON_FIELD_MISSING` at `/pieces/0/icon`; `CYX_CON_VALUE_INVALID` at `/pieces/1/routes`, at `/backend/paths/0/methods/0`; `CYX_CON_FIELD_MISSING` at `/languages` | CON-21.1, CON-21.4, CON-21.5 |
| 31 | A message of kind `navigate`; `notice` of 201 characters; `answer` without `reply_to`; `ready` with a field; `notice` with `reply_to`; `key` without `meta` | `CYX_CON_VALUE_INVALID` at `/kind`; `CYX_CON_LIMIT` at `/body/text`; `CYX_CON_FIELD_MISSING` at `/reply_to`; `CYX_CON_UNKNOWN_FIELD` at `/body/drawn`, at `/reply_to`; `CYX_CON_FIELD_MISSING` at `/body/meta` | CON-22.1, CON-22.7 |
| 32 | A search entry with a title of 201 characters; with a field `value`; without `module` | `CYX_CON_LIMIT` at `/title`; `CYX_CON_UNKNOWN_FIELD` at `/value`; `CYX_CON_FIELD_MISSING` at `/module`: each dropped | CON-24.2, CON-24.4 |

## To verify

- By prototype, before the milestone: streams (events, Arrow) relayed to a sandboxed frame
  through the message channel, and their cost.
- By prototype, in the three browser engines: a frame with an opaque origin loads module
  scripts, style sheets and fonts under the headers of CON-20.9 (`Access-Control-Allow-Origin:
  null` with `Cross-Origin-Resource-Policy: same-origin`), and a source with a path in the
  policy matches the mount address.
- With Mergus (RDM-5.11). It accepted on 2026-12-22 the sandboxed frame, the relay and the signed
  statement. It tried CON-20.9 in Chromium only: module scripts and styles load, browser storage
  is blocked. Firefox and WebKit are still to be tried, fonts and copying included.
- To write before 0.17.0, answered to Mergus on 2026-12-22: signed statements, good and bad, in
  the test kit, one per refusal of CON-22.11 (if possible for Mergus 1.1). The icons
  of its sections, in the set of the application, as Mergus names them since its decision 0185
  (2026-12-26): `heart-pulse` (`home`), `workflow` (`flow`), `chart-gantt` (`runs`),
  `triangle-exclamation-point` (`incidents`), `table-2` (`data`), `plug` (`connections`), `boxes`
  (`models`), `file-up` (`add_data`), `settings` (`settings`), `git-pull-request` (`changes`),
  `layers` (`environments`) and `badge-check` (`trust`).
- To receive from Mergus: its trial in Firefox and WebKit (its 0.10, 2026-12-31), and the
  measured size of the piece with its map and editor (its 0.11, 2027-01-05), against CON-21.2.
- To write before 0.19.0: the field of the manifest that names the path giving the entries of a
  module's tree in the explorer (WSP-1.2), which Ceyx draws.
- To consider after 0.17.0: message kinds to choose a file and to save one.
