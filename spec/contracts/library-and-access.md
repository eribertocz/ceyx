# 11.6 Library and access: entry, folder, public link

What the library knows of each item, who may do what to it, and how a dashboard is opened to
the public. The record of a person (CON-19) is in [`person.md`](person.md).

## CON-16 `ceyx.entry`

- **CON-16.1.** An entry is what the library knows of one item: a dashboard, a pattern, a
  library panel or a personal view. The item's content is another document (`ceyx.dashboard`,
  `ceyx.panel`, `ceyx.view_state`); the entry says where it is, what state it is in and which
  versions it has. Its fields are in CON-16.10.
- **CON-16.2.** The address of an item uses its `id`, never its name or folder: renaming or
  moving never breaks a link, a favorite or a reference.
- **CON-16.3.** In one folder, two items of the same kind cannot have the same name, compared
  as CNV-4.2 says (case folded, diacritics significant: "papa" and "papá" are two names). The
  second is refused with `CYX_LIB_NAME_TAKEN`;
  CON-16.14 says how this is decided between servers.
- **CON-16.4.** Lists show only what the person may view; counts, search results and
  "used in" never count what they may not (CON-13.4). A list is paged by a cursor (CON-31),
  in one of the fixed orders: `name` (collation of CNV-4), `changed` (last change, newest
  first), `opened` (last opened by me, newest first); ties are broken by `id`.
- **CON-16.5.** Search reads name, description, tags, the names of tabs, the titles of panels
  and the names of the metrics and fields a dashboard uses, at most 4 KiB of text per item
  (STO-5); the rest of a dashboard's texts is not searchable. So "where is this metric used?"
  is one search, for an author before a change to the model and for a reader looking for a
  figure. Matching follows CNV-4. A search answers at most 200 entries per page.
- **CON-16.6.** Versions. The history of an entry is the ordered list of its published
  versions, each with identity, instant, who, note and, from 0.10.0, the `ceyx.change_summary`
  against the one before, delivered after Delivery (ROL-4): CON-68. Restoring one makes it the
  draft (CON-48.6), which readers see only when it is published; history is never rewritten.
- **CON-16.7.** Publishing sets `published` to the draft's identity. It needs a person (never
  a program), `publish` (ROL-2.5) on the folder, and a check that is `publishable` for that
  exact identity (CON-6); otherwise `CYX_LIB_NOT_PUBLISHABLE`. The server makes that check itself,
  of the whole dashboard and with the catalog of the person who publishes, before the act is
  recorded: no report is stored, and none a client sends is believed. When that catalog cannot
  be asked for, the act answers that failure and nothing is published. Who receives
  `CYX_LIB_NOT_PUBLISHABLE` learns the findings from `POST /entries/{entry}/check`. A library
  panel is published the same way.
- **CON-16.8.** The trash bin keeps an item 30 days [Default] (ROL-5.4). Recovering returns it
  to its folder, or to the personal folder of whoever recovers when the folder is gone. An
  item in the trash bin cannot be opened by readers (`not_found`, CON-13.4), and its public
  links stop on every server within 5 seconds (CON-18.4).
- **CON-16.9.** An entry is changed only by the acts of CON-16.11 and CON-16.12, each one an
  activity record (CON-15.8). Every act on an existing entry says which state of the entry it
  was made on (`on`, the entry's identity), and is refused with `CYX_LIB_STATE_CHANGED` when
  that state has changed.
- **CON-16.10.** The fields of `ceyx.entry`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.entry` |
| `id`, `kind` | id; enum | Yes | Stable identifier, which never starts with `f_` or `p_`, the beginnings of the `id` of a folder (CON-17.8): the `id` of a new entry is `e_` and 32 lowercase hexadecimal digits of a new identifier of the randomness port (ENG-4.2); `dashboard`, `pattern`, `library_panel` or `view` |
| `name` | string | Yes | 1 to 200 characters. Text of the author (CON-1.7) |
| `description`, `tags` | string; array | No | At most 2 000 characters; at most 20 tags of 1 to 50 characters, compared as CNV-4 |
| `folder` | id | Yes, except `view` | Where it lives. A view names its `dashboard` and its `owner` instead, and has no `folder` |
| `dashboard`, `owner` | id; person | Only `view`, and there required | The dashboard the view is of, and the person who owns it |
| `published` | object | No | The published version: `identity`, `at` (instant), `by` (person), `note` (at most 500 characters). Absent when never published |
| `draft` | object | No | The current draft: `identity`, `changed_at` (instant), `by` (person). Absent when equal to the published version. Delivered only with `edit` on the folder |
| `trash` | object | No | When in the trash bin: `since` and `until` (instants), `from`, the `id` of the folder it came from, and `with`, the `id` of the folder whose deletion sent it there (CON-66.1) |
| `endorsed` | object | No | The mark "reviewed": `by` and `at`. Removed by itself when a new version is published |
| `public` | boolean | No | Whether a public link pins it; delivered only with `edit` on the folder or `public_links` |
| `uses`, `used_in` | array; integer | No | For a dashboard, the library panels it links and their versions, each `id` and `version` (identity), at most 1 000 (the panels of a dashboard, CON-2); for a library panel, how many dashboards the person may view use it |
| `model_state` | object | No | CON-16.16: `broken` (integer, 0 or more) for the published version |
| `start` | boolean | Only `view`, and there required | The owner's "my start" for that dashboard (NAV-11); at most one per dashboard |
| `may` | array of enum | Yes | The actions of ROL-2.5 the person who asks may do on this item |
| `created` | object | Yes | `at` (instant) and `by` (person) |
| `identity` | identity | Yes | The state of the entry, named by acts as `on` (CON-16.9) |

- **CON-16.11.** The acts that create an item. Each needs the action shown, on the target
  folder, and is recorded (CON-15.8): `import` and `save_library_panel` as their own acts, the
  others as `create_dashboard` with the way in `after`. All are open to a program with
  `ceyx:edit` (SGN-8.3), because they create only drafts:

| Way | Action | Input | Gives |
|---|---|---|---|
| `empty` (EDT-3.1) | `create` | `folder`, `name`, the name of the first tab | A draft with that one empty tab |
| `from_pattern` (EDT-3.2) | `create` | `folder`, `name`, the pattern `id` and version | A draft that is the pattern's definition with new identifiers |
| `from_metric` (EDT-3.3) | `create` | `folder`, `name`, a metric of the person's catalog | A draft with the first tab the fixed rules of EDT-3.3 propose; the same input gives the same draft |
| `duplicate` (EDT-3.4) | `create`, and `view` on the source | The source `id` and version, `name` | A draft in the person's personal folder, with new identifiers; nothing of the source's history |
| `copy_on_conflict` (EDT-20.4) | `create` | The dashboard `id` and the edits not applied | "Keep mine as a copy": a draft in the personal folder with the person's content |
| `import` (EXP-7.2) | `create` | A dashboard file, `folder` | A draft, after the check; limits of EXP-7.4 |
| `save_library_panel` (EDT-6.1) | `library` | `folder`, `name`, `description`, a `ceyx.panel` or the `id` of a panel of a draft | A library panel draft. Targets held by the dashboard (drill and button targets, CON-3.5) are not part of it |

- **CON-16.12.** The acts on an existing entry:

| Act | Action | Input besides `on` | Effect |
|---|---|---|---|
| `rename` | `organize` | `name`, `description` | New name and description (CON-16.3) |
| `set_tags` | `organize` | `tags` | Replaces the tags |
| `move` | `organize` on both folders | `folder` | Moves the item; `try` mode as CON-17.4 |
| `publish` | `publish` | `draft` (the identity checked), `note` | CON-16.7 |
| `restore` | `publish` | `version` | The draft is that version (CON-16.6, CON-48.6) |
| `delete` | `delete` | — | To the trash bin (CON-16.8). A library panel in use is refused: `CYX_LIB_PANEL_IN_USE`, with the entries the person may view in `accepted` |
| `recover` | `delete` | — | Out of the trash bin |
| `endorse`, `remove_endorsement` | `endorse` | — | Sets or clears `endorsed` |
| `download_definition` | `download_definition` | `version`, or the draft when absent | The dashboard file (EXP-7.1, EXP-7.11) |

- **CON-16.13.** The `base` of the first `ceyx.edit` on a new draft is the `draft.identity`
  the creating act answers. Creation is all or nothing: a failed creation leaves no entry.
- **CON-16.14.** Names between servers. A name is claimed by creating the next step of the
  name-claim sequence keyed by the hash of (folder `id`, kind, name normalized as CNV-4),
  with claim and release steps (STO-3). Creating, renaming, moving and recovering claim the
  new name before the entry's own step and release the old one after it; a claim left by an
  act that did not commit (CON-15.4) is released by the next act that meets it.
- **CON-16.15.** Search is silent. A match on the name of a metric or a field counts only
  when that item is in the catalog of the person who searches; a match on a text of a panel
  that Delivery would remove for that person does not count either. The titles of panels and the names
  of tabs of a published version count for everyone with `view` (ROL-4.2). Of an entry never published, those and
  the names of the model count only for a person who receives its draft (CON-65.2). The name of an item is its `reference` and its
  `label` in the catalog of the person who searches; when that catalog cannot be read, the search answers
  without the names of the model. The isolation tests
  (TST-2) cover search by model names.
- **CON-16.16.** `model_state` is computed per request, with the catalog of the person who
  asks: how many different items of the version are not in it. A catalog does not tell an item that is gone from one
  that person may not see, so it is delivered only with `edit`. It is never stored and
  never shared between people. Someone with `library_admin` receives definitions through
  Delivery like anyone else (ROL-4.1).
- **CON-16.17.** A person sees the entries with broken references among those they may edit
  as one list (NAV-12), built from `model_state`.
- **CON-16.18.** Restore points are made and used only through edits (CON-5.18); the library
  has no act of its own for them. Returning to one is an edit that can be undone, never a
  rewrite of the draft's history.
- **CON-16.19.** Personal views (NAV-11) are entries of kind `view`, owned by one person and
  changed only by that person with `personal_views`: save (a `complete` view state,
  CON-8.2), rename, delete, set or clear `start`. At most 50 per person and dashboard
  [Default]. They are not activity records (CON-15.1). A view's link opens for someone else
  only as ROL-2.2 says.
- **CON-16.20.** A program never does `publish`, `restore`, `delete`, `recover`, `endorse` or
  `move` into a shared folder: `CYX_LIB_PROGRAM_NOT_ALLOWED` (PRI-24, ROL-2.3).
- **CON-16.21.** Before the step of any act of CON-16.11, CON-16.12, CON-17.10 or CON-18.13
  is written, the server reads the folder's grants and the item's state from storage, never
  from the index (STO-5.4).
- **CON-16.22.** Limits (constants): an entry is at most 64 KiB; the texts as CON-16.10; a
  page of a list has at most 200 entries; a search text at most 200 characters.
- **CON-16.23.** In `ceyx.entry` and `ceyx.folder`, a person is the `id` of CON-19.5, an object
  of `issuer` (at most 2 000 characters) and `subject` (at most 255); `may` holds names of the
  table of ROL-2.5, at most 27; `endorsed` is `by` (person) and `at` (instant). The schema
  `contracts/schemas/ceyx.entry.schema.json` refuses a `view` without `dashboard`, `owner` or
  `start`, or with `folder` (`CYX_CON_FIELD_MISSING`, `CYX_CON_VALUE_INVALID` at the field),
  and any other kind without `folder`, or with `dashboard`, `owner` or `start`.

- **CON-16.24.** **Acts and states.** An act on an entry whose state does not take it is refused
  with `CYX_LIB_WRONG_STATE`: `recover` of an item that is not in the trash bin; any other act
  on an item in the trash bin, for someone who may see it there (ROL-9.5); `endorse` of an item
  that is endorsed, and `remove_endorsement` of one that is not. More than 20 tags in `set_tags`
  is refused as in any document, `CYX_CON_LIMIT` at `/tags` (CON-16.10).

## CON-17 `ceyx.folder`

- **CON-17.1.** Grants name only groups, only from the list the administrator declared
  (ROL-1); a group outside it is refused with `CYX_LIB_GROUP_UNKNOWN`. There is no grant to
  one person and none on one dashboard (ROL-3.1).
- **CON-17.2.** Grants only add going down (ROL-3.3): the contract has no way to write
  "remove".
- **CON-17.3.** The role is the ceiling (ROL-3.4): `effective` already shows it per group.
- **CON-17.4.** See before doing. Changing grants, moving a folder or moving an item to
  another folder can be asked in `try` mode: the answer lists which groups gain and which lose
  access to what, and which public links are affected, and changes nothing. The interface
  always shows it before the person confirms.
- **CON-17.5.** A personal folder has no grants and is seen only by its owner; someone with
  `library_admin` sees that it exists and when it was last used, and may reassign it
  (ROL-8), which is recorded.
- **CON-17.6.** `grants` and `effective` are delivered only to someone with `grant` on the
  folder. Others receive the folder's name and their own `may`.
- **CON-17.7.** A folder is deleted only when empty; deleting with content sends the content
  to the trash bin first, as one act that is recovered as one (CON-66).
- **CON-17.8.** The fields of `ceyx.folder`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.folder` |
| `id`, `name` | id; string | Yes | Name of 1 to 200 characters, unique among the shared folders of its parent (CNV-4); a personal folder takes part in no such comparison (ROL-10.2). The `id` of a personal folder is `p_` and the first 62 lowercase hexadecimal digits of the SHA-256 of the canonical form of its `owner` (CON-16.23), the same before and after it is stored (ROL-10.1); a folder reassigned (ROL-10.5) keeps its `id`, so when that `id` is already held by a folder that is not the owner's personal folder, the owner's personal folder is `p_`, the first 58 of those digits, `_` and the first of 1 to 999 that gives an `id` not held in the tree; the `id` of a shared folder is `f_` and 32 lowercase hexadecimal digits of a new identifier of the randomness port (ENG-4.2) |
| `parent` | id | No | Absent at the top. At most 8 levels [Default] |
| `kind` | enum | Yes | `shared`, or `personal` with `owner` |
| `owner` | person (CON-16.23) | Only `personal`, and there required | The person whose folder it is |
| `grants` | array | No | What this folder adds: each a `group` (1 to 256 characters) and a `level` (`view`, `edit`, `manage`); at most 100. Never on a personal folder (CON-17.5) |
| `effective` | array | Computed | Every group with access, its `level` and `from`, the `id` of the folder it comes from, in increasing byte order of `group`; at most 10 000 (CFG-3.8). Never on a personal folder |
| `trash` | object | No | When in the trash bin (CON-66): `since` and `until` (instants), and, when present, `from`, its parent before, and `with`, the folder whose deletion sent it there |
| `may` | array of enum | Yes | The actions of ROL-2.5 the person who asks may do here (ROL-9) |
| `identity` | identity | Yes | The state acts name as `on` |

- **CON-17.9.** Every act on the structure of folders (create, rename, move, delete,
  reassign) is a step of one "folder tree" sequence of the installation (STO-3), which alone
  decides names among siblings, depth and cycles; two such acts at once are ordered by it
  and the second is checked against the first. A move that would put a folder inside itself
  is `CYX_LIB_FOLDER_CYCLE`; one that would pass the depth limit is `CYX_LIB_DEPTH`.
  Two moves that would make a cycle only together are ordered by the tree: the second
  answers `CYX_LIB_FOLDER_CYCLE`, never `CYX_STO_CONFLICT`. An act that loses its step to an act on
  another folder is checked again and tried again, each time after a random wait that doubles,
  until 30 seconds after it began, an attempt under way going to its end; it then answers
  `CYX_STO_UNAVAILABLE`, with nothing done. So is the step of the tree an import, a move or the act
  that forgets a person writes on its way. Nobody is told that somebody changed a folder that nobody
  changed.
- **CON-17.10.** The acts on a folder, each made on a state (`on`) and recorded (CON-15.8):

| Act | Action | Input |
|---|---|---|
| `create_folder` | `folders` on the parent | `parent`, `name` |
| `rename_folder` | `folders` on the parent (ROL-9.3) | `name` |
| `move_folder` | `folders` on the parent and on the new parent (ROL-9.3) | `parent`; `try` mode (CON-17.4) |
| `delete_folder` | `folders` on the parent (ROL-9.3) | — (CON-17.7) |
| `recover_folder` | `folders` on the parent (ROL-9.3) | — (CON-66.3) |
| `set_grants` | `grant` | The whole list of `grants`; `try` mode. Never by a program |
| `reassign_personal_folder` | `library_admin` | The new owner (ROL-8, ROL-10.5) |

- **CON-17.11.** Limits (constants): a folder document is at most 64 KiB; 100 grants; 10 000
  folders per installation is the size STO-12 measures, not a refusal. The only refusal by
  number is a part of the folder tree over 64 MB (`CYX_LIB_TOO_MANY`, CON-50.4), reached only
  near a million folders (CON-49.3).

## CON-18 `ceyx.public_link`

- **CON-18.1.** The secret is 256 random bits from the randomness port. The address is shown
  once, when the link is created; afterwards nobody, the administrator included, can read it
  again. "Renew" gives a new address and stops the old one.
- **CON-18.2.** Reading storage is not enough to open a public dashboard or to learn a
  password: only hashes are kept. The password uses the slow hash of 9.3, with its own random
  salt. Writing to storage is another matter: it equals administrator rights (STO-10.4).
- **CON-18.3.** An address that does not exist, has expired, was revoked, or whose dashboard
  is in the trash bin gives the same answer, `CYX_LINK_NOT_AVAILABLE`, shown as "This link is
  not available". Wrong passwords are braked as CON-18.11 says. The link is checked before the
  public identity's token is obtained or used (SGN-9.3), so an invalid link never reaches
  Accipiter.
- **CON-18.4.** Revoking, expiry, renewal and a change of password take effect on every
  server within 5 seconds (the bound of STO-5.3; not configurable); a server that cannot
  follow the feed answers `unavailable` (STO-5.10).
- **CON-18.5.** The public receives only the pinned version, after Delivery with the catalog
  of the public identity (ROL-6), and only what CON-8.8 and CON-9.6 allow. No draft, no
  history, no library, no search, no personal views, no "What changed", no events, no
  program door.
- **CON-18.6.** Nothing is kept about a visitor: no address, no cookie beyond the one of
  CON-18.9, no count per visitor in storage. Use is recorded as a number per link per day
  (`uses_by_day`, kept 400 days [Default]) and as `last_used_on`; it is never an activity
  record (CON-15.1).
- **CON-18.7.** Public pages ask search engines not to index them
  (`X-Robots-Tag: noindex, nofollow`) and send no referrer to other sites
  (`Referrer-Policy: no-referrer`).
- **CON-18.8.** Moving the link to a newer version is an act of the administrator
  (`move_link_version`), after seeing it as the public will (ROL-6); the record keeps the
  version before and after.
- **CON-18.9.** The password cookie. After a right password the server sets a cookie named
  `__Host-ceyx-link`, with `Secure`, `HttpOnly`, `SameSite=Strict` and path `/`. It holds 256
  random bits; the server keeps their hash with the link `id` and the hash of the current
  `password_hash`. It lasts at most 12 hours [Default] and stops when the link is renewed,
  revoked, expires or changes password. It carries nothing about the visitor and never the
  password. A browser holds one such cookie: opening a second protected link asks its
  password again.
- **CON-18.10.** The fields of `ceyx.public_link`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.public_link` |
| `id` | id | Yes | Identifier of the link in lists and in the activity log; not the secret |
| `secret_hash` | identity | Yes, stored only | SHA-256 of the secret part of the address, in the form `identity` (CON-1.23). Never delivered; the secret itself is never stored |
| `dashboard`, `version` | id; identity | Yes | The dashboard and the exact published version it pins (ROL-6) |
| `view` | `ceyx.view_state` | No | The `complete` state the public opens on |
| `may_change` | object | No | `filters` and `choices` (lists of `id`, at most 50 and 20 as CON-2; default: all of the pinned version, locked filters never), `selections` and `drill` (booleans, default `true`). What CON-8.8 lets the public set is narrowed by it |
| `expires_at` | instant | No | — |
| `password_hash` | object | No, stored only | `iterations` (600 000 to 100 000 000), `salt` and `hash` (each 32 bytes as 64 lowercase hexadecimal digits) of PBKDF2-HMAC-SHA256. Never delivered; `has_password` (boolean) is delivered instead |
| `has_password` | boolean | Yes, delivered only | Whether the link has a password |
| `allow_export` | boolean | No | `false` by default |
| `limits` | object | Yes | CON-18.12: `requests_per_minute`, `requests_per_minute_per_address` and `queries_per_minute`, each an integer 1 to 1 000 000 |
| `created`, `updated` | objects | Yes | `by` (person, CON-16.23) and `at` (instant) |
| `last_used_on` | date | No | The day of the last use, not the instant |
| `revoked_at` | instant | No | — |
| `model_state` | object | Computed, delivered only | `broken` (integer, 0 or more): the broken references of the pinned version for the public identity (CON-16.16) |

- **CON-18.11.** The password brake. Failures are counted per link and per client address
  (the address as ADM-8.3 gives it), in memory only, 10 in 15 minutes per server [Default],
  not divided between servers; over it the answer is `CYX_LINK_TOO_MANY_ATTEMPTS` with
  `retry_after_seconds`, before any hash is computed. At most 4 password hashes run at once
  per server [Default]; a request over that is refused the same way. A delay is always a
  `retry_after_seconds`, never a held connection. A link is never locked for everyone.
- **CON-18.12.** One user for Accipiter. Every visitor of every link queries with the public
  identity, which is one user of the `external` lane (Accipiter LIM-4.1, IDN-8.3). So:
  the queries of all public links pass one queue per server, sized from the capabilities of
  the public identity as CON-9.13; the size of a public result is bounded by that lane
  (`max_rows`); `limits` of a link holds `requests_per_minute` to Ceyx for the link and per
  client address [Default: 600 and 60] and `queries_per_minute` to Accipiter [Default: 20].
  The sum of `queries_per_minute` over the links in force never exceeds the
  `requests_per_minute` Accipiter reports for the public identity: creating or changing a
  link beyond it is refused with `CYX_LINK_LIMITS_EXCEED_LANE`, and `ceyx check` (ADM-7)
  fails when a later change of the lane breaks it. Over a limit the visitor gets
  `CYX_LINK_BUSY` with `retry_after_seconds`.
- **CON-18.13.** The acts on a link need `public_links` (ROL-2.5), a person in the browser
  (never a program), and are recorded with before and after (CON-15.8): `create_link`
  (answers the address once), `change_link` (expiry, password, `may_change`, `allow_export`,
  `limits`, `view`), `renew_link`, `revoke_link`, `move_link_version`. The version pinned
  must be a published version of that dashboard: otherwise `CYX_LINK_VERSION_INVALID`.
- **CON-18.14.** When the public identity's daily quota in Accipiter is spent
  (`ACC_LIM_QUOTA`), the visitor gets `CYX_LINK_QUOTA` with the time Accipiter states ("try
  again tomorrow") and nothing is retried; the administrator sees it in Health (ADM-6).
- **CON-18.15.** Limits (constants): a link document is at most 128 KiB; a password of 8 to
  200 characters; `uses_by_day` holds one integer per day.
- **CON-18.16.** The stored form and the delivered form. A link as stored holds
  `secret_hash` and never `has_password` or `model_state`; a link as delivered holds
  `has_password` and never `secret_hash` or `password_hash`. The schema tells them apart by
  `secret_hash`: with it, `has_password` and `model_state` are `CYX_CON_VALUE_INVALID`;
  without it, `has_password` is required and `password_hash` is `CYX_CON_VALUE_INVALID`.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_LIB_NOT_FOUND` | An entry, a folder or a version does not exist, is in the trash bin for a reader, or may not be viewed | `not_found` | Not found. | CON-16.4, CON-16.8 |
| `CYX_LIB_NOT_ALLOWED` | The person lacks the action the act needs on that folder | `not_allowed` | You cannot do this here. | CON-16.11, CON-16.12, CON-17.10 |
| `CYX_LIB_PROGRAM_NOT_ALLOWED` | A program asks an act only a person may do | `not_allowed` | A program cannot do this. | CON-16.20 |
| `CYX_LIB_NAME_TAKEN` | The folder already has an item of that kind, or a sibling folder, with that name | `conflict` | That name is already used here. | CON-16.3, CON-17.8 |
| `CYX_LIB_STATE_CHANGED` | The entry or folder changed since the state the act names | `conflict` | This item changed. Load it again. | CON-16.9 |
| `CYX_LIB_NOT_PUBLISHABLE` | The check of the draft to publish is not `publishable` | `invalid_document` | This draft cannot be published until its check passes. | CON-16.7 |
| `CYX_LIB_PANEL_IN_USE` | A library panel in use is deleted | `conflict` | This library panel is in use. | CON-16.12 |
| `CYX_LIB_GROUP_UNKNOWN` | A grant names a group that is not declared | `invalid_document` | This group is not declared. | CON-17.1 |
| `CYX_LIB_DEPTH` | A folder would lie deeper than the limit | `limit` | Folders cannot be nested deeper. | CON-17.9 |
| `CYX_LIB_WRONG_STATE` | An act on an entry whose state does not take it (CON-16.24) | `conflict` | This cannot be done to this item now. | CON-16.24 |
| `CYX_LIB_FOLDER_CYCLE` | A folder would be moved inside itself | `invalid_document` | A folder cannot be moved inside itself. | CON-17.9 |
| `CYX_LIB_TOO_MANY` | Over a count limit: named restore points, personal views, folders in one part of the folder tree | `limit` | The limit of items was reached. | CON-16.10, CON-5.18, CON-16.19, CON-50.4 |
| `CYX_LINK_NOT_AVAILABLE` | The link does not exist, expired, was revoked or renewed, or its dashboard is in the trash bin | `not_found` | This link is not available. | CON-18.3 |
| `CYX_LINK_PASSWORD_REQUIRED` | A protected link is opened without the cookie of CON-18.9, or with a wrong password | `not_allowed` | This link needs its password. | CON-18.9, CON-18.11 |
| `CYX_LINK_TOO_MANY_ATTEMPTS` | The password brake | `too_many_requests` | Too many attempts. Try again later. | CON-18.11 |
| `CYX_LINK_BUSY` | A limit of use of the link or of the public queue | `too_many_requests` | This link is busy. Try again shortly. | CON-18.12 |
| `CYX_LINK_QUOTA` | The daily quota of the public identity is spent | `too_many_requests` | This link has reached its limit for today. | CON-18.14 |
| `CYX_LINK_LIMITS_EXCEED_LANE` | The links' limits together exceed what Accipiter allows the public identity | `limit` | The limits of the public links exceed what Accipiter allows. | CON-18.12 |
| `CYX_LINK_VERSION_INVALID` | A link pins something that is not a published version of its dashboard | `invalid_document` | A public link needs a published version. | CON-18.13 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Two servers create "Sales" and "SALES" in one folder at once | One succeeds; the other `CYX_LIB_NAME_TAKEN` | CON-16.3, CON-16.14 |
| 2 | A rename made on an old state of the entry | `CYX_LIB_STATE_CHANGED` | CON-16.9 |
| 3 | A reader searches the name of a metric that is not in their catalog | No dashboard is found by it; an author who has the metric finds them | CON-16.15 |
| 4 | A list for a reader of a folder with one item in another folder they may not view | Not listed, not counted, also in "used in" | CON-16.4 |
| 5 | `model_state` of one dashboard for two authors with different catalogs; for a reader | Each gets the count of their own catalog; none; nothing stored | CON-16.16 |
| 6 | An import through the browser; an import whose file is refused | A draft, the `first_version` of its entry; from 0.10.0, when `edit` enters, the answer also holds `draft.identity` (CON-16.10); no entry left by the refused one | CON-16.11, CON-16.13 |
| 7 | A program asks `publish`; a program asks `set_grants` | `CYX_LIB_PROGRAM_NOT_ALLOWED` | CON-16.20 |
| 8 | Publish of a draft whose check is not `publishable` | `CYX_LIB_NOT_PUBLISHABLE` | CON-16.7 |
| 9 | Delete of a library panel used by 3 dashboards, one the person may not view | `CYX_LIB_PANEL_IN_USE`; 2 entries listed | CON-16.12 |
| 10 | A dashboard goes to the trash bin | Readers get `not_found` on every server | CON-16.8 |
| 11 | A group loses "Edit" and one second later a member renames the entry | Refused: the grants were read from storage | CON-16.21 |
| 12 | The 51st unnamed restore point | The oldest unnamed is dropped; named ones stay | CON-5.18 |
| 13 | Two folder moves at once that would form a cycle | One succeeds; the other `CYX_LIB_FOLDER_CYCLE` | CON-17.9 |
| 14 | A grant to a group that is not declared; a folder at level 9 | `CYX_LIB_GROUP_UNKNOWN`; `CYX_LIB_DEPTH` | CON-17.1, CON-17.9 |
| 15 | `set_grants` in `try` mode | Lists who gains and loses and the links affected; nothing changes | CON-17.4 |
| 16 | A folder read by someone without `grant` | Name and own `may`; no `grants`, no `effective` | CON-17.6 |
| 17 | A link that does not exist, an expired one, a revoked one | Same `CYX_LINK_NOT_AVAILABLE`, same body and timing class | CON-18.3 |
| 18 | The cookie after a right password | `__Host-ceyx-link`, `Secure`, `HttpOnly`, `SameSite=Strict`; stops when the password changes | CON-18.9 |
| 19 | 11 wrong passwords from one address; a right one from another address meanwhile | The first address gets `CYX_LINK_TOO_MANY_ATTEMPTS`; the other enters | CON-18.11 |
| 20 | 5 password requests at once | 4 hashes run; the fifth is refused at once with `retry_after_seconds` | CON-18.11 |
| 21 | Links whose `queries_per_minute` sum to 80 with a lane of 60 | The last is refused with `CYX_LINK_LIMITS_EXCEED_LANE`; `ceyx check` fails if the lane is lowered later | CON-18.12 |
| 22 | `ACC_LIM_QUOTA` on a public link | `CYX_LINK_QUOTA` with the time; no retry | CON-18.14 |
| 23 | A link read back after creation, by the administrator | No secret, no hash; `has_password` only | CON-18.10 |
| 24 | A public page | `noindex`; no referrer; no events, search or program door | CON-18.5, CON-18.7 |
| 25 | An entry of kind `view` with `folder`; one without `start`; a `dashboard` without `folder`; a `dashboard` with `owner` | `CYX_CON_VALUE_INVALID` at `/folder`; `CYX_CON_FIELD_MISSING` at `/start`; at `/folder`; `CYX_CON_VALUE_INVALID` at `/owner` | CON-16.10, CON-16.23 |
| 26 | An entry whose `may` holds `sing`; 21 tags; an empty `name` | `CYX_CON_VALUE_INVALID` at `/may/1`; `CYX_CON_LIMIT` at `/tags`; `CYX_CON_VALUE_INVALID` at `/name` | CON-16.10, CON-16.23 |
| 27 | A personal folder without `owner`; a shared one with `owner`; a personal one with `grants` | `CYX_CON_FIELD_MISSING` at `/owner`; `CYX_CON_VALUE_INVALID` at `/owner`; at `/grants` | CON-17.5, CON-17.8 |
| 28 | A grant of level `remove`; a group of 257 characters; 101 grants | `CYX_CON_VALUE_INVALID` at its `level`; `CYX_CON_LIMIT` at its `group`; at `/grants` | CON-17.2, CON-17.8 |
| 29 | A delivered link with `password_hash`; one without `has_password`; a stored link with `has_password` | `CYX_CON_VALUE_INVALID` at `/password_hash`; `CYX_CON_FIELD_MISSING` at `/has_password`; `CYX_CON_VALUE_INVALID` at `/has_password` | CON-18.10, CON-18.16 |
| 30 | A `password_hash` of 100 000 iterations; `limits` without `queries_per_minute`; `queries_per_minute` 0 | `CYX_CON_VALUE_INVALID` at `/password_hash/iterations`; `CYX_CON_FIELD_MISSING` at `/limits/queries_per_minute`; `CYX_CON_VALUE_INVALID` there | CON-18.10, CON-18.12 |
| 31 | `recover` of an entry not in the trash bin; `rename` of one in it by its folder's manager; `endorse` twice; `set_tags` with 21 tags; two crossed moves of folders A into B and B into A at once | `CYX_LIB_WRONG_STATE` three times; `CYX_CON_LIMIT` at `/tags`; one move done, the other `CYX_LIB_FOLDER_CYCLE` | CON-16.24, CON-17.9 |
| 32 | From 0.15.0: each way of CON-16.11 through the program door with `ceyx:edit` | A draft; the answer's `draft.identity` is accepted as `base` of an edit | CON-16.11, CON-16.13 |
| 33 | From 0.16.0: a dashboard with a public link goes to the trash bin | Its public link stops within 5 seconds on every server | CON-16.8 |
| 34 | From 0.5.0: a group loses "Edit" and one second later a member publishes | Refused: the grants were read from storage | CON-16.21 |
| 35 | Three people act without pause on three folders, with a store that takes 900 ms more | Every act is done, or answers `CYX_STO_UNAVAILABLE` with nothing done; never `CYX_STO_CONFLICT` | CON-17.9 |

## Verification

- For Accipiter a user is the identity (issuer, subject), and limits are per user and per
  lane (Accipiter LIM-4.1); the default `external` lane allows 60 requests per minute, 4
  simultaneous, 100 000 rows and 600 seconds of execution per day, and the administrator of
  Accipiter may raise them for one subject (LIM-4.6). Read 2026-12-09.
- The password hash and its parameters are in 9.3; how lists, search and "used in" stay fast
  without a database is STO-5.
