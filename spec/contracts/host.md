# 11.7 Host: pieces of other modules

Ceyx is the host of the platform (D-18): it owns the frame, sign-in, search, notifications and
theme; other modules keep their own screens and contribute them as pieces. These contracts are
what a module (Mergus first) and its own small host for standalone use must follow, so that
the same piece works in both.

## CON-20 Rules of hosting

- **CON-20.1.** The host is the only owner of the experience. A piece draws only inside the
  area the host gives it; the frame, the navigation, the palette, dialogs of confirmation and
  notices are drawn by the host.
- **CON-20.2.** Isolation that holds. Every piece runs in a sandboxed frame without an origin
  of its own: it cannot read the host's page, cookies or storage, and the host's content
  security policy stays as strict as before (8.8). A custom element inside the host's page is
  not accepted for another module's piece: it would run with the person's session.
- **CON-20.3.** No token reaches a piece (8.2). A piece talks only to the host, by messages.
  When it needs its own module's data it asks the host, which sends the request from the Ceyx
  server to that module with the person's identity.
- **CON-20.4.** Only declared pieces. A module is mounted only when the administrator added
  its manifest to the Ceyx configuration, with the hash of each file; a file whose hash
  differs is not loaded. Nothing is mounted because a page or a message asked for it.
- **CON-20.5.** What cannot be seen does not appear: a piece, its entry in the navigation,
  its commands and its search results exist for a person only when the person holds the
  permission the piece declares.
- **CON-20.6.** A piece that fails, is slow or misbehaves never harms the frame or another
  piece: the host shows the piece's error state, with retry, and keeps working.
- **CON-20.7.** Ceyx's own screens do not use these contracts; they are part of the
  application. A module never imports another module's code or reads its internal data.
- **CON-20.8.** The browser loads a piece from Ceyx and from nowhere else (8.8). The Ceyx
  server takes each file of a piece from the module's `backend`, checks it against the hash
  of the manifest and serves it itself, with a policy that lets the piece load only its own
  declared files, open no connection of its own and run only inside its sandbox. A piece has
  no network: everything it needs goes through `request` (CON-22).

## CON-21 `ceyx.ui_manifest`

| Field | Detail |
|---|---|
| `module`, `version` | The module's name and version |
| `host` | The major version of the host contracts it needs |
| `backend` | The base address of the module's API, as the Ceyx server reaches it, and the paths a piece may ask for |
| `permissions` | The permissions the module defines: name and description in each language. The administrator gives each to groups in Ceyx; the module keeps no users or roles |
| `pieces` | CON-21.1 |
| `references` | For each kind of object of the module, how a `ceyx.reference` to it opens (which piece, which route) |
| `search` | Whether the module answers the common search, and with which kinds |
| `languages` | The languages the pieces speak |

- **CON-21.1.** A piece: `id`; `kind` (`section`, a whole screen with its entry in the
  navigation; `side_panel`; `command`, entries of the palette); title and icon (from the
  host's icon set) per language; the document to load and its files, each with its hash; the
  permission it needs; its routes; and its budgets (size of files, time to first draw).
- **CON-21.2.** The host refuses a manifest that asks for a host version it does not have, a
  piece over the budgets the host sets [Default: 300 kB compressed, first draw in 1 s on the
  reference machine], or a file loaded from anywhere but the module's declared files.
- **CON-21.3.** Pieces are loaded only when opened.

## CON-22 `ceyx.ui_message`

- **CON-22.1.** One private channel per piece, opened by the host when it mounts the piece.
  Every message has `id`, `kind` and, for an answer, `reply_to`; each kind has a schema, and
  both sides refuse a message that does not match or that the list does not name.

| From | Kind | Says |
|---|---|---|
| Host | `start` | Language, formats, theme and design tokens, density, the route to show, the permissions the person holds for this module, the host version |
| Host | `route`, `theme`, `shown`, `hidden` | The route, the theme or the visibility changed |
| Host | `leaving` | The person is about to leave; the piece answers whether it has unsaved work |
| Host | `answer`, `part`, `end`, `failed` | The answer to a `request`, whole or in parts as a stream |
| Piece | `ready` | It has drawn; the host removes the skeleton |
| Piece | `route`, `title` | Its own state for the address; its title for the frame |
| Piece | `request` | A call to its own module's API: method, path, body. Only paths the manifest declares |
| Piece | `cancel` | It no longer waits for a request |
| Piece | `open` | Go to a `ceyx.reference` (any module) |
| Piece | `notice`, `confirm` | Ask the host to show a notice or a confirmation, and receive the choice |
| Piece | `size` | The height it needs, for a side panel |
| Piece | `key` | A key combination it did not use, so the host's shortcuts keep working |

- **CON-22.2.** A piece receives about the person only what `start` carries: language and
  permissions. No name, e-mail, token or group.
- **CON-22.3.** A `request` is sent by the Ceyx server, with a statement signed by Ceyx that
  says who acts (the person's stable identifier, or an agent on behalf of the person), which
  of the module's permissions they hold and until when (at most 60 seconds [Default]). The
  module checks the signature against Ceyx's published keys and checks the permission again
  at every action. A piece cannot name an actor.
- **CON-22.4.** A piece that does not say `ready` within 5 seconds [Default] is shown as
  failed, with retry. Requests have the limits of use of the person; a stream is cancelled
  when the piece is hidden or closed.
- **CON-22.5.** Keyboard and screen reader. The frame of a piece has a title; focus enters
  and leaves it in reading order; `key` lets the palette and the host's shortcuts work while
  focus is inside a piece.

## CON-23 `ceyx.design_tokens`

- **CON-23.1.** The design system of 10.1 as tokens in the Design Tokens Format Module
  2025.10: colors by role, the chart palettes, type scale, space, shape, layers and motion
  times; one set per theme (light, dark, high contrast).
- **CON-23.2.** A piece uses only these tokens by their role names, never a fixed color,
  typeface or size, so that it follows the theme, the density and the company's palette.
- **CON-23.3.** Token names are a contract: removing or renaming one is a major change
  (CON-1.3). Each release publishes the file; `start` delivers the values in use.

## CON-24 `ceyx.search_entry`

- **CON-24.1.** The common search asks each module that declares it, with the person's
  identity, and joins the answers. The host keeps no copy of a module's content, so a result
  can never show what the person may not see or what no longer exists.
- **CON-24.2.** An entry: the `ceyx.reference`, a title, the kind (a name of the module's
  list), one line of summary and the module. No data value.
- **CON-24.3.** Order is fixed: exact name, then start of name, then the rest; ties by module
  order and title. A module that has not answered in 800 ms [Default] is added when it does;
  one that fails is named discreetly and the others still show.

## CON-25 `ceyx.reference`

- **CON-25.1.** A stable name for an object of any module: module, kind and identifier, and
  optionally a version. Written as text `ornis:<module>/<kind>/<id>`.
- **CON-25.2.** It uses the object's stable identifier, never its name or place, so links
  between modules survive renames and moves.
- **CON-25.3.** Opening one goes to the piece and route the owner's manifest declares. A
  reference to something that does not exist, or that the person may not see, gives the same
  answer (CON-13.4).
- **CON-25.4.** Kinds of Ceyx: `dashboard`, `tab`, `panel`, `library_panel`, `view`. With
  them a module can link to a dashboard, and Ceyx can link a panel's "data as of" to the run
  of another module that published the data, when that module is mounted and the person may
  see it.

The server module "Host" and the browser module "Host frame" are in 8.5 and 8.6; the statement
is signed as 9.3.1 says, with the keys of SGN-11.

## To verify

- By prototype, before the milestone: streams (events, Arrow) relayed to a sandboxed frame
  through the message channel, and their cost.
- With Mergus's specification author (RDM-5.11, through the maintainer): that Mergus
  accepts the sandboxed frame as the only way inside Ceyx, the request relay instead of
  direct calls, and the signed statement as "the host's answer" of MG-REQ-1410.

Ceyx mounts pieces of other modules in 1.0, in version 0.16.0 (RDM-2). The contracts are
published with the specification, so a module can build its own small host before that.
