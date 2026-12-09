# 11.5 Service: capabilities, error, event, activity record

## CON-12 `ceyx.capabilities`

- **CON-12.1.** What this Ceyx can do for the identity that asks. The interface is built from
  it: the command palette, the list of panel types, the places of each type, the options of
  the editor. A program reads the same document to know what it may write. What is not in it
  cannot be done; what is in it works.
- **CON-12.2.** It depends on who asks. A reader does not receive the edit operations; the
  public receives only what a public link needs. It never reveals what exists for others.

| Field | Detail |
|---|---|
| `ceyx_version` | Semantic version of this Ceyx |
| `contracts` | Each `ceyx.*` contract: the versions supported and, for one about to stop, the date (CON-1.17) |
| `accipiter` | The Accipiter version and contract versions Ceyx found, and whether they are in its compatibility matrix |
| `role`, `may` | The role of the person and the actions it allows (section 2), as a closed list |
| `panel_types` | Each type: its places (what each accepts and how many), its options with their default and allowed values, its size classes, minimum and suggested size (10.2) |
| `operations` | The edit operations accepted (CON-5.2), each with its fields |
| `operators` | The filter operators and the field types each fits (CON-3.6) |
| `intent` | The purposes accepted and `rules_version` of the completion (CON-4.2) |
| `check` | `rules_version` and the list of rules with code, level and section (CON-6.7) |
| `design_defaults` | The sets available and the current one (CON-2.3) |
| `palettes`, `themes`, `typefaces` | What the design system and the administrator offer |
| `export_formats` | The formats this person may ask for |
| `limits` | Every limit of CON-1.13, and the limits of use of this person |
| `languages` | Languages of the interface; language and formats in use |
| `commands` | The commands of the palette for this person: code, the action or screen each opens, its shortcut |
| `host` | The pieces of other modules mounted for this person (11.7) |

- **CON-12.3.** The document has an identity (CON-1.5) and says until when it may be kept;
  the browser asks again when it changes (`ceyx.event`). It holds nothing of the model or of
  the business, no address of another system and no name of a person.
- **CON-12.4.** A test proves it true both ways: every panel type, option and operation it
  lists is accepted by the server, and nothing the server accepts is missing from it.

## CON-13 `ceyx.error`

- **CON-13.1.** Every failure is an error with a code of Ceyx's registry
  (`reference/error-codes.md`, generated). No error without a code, no free-text error. A
  check proves the code emits nothing outside the registry. A published code never changes
  meaning and is never reused.

| Field | Detail |
|---|---|
| `code` | `CYX_` and the area (`CYX_CON_…`, `CYX_EDIT_…`, `CYX_SIGN_…`) |
| `class` | One of the closed list of CON-13.3 |
| `source` | `ceyx`, `accipiter` or `menura` |
| `message` | Fixed English text of the code |
| `request_id` | Identifier of this request in Ceyx; with it an administrator finds the technical detail |
| `location` | Where in the document sent, as a JSON Pointer; for an edit, also the position of the operation |
| `accepted` | When known, the values that would have been accepted |
| `findings` | When one document has several problems, all of them, in a fixed order (CON-1.19) |
| `upstream` | When `source` is not `ceyx`: the original code, class and `request_id` of Accipiter, unchanged |
| `retry_after_seconds` | Only in the classes that ask to wait |

- **CON-13.2.** Nothing leaks. A message never holds a data value, a filter value, a name of
  the model the person may not see, a query, an address, a path or a token (PRI-15). The
  technical detail goes only to the log, tied to `request_id`.
- **CON-13.3.** Classes, each with one meaning for the interface (10.5): `invalid_document`,
  `not_signed_in`, `not_allowed`, `not_found`, `conflict` (someone saved first), `model_changed`
  (a broken reference), `limit` (too large, too many), `too_many_requests`, `timeout`,
  `cancelled`, `unavailable` (Accipiter or storage cannot be reached), `receipt_invalid`,
  `not_yet_available`, `internal`.
- **CON-13.4.** What does not exist and what belongs to someone else give the same answer,
  `not_found`, with the same body and the same timing class, for dashboards, views, links,
  library panels and exports.
- **CON-13.5.** Errors of Accipiter and Menura keep their own code in `upstream`; Ceyx never
  renames or groups them. Ceyx adds its class so the interface knows what to show.
- **CON-13.6.** The interface writes the words. For each code the browser has a text in each
  language of the interface and what the person can do next; the English `message` is for
  programs and logs. A test fails when a code has no text in a language.
- **CON-13.7.** An unexpected failure becomes `CYX_INTERNAL`, with `request_id` and no detail.
  The server does not stop because one request failed.
- **CON-13.8.** Every door gives the same code and class for the same failure.

## CON-14 `ceyx.event`

- **CON-14.1.** What the server tells without being asked, over one stream per open session
  (Server-Sent Events). An event says that something changed and names it; it never carries
  a result, a definition or a value. The receiver then asks for what it needs.

| Event | Says | The interface |
|---|---|---|
| `version_published` | A dashboard has a new published version | Shows "new version"; the reader changes when they choose (10.4) |
| `draft_changed` | The draft the person has open was changed by another session | Offers to bring the changes; an edit made meanwhile follows CON-5.6 |
| `draft_opened`, `draft_left` | Another author opened or left the same draft | Shows who is there (10.8) |
| `proposal_ready` | A program left a proposal on the draft | Shows the changes one by one |
| `data_published` | Accipiter has a newer publication than the open session | Marks panels "not current" and offers to update (10.5) |
| `export_ready`, `export_failed` | A long export finished | Offers the download or shows the error |
| `capabilities_changed` | Capabilities or permissions changed | Asks for them again |
| `session_ending` | The person's session is about to end | Offers to continue; unsaved work is not lost (10.8) |

- **CON-14.2.** Each event has `id`, `event`, `at` and the identifiers it concerns. A
  receiver that reconnects gives the last `id` it saw and receives what it missed, or
  `resync` when too much time passed; on `resync` it asks for the state again. No event is
  required for correctness: a receiver that hears nothing is still right after asking.
- **CON-14.3.** A person receives only events about what they may see. `draft_opened` names
  a person only to those who may edit that draft.
- **CON-14.4.** With several servers, an event born in one reaches the sessions held by the
  others through storage (8.9), within 5 seconds [Default].

## CON-15 `ceyx.activity_record`

- **CON-15.1.** One record for each act that changes something in Ceyx or opens data to
  someone: publish, restore, move, delete and recover; permissions; public links created,
  changed, used and removed; sign-in and sign-out; exports asked; imports; library panels
  changed; what a program did and through which door; acts of an administrator.

| Field | Detail |
|---|---|
| `record_id`, `at` | Identifier and instant, from the clock and randomness ports |
| `actor` | The person (the identity provider's stable identifier), or `public` with the link |
| `door`, `program` | `browser`, `program` or `mcp`; the name the program declared |
| `act` | One of the closed list of CON-15.1 |
| `object` | What it was done to: kind, `id` and version identity |
| `outcome` | `done`, `refused` (with the error code) or `failed` |
| `before`, `after` | For permissions and links: what changed, as data |
| `request_id` | To find the technical detail |
| `previous` | The identity of the record before it in the same chain |

- **CON-15.2.** It holds no business data: no result, no filter value, no name of a member.
  An export record says who exported which panel of which version and when, with the receipt
  identifiers, not what the data were.
- **CON-15.3.** Written once, never changed or deleted within its keeping time. Each record
  names the identity of the one before it, so a missing or altered record shows. A refused
  act is recorded like a done one.
- **CON-15.4.** An act is recorded before its effect is answered: if the record cannot be
  written, the act is not done.
- **CON-15.5.** Reading. An administrator reads and filters by person, object, act and time;
  a person reads their own records. Keeping time is set by the administrator, 400 days
  [Default]; older records are removed as whole chains, and the removal is itself recorded.
- **CON-15.6.** Accipiter keeps its own audit log of every query and every piece of data
  delivered; Ceyx's activity log does not repeat it. The two are joined by the receipt
  identifier and by the person.

## Verification

- Accipiter's errors (ERR-1, read 2026-12-09) have a single registry, fixed English messages
  without data, and one class per code; Ceyx follows the same form so that a person or a
  program meets one way of reporting errors in the whole platform.
