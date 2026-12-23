# 19. Administration and operation (continued): two versions at once

How servers of two versions serve one installation during an upgrade, how the browser learns
of it, and the checks that prove it. The rest of the chapter is in
[`administration.md`](administration.md); the storage side is STO-11.7.

## ADM-11 Two versions at once

- **ADM-11.1.** **A hashed file of another version.** `GET /assets/{file}` of a file the server
  does not build itself is looked up in the `ceyx.bundle_files` of every version of the last
  step of `bundles` (CON-59, CON-60), read from storage when the server starts and again when a
  round of the feeds shows a new step of `bundles` (STO-5). Found, the file is read from storage
  once, kept in memory while its version is in `bundles`, and served with the headers of
  ADM-8.7 and the compression stored with it. Not found, the answer is
  `CYX_HTTP_ROUTE_NOT_FOUND`, as for a file of no version. The entry document is always the one
  of the server's own version.
- **ADM-11.2.** **The reload offer.** Every answer of `/api` and the entry document carry
  `Ceyx-Version`, the version of the server that answered (`MAJOR.MINOR.PATCH`), also when they
  fail; nothing but this offer depends on it. The browser application knows its own version,
  built in. When an answer carries a `Ceyx-Version` other than its own, older or newer, it
  shows once the Notice (DSG-10.3) `reload.offer`, warning, with the Button `reload.action`
  (icon `refresh-cw`), which reloads the page at the same address. The notice is never shown
  again while the page is open, unless an answer carries a third version. The application never
  reloads by itself, except in screen mode (NAV-3.29), and it goes on working with the version
  it has, since every server reads the older contracts (CON-1.4) and serves the files of both
  versions (ADM-11.1).
- **ADM-11.3.** **The configuration during an upgrade.** A server of the older version refuses
  the keys the newer one adds (CFG-1.2), so for the time of an upgrade the operator keeps two
  files: the older servers go on with the file they have, and each newer server starts with the
  file of the new version, after `ceyx check` of the new executable has passed on it. The order
  is: check the new file; start the newer servers one by one, each ready before the next
  (ADM-6.1); then stop the older ones one by one. Meanwhile
  Health lists each server alive with its version (one of 0.2.0 writes no sign of life, so
  against it Health lists the newer ones alone; `ceyx storage clean` and
  `ceyx storage check --repair` cannot see it either, and the installation guide says to run
  them only after the last server of 0.2.0 stopped), and a difference of configuration between
  servers of two versions is shown as CFG-1.5 says, never as a fault; a difference between two
  servers of one version is a fault (ADM-2.4). The installation guide gives these steps
  (ADM-9).
- **ADM-11.4.** **The check `upgrade`** (TST-2.5 kind 16) builds the last release, from its tag,
  and the version under test, on the same store of TST-3.3. It starts the last release and
  writes, through its own routes, every kind of item it has; starts the version under test
  beside it; and passes only when: every item written by one is read by the other; an act on
  each is seen by the other within the time of STO-12.8; each document is written in the oldest
  version both read (STO-11.7); the browser application of each, against the server of the
  other, receives its hashed files and the reload offer (ADM-11.1, ADM-11.2); the last release
  stops in order and the version under test goes on alone; `ceyx check` shows the layout line
  of ADM-4.4; and `ceyx storage check` passes. In 0.3.0 the last release is 0.2.0,
  which stores no browser files, sends no `Ceyx-Version` and offers no reload: against it, that
  part proves only that the version under test stores its files (ADM-11.1) and sends
  `Ceyx-Version`. From 0.4.0 it holds whole.
- **ADM-11.5.** **The comparison of the contracts** (CON-1.15) is a step of the check
  `contracts`: each schema of `contracts/schemas/` is compared with the file of the same name at
  the tag of the last release. A schema new in this version has nothing to compare with. A
  change that would refuse a document the older schema accepted, or give it another meaning (a
  field removed or made required, a value removed from an enum, a narrower bound, a changed
  type), fails unless the major version of that contract rose, and the failure names the
  schema and the JSON Pointer of the change.

## The texts of the reload offer

In the subset of ICU MessageFormat of ENG-3.17.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `reload.offer` | A new version of Ceyx is available. Reload the page to use it. | Hay una nueva versión de Ceyx. Vuelva a cargar la página para usarla. | ADM-11.2 |
| `reload.action` | Reload | Volver a cargar | ADM-11.2 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | `GET /assets/<a file of 0.2.0>` to a server of 0.3.0 while 0.2.0 is in `bundles`; after it left | The file, with the headers of ADM-8.7; then `CYX_HTTP_ROUTE_NOT_FOUND` | ADM-11.1 |
| 2 | A page of 0.2.0 receives an answer with `Ceyx-Version: 0.3.0`, twice | One warning notice "A new version of Ceyx is available…"; "Reload" reloads the same address; no reload by itself | ADM-11.2 |
| 3 | A server of 0.2.0 and one of 0.3.0 with the file of 0.3.0, which adds keys | Both serve; Health lists the one of 0.3.0 and no fault. From 0.4.0 against 0.3.0, Health lists both versions, and the difference without a fault | ADM-11.3, CFG-1.5 |
| 4 | A schema of the version under test with a value removed from an enum, without a new major version | The check `contracts` fails, naming the schema and the pointer | ADM-11.5, CON-1.15 |
