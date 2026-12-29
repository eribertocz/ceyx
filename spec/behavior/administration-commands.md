# 19. Administration and operation (continued): commands

The commands of the server executable: what each does, the arguments it reads and the lines it
prints. The rest of the chapter is in [`administration.md`](administration.md).

## ADM-7 Commands

- **ADM-7.1.** These are the commands of the server executable, each from the version named:

| Command | Does | Writes | From |
|---|---|---|---|
| `ceyx serve` | Runs the server | Yes | 0.2.0 |
| `ceyx check` | ADM-2.3 | No | 0.1.0 |
| `ceyx schema` | Prints the schema of the configuration and of every contract of this version | No | 0.1.0 |
| `ceyx storage check` | STO-11.1; with `--repair`, removes what it listed | Only with `--repair` | 0.1.0 |
| `ceyx storage clean` | One cleaning turn (STO-9.9) | Yes | 0.3.0 |
| `ceyx storage rollback` | Takes the store back to the layout before the last change (STO-11.8) | Yes | 0.1.0 |
| `ceyx backup` | Writes one archive of what Ceyx stores (STO-11.4) | No | 0.1.0 |
| `ceyx restore` | Verifies an archive and restores it into an empty store (STO-11.10) | Yes | 0.1.0 |
| `ceyx activity verify` | Verifies the chains and the digests of the activity log for a range of days (CON-15.12) | No | 0.3.0 |
| `ceyx install` | Installs a resource or a starter pack from a file (ADM-3.2, MAP) | Yes | 0.14.0 |

- **ADM-7.2.** Each command prints one line per step and the detail only of what fails. It ends
  with exit code 0 when everything passed, 1 when a check or a step failed, and 2 when it
  could not run (configuration, arguments). It never prints a secret (ADM-6.3).
- **ADM-7.3.** A command acts as the `operator`: whoever can run the executable with the
  configuration and its secrets. It needs no session. Every command that writes records its
  acts in the activity log with the actor `operator` (CON-15) and writes to storage as
  STO-11.12 says. A command that changes who can see something does not exist: grants, links
  and people are managed only in the Administration screen.
- **ADM-7.4.** `ceyx storage rollback`, `ceyx restore` and `ceyx storage check --repair` show
  what they will do and act only with `--confirm`.
- **ADM-7.5.** **Arguments.** A command is written as in ADM-7.1, then its options in any
  order. An option is `--<name>`, alone or followed by its value as the next argument. The
  options are:

| Option | Value | Commands |
|---|---|---|
| `--config` | The path of the configuration | Every command but `schema`; without it, the environment variable `CEYX_CONFIG` (CFG-1.1) |
| `--print` | — | `check` (CFG-1.6) |
| `--repair` | — | `storage check` (STO-11.1) |
| `--confirm` | — | `storage rollback`, `restore`, and `storage check` with `--repair` (ADM-7.4) |
| `--archive` | The path of the archive | `backup` and `restore`, required (STO-11.4, STO-11.10) |
| `--from`, `--to` | A day, `YYYY-MM-DD` (UTC) | `activity verify` (ADM-7.15), each optional |

  These are refused with `CYX_ADM_ARGUMENTS_INVALID`, and the command does not run: no
  command; a command not in ADM-7.1, or from a later version; an option not in this table, or
  of another command; an option written twice; a value missing; a required option missing;
  `--confirm` on `storage check` without `--repair`; a day that is not a date of the calendar, or
  `--to` before `--from`; neither `--config` nor `CEYX_CONFIG`.
  `--config` wins over `CEYX_CONFIG`. The arguments are read as Unicode; one that is not is
  refused the same way.
- **ADM-7.6.** **Lines.** Every line goes to standard output, in English with ASCII characters
  only, and ends with one line feed. A command runs its steps in their order, each one that can
  run:
  - a step that passes prints `ok <step>`;
  - a step that fails prints one line per problem: `FAIL <step> <code>`, then, when the problem
    has a place, a space and the place (the JSON Pointer of the key for the configuration and
    its secrets, CFG-1.2, followed by its file and line, CFG-1.10; the object name for storage), then, when it gives what is accepted,
    ` accepted` and each accepted text after one space. The problems of one step are printed
    in the order of their places, compared byte by byte, then of their codes;
  - a step that needs a step that failed prints `skip <step>`;
  - a step that does not apply to the configuration prints nothing; when the step
    `configuration` failed, every later step prints `skip`.

  The last line is `passed` (exit code 0) or `failed` (exit code 1). A command that cannot run
  prints `FAIL arguments CYX_ADM_ARGUMENTS_INVALID`, or, for a command other than `check`, the
  lines of its steps `configuration` and `secrets` that failed, then the last line `not run`
  (exit code 2). A line never holds a value of the configuration, a secret, the content of an
  object or text the platform wrote (ADM-6.3): the same inputs print the same bytes on every
  platform (ENG-4.1). When standard output cannot be written, the command stops at once and
  ends with exit code 2.
- **ADM-7.7.** **`ceyx schema`** prints one JSON document in canonical form (CON-1.5), then one
  line feed: an object whose members are named after the files of the schemas of this version
  (`ceyx.config.schema.json`, `common.schema.json`, and `<contract>.schema.json` for each
  schema of `contracts/schemas/` in this version), each holding that schema, so the references between them keep their
  meaning. `ceyx.config.schema.json` is built from the registry of keys (CFG-1.1) as ADM-7.8
  says. It takes no option and reads no configuration; it ends with exit code 0.
- **ADM-7.8.** **The schema of the configuration.** It is the object with `$schema`
  `https://json-schema.org/draft/2020-12/schema`, `$id`
  `https://ceyx.invalid/contracts/ceyx.config.schema.json`, `title` `ceyx.config (CFG)`,
  `type` `object`, `additionalProperties` false, `required` the tables the registry requires
  (`storage` in 0.1.0, CFG-1.8) and `properties` one member per table. A table is an object
  with `additionalProperties` false, `properties` one member per key, and `required` the keys
  that CFG-1.3 makes required, left out when there is none. A key is the schema of its type
  below, with `default` when its default is a constant. The rules over several keys (CFG-1.8)
  are not in the schema: the schema helps whoever writes the file, and Ceyx checks the file
  by its registry.

| Type | Schema |
|---|---|
| boolean | `{"type":"boolean"}` |
| version | `{"type":"string","maxLength":40,"pattern":"^(0\|[1-9][0-9]*)\\.(0\|[1-9][0-9]*)\\.(0\|[1-9][0-9]*)$"}` |
| integer | `{"type":"integer","minimum":<least>,"maximum":<most>}` |
| text | `{"type":"string","minLength":<least>,"maxLength":<most>}` |
| duration | `{"type":"string","pattern":"^(0\|[1-9][0-9]*)(ms\|s\|m\|h\|d)$"}` |
| size | `{"type":"string","pattern":"^(0\|[1-9][0-9]*)(KiB\|MiB\|GiB)$"}` |
| choice | `{"enum":[<the words in their order>]}` |
| list | `{"type":"array","maxItems":<most>,"items":<the schema of the item>}` |
| secret | `{"type":"object","additionalProperties":false,"minProperties":1,"maxProperties":1,"properties":{"env":{"type":"string","pattern":"^[A-Z_][A-Z0-9_]*$"},"file":{"type":"string","minLength":1}}}` |
| path | `{"type":"string","minLength":1}` |
| address, https address | `{"type":"string","pattern":"^https?://"}`, `{"type":"string","pattern":"^https://"}` |
| destination | `{"type":"string","pattern":"^https://"}`; for `observability.logs`, `{"anyOf":[{"const":"stdout"},{"type":"string","pattern":"^https://"}]}` |
| credentials | `{"anyOf":[{"enum":["environment","web_identity","instance"]},{"type":"object","additionalProperties":false,"required":["file"],"properties":{"file":{"type":"string","minLength":1}}}]}` |
| bucket, region | `{"type":"string","pattern":"^[a-z0-9.-]{1,63}$"}` |
| prefix | `{"type":"string","maxLength":256}` |
| IP address | `{"type":"string"}` |
| path or secret | `{"anyOf":[<the schema of a path>,<the schema of a secret>]}` |
| secret or list of secrets | `{"anyOf":[<the schema of a secret>,<the schema of the list>]}` |
| roles by group | `{"type":"object","maxProperties":1000,"propertyNames":{"minLength":1,"maxLength":256},"additionalProperties":{"enum":["administrator","author","reader"]}}` |
| issuer entry | An object with `additionalProperties` false, `required` and the schema of each key of REL-3.4, with its default |

- **ADM-7.9.** **The steps of `ceyx storage check`**, in this order: `configuration`, `secrets`,
  `storage.folder` (a local folder only, opened without the lock, STO-4.3),
  `storage.credentials` (object storage only: the credentials obtained, STO-4.19),
  `storage.contents` and `storage.sequences` (STO-11.13), then, with `--repair`,
  `storage.repair` (STO-11.14). Each needs the steps before it, except that what
  `storage.contents` lists does not stop `storage.sequences`, nor what both list stop
  `storage.repair`: only a failure to read the store (`CYX_STO_UNAVAILABLE`, one line, no
  place) makes the later steps `skip`. A content object that does not
  match is `FAIL storage.contents CYX_STO_CORRUPT <name>`; each step a restore would drop is
  `FAIL storage.sequences CYX_STO_CORRUPT <name of the step>`. With `--repair` and without
  `--confirm`, `storage.repair` prints `skip storage.repair` and deletes nothing (ADM-7.4).
  With `--confirm`, it prints `ok storage.repair` once every delete succeeded, or
  `FAIL storage.repair <code>` with the name of the object when one has (STO-11.14). The last line
  is `passed` only when nothing was listed: after a repair, it is `failed`, and a second run
  shows `passed`.

- **ADM-7.10.** **The steps of `ceyx storage rollback`**, in this order: `configuration`,
  `secrets`, `storage.folder` or `storage.credentials` (as ADM-7.9), `storage.layout`
  (STO-11.15), then `storage.rollback`. In this version `storage.rollback` always prints
  `FAIL storage.rollback CYX_STO_ROLLBACK_REFUSED` (STO-11.15) and writes nothing, with or
  without `--confirm`.

- **ADM-7.11.** **The steps of `ceyx backup`**, in this order: `configuration`, `secrets`,
  `storage.folder` or `storage.credentials` (as ADM-7.9), `storage.layout` (STO-11.15), then
  `backup.write` (STO-11.17): `ok backup.write`, or `FAIL backup.write <code>`, with the object
  name when the failure has one.
- **ADM-7.12.** **The steps of `ceyx restore`**, in this order: `configuration`, `secrets`,
  `archive.read` (STO-11.18: `ok`, or `FAIL archive.read CYX_STO_ARCHIVE_INVALID` with the name
  of the entry when the failure has one), `storage.folder` or `storage.credentials`,
  `storage.empty` (`ok`, or `FAIL storage.empty CYX_STO_NOT_EMPTY`), then `restore.write`.
  Without `--confirm`, `restore.write` prints `skip restore.write` and nothing is written
  (ADM-7.4); with it, `ok restore.write` or `FAIL restore.write <code>` with the object name.
- **ADM-7.13.** **The steps of `ceyx serve`**, in this order: the steps of `ceyx check`
  (ADM-2.3) with their needs, but `accipiter.ready`, since a server starts with Accipiter down
  (ADM-4.3); then `brand.store`, `server.register` and `server.listen`, each
  needing every step before it. In `serve`, `storage.folder` also takes the lock of STO-4.3: a
  folder in use prints `FAIL storage.folder CYX_STO_FOLDER_IN_USE`. `brand.store` applies only
  with the table `brand`: it writes as content (STO-2.1) the files `brand` read, written again as
  ADM-10.2 says, and names them in the resources sequence (STO-2.3, CON-47); a file whose content
  name is already in the last step is not written again, and a step is created only when the
  list it would hold differs from the last step's. The server draws its feed identity (STO-5.1)
  before `brand.store`, which writes its steps with it; `server.register` creates the step of
  that same identity in the registry (STO-5.9), and a start that stops before it registers none. `server.listen` opens the address of the configuration. After `ok server.listen`
  the server serves and prints nothing more until it stops; the index is loaded after that, and
  the server reports not ready until it is (ADM-6.1, STO-5.16). A step that fails ends the start
  as ADM-7.6 says: `failed` and exit code 1, or `not run` and exit code 2 when `configuration` or
  `secrets` failed.
- **ADM-7.14.** **Stopping `ceyx serve`.** The signal to stop (ADM-8.6) is `SIGTERM` or `SIGINT`,
  and on Windows Ctrl-C or Ctrl-Break. Once ADM-8.6 is done the server prints `passed` and ends
  with exit code 0. A second signal while it stops changes nothing.

- **ADM-7.15.** **The steps of `ceyx activity verify`**, in this order: `configuration`,
  `secrets`, `storage.folder` or `storage.credentials` (as ADM-7.9), `storage.layout`
  (STO-11.15), then `activity.days`, `activity.chains` and `activity.signatures`, each needing
  the steps before it. The range is from `--from` (absent: the first day with a digest) to
  `--to` (absent: the last closed day), both included; a day not closed yet is left out.
  - `activity.days`: each day of the range has its step in the digests sequence (STO-8.4), and
    the digests form one chain by `previous`. Each day that does not, `FAIL activity.days
    CYX_ACT_CHAIN_BROKEN <the name of the step expected>`.
  - `activity.chains`: each chain the digest of its day lists is whole (CON-15.11): its records
    follow by `previous` from `chain_opened`, its `chain_closed` has the head identity and the
    `count` of the digest, and nothing is written after it (STO-8.6). A day past `keep.activity`,
    whose records cleaning removes or has removed (STO-8.5), is verified by its digest alone,
    whatever objects of it are still there (CON-15.12). Each chain that is not, `FAIL
    activity.chains CYX_ACT_CHAIN_BROKEN <the name of its first object that does not
    follow>`.
  - `activity.signatures`: the JWS of each digest verifies with the key of its `kid` among the
    keys of `keys.signing` (CON-15.12, SGN-11). Each that does not, `FAIL activity.signatures
    CYX_ACT_CHAIN_BROKEN <the name of its step>`.

  It writes nothing and records nothing. The last line is `passed` only when nothing failed.
- **ADM-7.16.** **The steps of `ceyx storage clean`**, in this order: `configuration`,
  `secrets`, `storage.folder` or `storage.credentials` (as ADM-7.9), `storage.layout`, then
  `clean.turn`, `clean.condemn` and `clean.delete`, each needing the steps before it.
  `clean.turn` takes the turn of the cleaning work (STO-7.4) by creating the next step of its
  sequence, even when the turn is not yet due: another writer first is `FAIL clean.turn
  CYX_STO_CONFLICT`. While `storage.removal_wait` has not passed since a condemning step, the
  next step would be a deletion STO-9.7 does not allow yet: no step is created, nothing is
  deleted and the three steps are `ok`. A turn is one phase (CON-53.4), and the step of the
  other phase is `ok`. `clean.condemn` and `clean.delete` are the two phases of STO-9.3 for what
  STO-9.10 removes: `ok`, or `FAIL <step> <code>` with the name of the object. It runs with the
  cleaning set to `server` or to `command` (STO-9.9), and records what a cleaning turn
  of a server records, `records_removed` (CON-15.5), with the actor `operator` and the door
  `command`. An item removed from the trash bin has no record of its own: its `delete` has it.
- **ADM-7.17.** **`ceyx storage check` in 0.3.0** reads the sequences and the content of 0.3.0
  as STO-11.13 lists them; its steps and lines are those of ADM-7.9. The activity log is
  verified by `ceyx activity verify`, not by it.
- **ADM-7.18.** **Before an upgrade** (ADM-4.4). The step `storage.layout` of `ceyx check`
  prints `ok storage.layout` when the store has no layout step yet or names the layout this
  version writes, and `ok storage.layout changes <layout of the store> <layout of this
  version>` when the store names an older one, which this version would write at its start; it
  is the one line of ADM-7.6 that carries more after `ok`. 0.3.0 writes layout 1, so on a store
  of 0.1.0 or 0.2.0 it prints `ok storage.layout`.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_ADM_ARGUMENTS_INVALID` | The arguments of a command are not those of ADM-7.5 | `invalid_document` | The arguments of the command are not valid. | ADM-7.5 |

`CYX_ADM_CONFIG_INVALID` and `CYX_ADM_SECRET_UNREADABLE` are in ADM-2.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Each command, passing and failing | One line per step; exit codes 0, 1 and 2 | ADM-7.1, ADM-7.2 |
| 2 | `ceyx install` of a base map | Activity record with actor `operator` | ADM-7.3 |
| 3 | `ceyx restore` without `--confirm` | Shows what it would do; writes nothing | ADM-7.4 |
| 4 | `ceyx check` with `storage.endpoint`, `storage.bucket` and `storage.region = "EU West"` | `FAIL configuration CYX_ADM_CONFIG_INVALID /storage/region accepted 1 63`, then `skip secrets`, `skip storage.folder`, `skip storage.proof`, `skip storage.clock`, `skip storage.layout`, then `failed`; exit code 1 | ADM-2.3, ADM-7.6 |
| 5 | `ceyx check` on a valid local folder | `ok configuration`, `ok secrets`, `ok storage.folder`, `ok storage.proof`, `ok storage.layout`, `passed`; no line `storage.clock`; exit code 0 | ADM-2.3, ADM-7.6 |
| 6 | `ceyx`; `ceyx serve --print`; `ceyx check --config a --config b`; `ceyx storage check --confirm`; `ceyx activity verify` in 0.1.0; no `--config` and no `CEYX_CONFIG` | Each: `FAIL arguments CYX_ADM_ARGUMENTS_INVALID`, `not run`; exit code 2; nothing read or written | ADM-7.5, ADM-7.6 |
| 7 | `--config a` with `CEYX_CONFIG=b` | The file `a` is read | ADM-7.5 |
| 8 | `ceyx storage check` with a configuration missing `storage` | `FAIL configuration CYX_ADM_CONFIG_INVALID /storage accepted folder endpoint` (CFG-1.8), `not run`; exit code 2 | ADM-7.6 |
| 9 | `ceyx schema`, twice, on each platform | The same bytes; every schema of `contracts/schemas/` and `ceyx.config.schema.json`; the documents of the examples pass against them; exit code 0 | ADM-7.7 |
| 10 | A registry of one table with a key of each type, one with a constant default and one required | `ceyx.config.schema.json` is exactly the schema of ADM-7.8, byte for byte in canonical form | ADM-7.8 |
| 11 | `ceyx storage check` on the store of storage test case 29 | `ok configuration`, `ok secrets`, `ok storage.folder`, `FAIL storage.contents CYX_STO_CORRUPT content/…`, then one `FAIL storage.sequences CYX_STO_CORRUPT` per listed step, in the order of their names, `failed`; exit code 1 | ADM-7.9 |
| 12 | The same with `--repair`; then with `--repair --confirm` | Then `skip storage.repair`, nothing deleted; then `ok storage.repair`, `failed`; a third run `passed` | ADM-7.9, ADM-7.4 |
| 13 | `ceyx storage rollback --confirm` on a store of layout 1 | `ok` for each step before, `FAIL storage.rollback CYX_STO_ROLLBACK_REFUSED`, `failed`; exit code 1; nothing written | ADM-7.10 |
| 14 | `ceyx backup --archive a.zip` on a valid local folder | `ok` for `configuration`, `secrets`, `storage.folder`, `storage.layout`, `backup.write`, then `passed`; exit code 0 | ADM-7.11 |
| 15 | `ceyx restore --archive a.zip` without `--confirm`; with it into an empty folder; with it into the same folder again | `ok` up to `storage.empty`, `skip restore.write`, `failed`; then `ok restore.write`, `passed`; then `FAIL storage.empty CYX_STO_NOT_EMPTY`, `skip restore.write`, `failed` | ADM-7.12, ADM-7.4 |
| 16 | `ceyx serve` on a valid local folder with a `brand` table | `ok` for `configuration`, `secrets`, `storage.folder`, `storage.proof`, `storage.layout`, `identity.discovery`, `brand`, `brand.store`, `server.register`, `server.listen`, then nothing while it serves; not ready until the index is loaded | ADM-7.13 |
| 17 | A second `ceyx serve` on the same folder | `FAIL storage.folder CYX_STO_FOLDER_IN_USE`, `skip` for every later step but `identity.discovery` and `brand`, then `failed`; exit code 1 | ADM-7.13, STO-4.3 |
| 18 | Two starts with the same logo | The second writes no object for it | ADM-7.13 |
| 19 | `SIGTERM` to a serving server; `SIGINT`; Ctrl-C on Windows | "Not ready", ADM-8.6 done, then `passed`; exit code 0 | ADM-7.14, ADM-8.6 |
| 20 | `ceyx activity verify` on a whole log of 3 days | `ok` for every step, `passed`; exit code 0; nothing written | ADM-7.15 |
| 21 | The same with the last 3 records of a chain deleted | `FAIL activity.chains CYX_ACT_CHAIN_BROKEN` with the name of the object, `failed`; exit code 1 | ADM-7.15, CON-15.11 |
| 22 | A digest of the range removed; a digest whose signature does not verify | `FAIL activity.days …` with the name of the step expected; `FAIL activity.signatures …` with the name of its step | ADM-7.15 |
| 23 | `--from 2026-02-30`; `--from 2026-12-10 --to 2026-12-01` | `FAIL arguments CYX_ADM_ARGUMENTS_INVALID`, `not run`; exit code 2 | ADM-7.5 |
| 24 | `ceyx storage clean` twice, 24 hours apart, with an entry past its time in the trash bin | The first condemns it; the second deletes it; both `passed`; a run in between creates no step and prints `ok` for the three | ADM-7.16, STO-9.10 |
| 25 | `ceyx storage clean` while a server takes the same turn | `FAIL clean.turn CYX_STO_CONFLICT`, `skip clean.condemn`, `skip clean.delete`, `failed`; exit code 1 | ADM-7.16 |
| 26 | `ceyx check` of 0.3.0 on a store of 0.2.0; a test build that writes layout 2 on the same store | `ok storage.layout`; `ok storage.layout changes 1 2` | ADM-7.18 |
