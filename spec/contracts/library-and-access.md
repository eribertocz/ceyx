# 11.6 Library and access: entry, folder, public link, person

## CON-16 `ceyx.entry`

- **CON-16.1.** An entry is what the library knows of one item: a dashboard, a pattern, a
  library panel or a personal view. The item's content is another document (`ceyx.dashboard`,
  `ceyx.panel`, `ceyx.view_state`); the entry says where it is, what state it is in and which
  versions it has.

| Field | Detail |
|---|---|
| `id`, `kind` | Stable identifier; `dashboard`, `pattern`, `library_panel` or `view` |
| `name`, `description`, `tags` | For lists and search. Text of the author (CON-1.7) |
| `folder` | Where it lives. A view names its dashboard and its owner instead |
| `published` | The published version: identity, instant, who, note. Absent when never published |
| `draft` | The current draft: identity, last change, who. Absent when equal to the published version |
| `trash` | When in the trash: since when, until when, and the folder it came from |
| `endorsed` | A mark "reviewed" set by someone with Manage on the folder: who and when. It is removed by itself when a new version is published |
| `public` | Whether a public link pins it (shown only to authors and administrators) |
| `uses`, `used_in` | For a dashboard, the library panels it links and their versions; for a library panel, how many dashboards use it |
| `model_state` | Computed, not written by anyone: whether the published version has broken references against the current catalog, and how many |
| `created` | Instant and who |

- **CON-16.2.** The address of an item uses its `id`, never its name or folder: renaming or
  moving never breaks a link, a favorite or a reference.
- **CON-16.3.** In one folder, two items of the same kind cannot have the same name (compared
  without case or accents).
- **CON-16.4.** Lists show only what the person may view; counts, search results and
  "used in" never count what they may not (CON-13.4). A list is paged by a cursor, in one of
  the fixed orders (name, last change, last opened by me).
- **CON-16.5.** Search reads name, description, tags, the texts of a dashboard and the names
  of the metrics and fields it uses. So "where is this metric used?" is one search, for an
  author before a change to the model and for a reader looking for a figure.
- **CON-16.6.** Versions. The history of an entry is the ordered list of its published
  versions, each with identity, instant, who, note and the `ceyx.change_summary` against the
  one before. Restoring one creates a draft with that content; history is never rewritten.
- **CON-16.7.** Publishing sets `published` to the draft's identity. It needs a person, the
  role and "Edit" on the folder, and a check that is `publishable` for that exact identity
  (CON-6). A library panel is published the same way.
- **CON-16.8.** The trash keeps an item 30 days [Default] (2.5). Recovering returns it to its
  folder, or to the personal folder of whoever recovers when the folder is gone. An item in
  the trash cannot be opened by readers; its public links stop at once.
- **CON-16.9.** An entry is changed only by acts (rename, move, publish, delete, recover,
  endorse), each one an activity record (CON-15). Every act says which state of the entry it
  was made on, and is refused with `conflict` when that state has changed.

## CON-17 `ceyx.folder`

| Field | Detail |
|---|---|
| `id`, `name`, `parent` | A folder and where it hangs; at most 8 levels [Default] |
| `kind` | `shared`, or `personal` with its owner |
| `grants` | What this folder adds: each a group and a level (`view`, `edit`, `manage`) |
| `effective` | Computed in the answer: every group with access, its level and the folder it comes from |

- **CON-17.1.** Grants name only groups, only from the list the administrator declared
  (2.1); a group outside it is refused. There is no grant to one person and none on one
  dashboard (2.3).
- **CON-17.2.** Grants only add going down (2.3): the contract has no way to write "remove".
- **CON-17.3.** The role is the ceiling (2.3): `effective` already shows it per group.
- **CON-17.4.** See before doing. Changing grants, moving a folder or moving an item to
  another folder can be asked in `try` mode: the answer lists which groups gain and which lose
  access to what, and which public links are affected, and changes nothing. The interface
  always shows it before the person confirms.
- **CON-17.5.** A personal folder has no grants and is seen only by its owner; the
  administrator sees that it exists and when it was last used, and may reassign it (2.8),
  which is recorded.
- **CON-17.6.** `grants` and `effective` are delivered only to someone with Manage on the
  folder and to the administrator. Others receive the folder's name and their own level.
- **CON-17.7.** A folder is deleted only when empty; deleting with content sends the content
  to the trash first, as one act that is recovered as one.

## CON-18 `ceyx.public_link`

| Field | Detail |
|---|---|
| `id` | Identifier of the link in lists and in the activity log; not the secret |
| `secret_hash` | Hash of the secret part of the address. The secret itself is never stored |
| `dashboard`, `version` | The dashboard and the exact published version it pins (2.6) |
| `view` | Optional: the view state the public opens on |
| `may_change` | Which filters and choices the public may move; all of the pinned version by default |
| `expires_at` | Optional |
| `password_hash` | Optional; never the password |
| `allow_export` | `false` by default |
| `limits` | Requests per minute for the link and per visitor [Default: 600 and 60] |
| `created`, `updated` | Who and when |
| `last_used_on` | The day of the last use, not the instant |
| `revoked_at` | When revoked |

- **CON-18.1.** The secret is 256 random bits from the randomness port. The address is shown
  once, when the link is created; afterwards nobody, the administrator included, can read it
  again. "Renew" gives a new address and stops the old one.
- **CON-18.2.** Reading storage is not enough to open a public dashboard or to learn a
  password: only hashes are kept. The password uses a slow hash made for passwords, with its
  own random salt.
- **CON-18.3.** An address that does not exist, has expired, was revoked, or whose dashboard
  is in the trash gives the same answer: "This link is not available". A wrong password is
  answered more slowly at each failure and stopped after 10 in 15 minutes [Default].
- **CON-18.4.** Revoking and expiry take effect on every server within 5 seconds [Default].
- **CON-18.5.** The public receives only the pinned version, after Delivery with the catalog
  of the public identity (2.6), and only the acts of CON-8.8 and CON-9.6. No draft, no
  history, no library, no search, no assistant.
- **CON-18.6.** Nothing is kept about a visitor: no address, no cookie beyond the one that
  remembers the password was given for that link, no count per visitor in storage. Use is
  recorded as a number per link per day.
- **CON-18.7.** Public pages ask search engines not to index them and send no referrer to
  other sites.
- **CON-18.8.** Moving the link to a newer version is an act of the administrator, after
  seeing it as the public will (2.6); the record keeps the version before and after.

## CON-19 `ceyx.person`

- **CON-19.1.** The minimum Ceyx keeps about a person (2.8), and what that person set for
  themselves. It is never used to decide a permission: roles and groups come from the token at
  each sign-in (2.1).

| Field | Detail |
|---|---|
| `id` | The issuer and the subject of the identity provider: stable, not the e-mail |
| `name`, `email` | Copied from the identity provider at each sign-in, to show who published or who has a draft open |
| `last_sign_in` | The day |
| `preferences` | Language, theme, density, the navigation layout chosen per dashboard (10.4), widths of the editor's side areas (10.8) |
| `favorites`, `recent` | Identifiers of items; `recent` keeps the last 50 [Default] |

- **CON-19.2.** A person reads and changes only their own `preferences`, `favorites` and
  `recent`. Others see of a person only the name, where the interface shows who did something
  on an item they may see.
- **CON-19.3.** Forgetting a person. The administrator can erase a person's record: name,
  e-mail, preferences, favorites, recents and personal views go. History and the activity log
  keep the stable identifier only, shown as "former member".
- **CON-19.4.** A favorite or a recent that points to something the person may no longer see
  is left out of what they receive, without saying why.

## Changes to what was approved before

- New contract `ceyx.person` (the list of 11.1 gains one: 23 contracts).
- New: the "reviewed" mark of an entry (CON-16.1) and tags.
- The address of a public link can be read only once (CON-18.1). Section 2.6 said the
  administrator has a list of links; the list stays, without the addresses.

## To verify

- The password hash function and its parameters: chapter "Technology" (an approved, audited
  library; never written in Ceyx).
- How search and "used in" stay fast without a database: chapter "Storage" (8.10).
