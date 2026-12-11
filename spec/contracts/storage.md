# 11.11 Storage: the step

The bytes of one step of a sequence (STO-3.2). How steps are named, written and decided is
STO-3; this file fixes what a step holds, so that every server, every version and every command
reads the same bytes the same way.

## CON-37 `ceyx.step`

- **CON-37.1.** A step is a `ceyx.step` document in the canonical form of CON-1.5. The object
  of the step (STO-3.5) holds exactly those bytes; in a sealed sequence (STO-7.6) it holds those
  bytes sealed. Nothing else is written in a step object.
- **CON-37.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.step` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `sequence` | text(489) | Yes | The name of the sequence: the name of the step's object without its last two segments (STO-3.5). It has the form of an object name (STO-4.11); 489 is 512 less the 23 characters of `/<block>/<number>` |
| `number` | integer 1..999999999999 | Yes | The number of the step. The first step of a sequence is 1 |
| `kind` | enum | Yes | `state` (the body is the whole state of the sequence, STO-3.10), `change` (the body is one change, only in the sequences STO-3.10 lists) or `void` (STO-3.11) |
| `write_id` | uuid | Yes | New for each act, from the clock and randomness ports (STO-3.7, STO-3.8) |
| `server` | uuid | Yes | The feed identity of the server or command that wrote the step (STO-5.1, STO-11.12) |
| `at` | instant | Yes | The instant of the write, from the clock port |
| `body` | object | No | Present exactly when `kind` is `state` or `change`: a document of a contract of "Contracts Ceyx owns" (CON-1.21) whose column "Stored" is not "No", with its own `contract` and `contract_version`. The step reader checks only that it is an object with those two fields; the owner of the sequence reads it with that contract's reader (CON-1.2) |
| `settles` | object | No | Present exactly when `kind` is `void`: `sequence` (text(489)) and `number` (integer 1..999999999999), both required, naming the step the void step settles: the step an announcement promised (STO-5.8) or a step of a name claim (STO-3.12) |
| `record_id` | text(64) | No | The `record_id` of the activity record of the act (STO-3.15, CON-15.4) |
| `claim` | object | No | `sequence` (text(489)) and `number` (integer 1..999999999999), both required: the step of the name claim this step commits (STO-3.12) |
| `checksum` | identity | Yes | `sha256:` and the SHA-256 of the canonical bytes (CON-1.5) of the same document without `checksum` (STO-3.7) |

- **CON-37.3.** Reading a step. Its bytes are read strictly (CON-1.2), its `body` only as
  CON-37.2 says. A step is damaged, `CYX_STO_CORRUPT`, when any of these holds: it fails strict
  reading or a limit of CON-37.6; its `checksum` differs from the one computed from its bytes;
  its `sequence` and `number` differ from the name of its object; `body` or `settles` is present
  or absent against its `kind`. A damaged step is never used and never skipped (STO-3.7): the
  reader of the sequence stops there.
- **CON-37.4.** Writing a step. The writer fills every field but `checksum`, computes the
  canonical bytes, then `checksum` from them, and writes the canonical bytes of the whole
  document. The bytes it sends again after an unclear create (STO-3.8) are the same bytes.
- **CON-37.5.** The test kit of `ceyx.step` (CON-1.16) gives `CYX_STO_CORRUPT` for every
  invalid step, with the place of the first finding of strict reading.
- **CON-37.6.** Limits (constants): a step is at most 5 MB before it is sealed, which holds an
  edit of CON-5.20 with its fields; depth 32; the texts as CON-37.2 gives them.

## Errors

None of its own: a damaged step is `CYX_STO_CORRUPT` (STO-3.7).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The examples of `contracts/examples/ceyx.step` | Read; the checksum agrees; written again to the same bytes | CON-37.2, CON-37.3, CON-1.18 |
| 2 | An example with one byte of `at` changed | `CYX_STO_CORRUPT` (checksum) | CON-37.3 |
| 3 | A step whose `number` is 7, read from the object `…/000000000/000000000008` | `CYX_STO_CORRUPT` | CON-37.3 |
| 4 | `kind` `void` with a `body`; `kind` `state` without one; `kind` `state` with `settles` | `CYX_STO_CORRUPT`, each | CON-37.3 |
| 5 | A field the table does not name, at the root | `CYX_STO_CORRUPT` | CON-37.3 |
| 6 | A step of 5 000 001 bytes | `CYX_STO_CORRUPT`, read no further | CON-37.6 |
| 7 | A body with an unknown field of its own | Read by the step reader; refused by the reader of the body's contract | CON-37.2 |
| 8 | A step written, then written again after an unclear create | The same bytes both times | CON-37.4 |
