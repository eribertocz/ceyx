# 11.1 Rules and list

What a contract of Ceyx is, the rules every contract obeys, the list of the contracts Ceyx owns
and of the ones it consumes. The contracts themselves are in 11.2 to 11.10.

## CON-1 What a contract is

- **CON-1.1.** A contract is a JSON document with a fixed form. It carries `contract` (its
  name) and `contract_version` (semantic version). Each contract has a JSON Schema and at least
  one valid example, published with every release of Ceyx. The schema is the authority: the
  field tables of this chapter are compared with it by a test (CON-1.11). The schemas are
  written from these tables by the first issues of 0.1.0 (CON-1.23, FLU-15.2); until a schema
  exists, its table is the authority. Two contracts of the list are not documents and have no schema in
  `contracts/schemas/`: `ceyx.reference` is a text inside other documents, checked by its own
  function (CON-25.6), and `ceyx.design_tokens` is a file of the Design Tokens Format Module,
  checked by its own test (CON-23.4). Neither carries `contract` or `contract_version`.
- **CON-1.2.** Strict reading. A document that is not JSON, or has an unknown `contract`
  (`CYX_CON_UNKNOWN_CONTRACT`), an unsupported `contract_version`
  (`CYX_CON_VERSION_UNSUPPORTED`), a field the schema does not name (`CYX_CON_UNKNOWN_FIELD`), a
  required field missing (`CYX_CON_FIELD_MISSING`) or a value of the wrong type or outside a
  closed list (`CYX_CON_VALUE_INVALID`) is rejected with a `ceyx.error` that says where
  (CON-1.19). Nothing is ignored silently: this is what makes the parity test (PRI-24) mean
  something. Reading stops at the first of these, each the only finding: a size over its limit,
  a body that is not JSON, a depth over its limit, a root that is not an object
  (`CYX_CON_VALUE_INVALID` at `""`). Otherwise every finding is collected. `contract` absent or
  not a string is `CYX_CON_UNKNOWN_CONTRACT`; `contract_version` absent or not a string is
  `CYX_CON_VERSION_UNSUPPORTED`; neither is given where the same field already has a finding
  (`null`, for example).
- **CON-1.3.** Versions. Within one major version only optional fields are added. Until Ceyx
  1.0.0 a contract MAY change in any minor version of Ceyx, and only the current form is read
  (RDM-8.14); at 1.0.0 all are frozen.
- **CON-1.4.** Stored documents are never rewritten (8.9). A stored document of an older
  version is brought to the current one when it is read, by a pure function with one test case
  per version step; the stored bytes stay as they were.
- **CON-1.5.** One canonical form. A stored document is written in the JSON Canonicalization
  Scheme (RFC 8785); its identity is `sha256:` followed by the 64 lowercase hexadecimal digits
  of the SHA-256 of those bytes. The same content always gives the same bytes and the same
  identity, on every platform (CON-1.9 removes the cases where implementations of RFC 8785
  differ).
- **CON-1.6.** Identifiers inside a document (panel, filter, tab, tab group, choice, view, note,
  image) are stable: they do not change when the item is renamed or moved, and other documents
  and addresses refer to them. An identifier has 2 to 64 characters of `a` to `z`, `0` to `9`
  and `_`, and starts with a letter (`CYX_CON_ID_INVALID`). Ceyx creates them through its
  randomness port; a program MAY give its own. An identifier repeated inside one document,
  whatever the kinds of the two items, is rejected (`CYX_CON_ID_REPEATED`).
- **CON-1.7.** Text is text. Every string an author or a program writes is shown as text and
  never executed or read as markup (PRI-16). A contract has no field for code, HTML, SQL, a
  formula or Markdown: formatted text has only the structured form of CON-3.11, and the server
  accepts no other.
- **CON-1.8.** No business data. A contract owned by Ceyx never stores a result value; the
  only ones that carry values are `ceyx.panel_result` and the export stream, which pass and
  are not stored (8.1).
- **CON-1.9.** Numbers. Numbers that are data travel as decimal strings, never as binary
  floating point (PRI-2); numbers that are layout (columns, rows, pixels, counts, seconds) are
  integers. A contract holds no JSON number that is not an integer and no integer outside
  −(2^53 − 1) to 2^53 − 1 (`CYX_CON_NUMBER_INVALID`); `-0` is refused as well, as it has no
  form of its own in RFC 8785; property names are ASCII. The schema check
  of CI proves both for every schema, so the Rust and the TypeScript writers of the canonical
  form (CON-1.5) cannot differ. The values of Accipiter of CON-1.27 are the only exception.
- **CON-1.10.** The same contracts serve the browser, the program door and, when it exists,
  the MCP door: no door has a private form.
- **CON-1.11.** One source. The JSON Schema (draft 2020-12) of each contract is written once,
  in `contracts/schemas/<contract>.schema.json`, with its examples in `contracts/examples/`;
  the Rust types of the server, the TypeScript types of the browser and the documentation of
  the program door are generated from it, and the field tables of this chapter are compared
  with it. A hand-written copy of a contract's
  form is not allowed, and CI fails when a generated file differs from the schema.
- **CON-1.12.** Common forms, the same in every contract: names in `snake_case`; instants in
  RFC 3339, UTC; dates without time as `YYYY-MM-DD`; languages as BCP 47 tags; text in Unicode
  NFC; an absent field means "not set" and `null` is never written (`CYX_CON_VALUE_INVALID`),
  except in the values of Accipiter (CON-1.27);
  the order of a list is meaningful and kept; a property name appears once in an object. The
  server does not normalize text: a string that is not NFC is rejected
  (`CYX_CON_TEXT_NOT_NORMALIZED`), so that the bytes a client signs or compares are the bytes
  stored. Ceyx writes an instant with exactly three digits of fraction, its milliseconds
  rounded toward the past (`2026-12-10T09:00:12.500Z`), so the same instant always gives the
  same bytes; it reads any instant the form of CON-1.11 accepts.
- **CON-1.13.** Limits. Every contract ends with a table of its limits: maximum size, depth,
  number of items per list and length of each text (length counts Unicode code points). A
  document over a limit is rejected before it is read further (`CYX_CON_LIMIT`), with the name
  and the value of the limit in the error. The limits of a stored definition are constants of
  the contract version, the same in every installation (CON-2.9); they are listed in
  `ceyx.capabilities`. A limit an administrator may change is marked [Default] and has its key in CFG and is never a
  limit of a stored definition. The size is checked on the bytes received, before they are
  parsed (the canonical form is never longer than them); MB means 10^6 bytes and KB 10^3. The
  depth counts nested objects and lists: the root object has depth 1. The error gives the
  limit's value in `accepted` and its identifier in `limit` (CON-13.9): `document_bytes` and
  `depth` for these two. Every other limit is a `maxLength` or a `maxItems` of a schema
  (CON-1.26): its identifier is the name of its field followed by `_length` for a text and by
  `_items` for a list; the field of an item of a list is the list, and the field of an entry of a map (CON-1.26) is the map. These two are found with
  the other findings of the schema, not before them.
- **CON-1.14.** References are checked. A document that names a panel, a filter, a tab, a view
  or any other item of its own that does not exist is rejected
  (`CYX_CON_REFERENCE_UNRESOLVED`). A catalog item, a library panel, a map resource or another
  dashboard that has gone is not a rejection: it is a broken reference, marked in the panel
  (10.8) and reported by the check (CON-36.3). A dangling reference is never kept in silence.
- **CON-1.15.** A change is proven compatible, from 1.0.0. CI compares each schema with the one of the
  last release: a change that would reject a document valid before, or change its meaning,
  fails unless the major version of that contract rises. A field or a value is first marked
  `deprecated: true` in the schema for at least one minor version, and removed only in a major version.
  Every example of every past release of the same major version of Ceyx must still be read; a new major
  version of Ceyx deletes those and starts again (RDM-8.15). Before 1.0.0 nothing is compared
  (RDM-8.14).
- **CON-1.16.** A test kit for others. Each release publishes, per contract, valid examples
  and invalid ones with the code (of the Errors tables of this chapter) and the place each
  must give. A program or another module proves with them that it writes and reads the
  contract correctly, without a running Ceyx. Ceyx's own tests use the same files.
- **CON-1.17.** A client says what it speaks. Each request names the major version of the
  contracts it uses, in the header `Ceyx-Contract-Version` (CON-29.4); Ceyx answers in that version while it supports
  it, and `ceyx.capabilities` lists the supported ones. Before 1.0.0 only the newest is supported
  (RDM-8.14). From 1.0.0 the list gives the date an older one stops, at least one minor release
  ahead, always in a major version (RDM-8.15).
- **CON-1.18.** Round trip. Reading a valid document and writing it again gives the same
  canonical bytes; a test proves it for every example.
- **CON-1.19.** Errors of a contract are precise: the code, the place as a JSON Pointer
  (RFC 6901) and, when it is known, the accepted values. One document may return several
  findings at once, at most 100, ordered by the position of the place in the document and then
  by code; when there are more the answer says so with the count (`findings_omitted`). A body
  that is not JSON or is over its size has the place `""`. The position of a place is the order
  in which its value begins in the document; a place that is not in it (a missing field) has the
  pointer the field would have and comes just after the last value inside its nearest ancestor
  present. Codes, then places, are compared in byte order; the same code at the same place is
  given once.
- **CON-1.20.** The schemas, examples and test kit are published under the project's licence (Apache-2.0, 9.1),
  at a fixed address per version, so that anyone can build on them.
- **CON-1.21.** The table "Contracts Ceyx owns" is the closed list of the contracts Ceyx
  writes; a `contract` name outside it is unknown (CON-1.2).
- **CON-1.22.** The table "Contracts Ceyx consumes" is the closed list of what Ceyx reads from
  others. Ceyx never changes a consumed document and writes no examples of one: its tests use
  the ones the owner publishes. Ceyx consumes nothing from Menura or Mergus directly: the
  Menura query travels inside `accipiter.request`, and the model reaches Ceyx only as
  `accipiter.catalog` (6.3). The exact versions each release supports are in its compatibility
  matrix (CIN-5).
- **CON-1.23.** Field tables. Every field table of this chapter has the columns `Field`,
  `Type`, `Required` and `Detail`. Types: `text(n)` (a string of at most `n` code points), `id`
  (CON-1.6), `identity` (CON-1.5), `integer a..b`, `boolean`, `decimal` (a decimal string,
  CON-1.9), `date`, `instant`, `language` (CON-1.12), `enum` (the closed list is written out in
  the Detail), `uuid`, `object` and `list ≤ n` (at most `n` items), each with the rule or table
  that gives its form. A field not in a table does not exist. A field typed `string` or `array`
  in a table is read as `text(10000)` and `list ≤ 10000` until its table gives a narrower type.
  Each type has exactly this form in the schemas (`contracts/schemas/common.schema.json`
  defines each once, and every schema refers to it); what a pattern cannot say is checked by
  the reader:

| Type | JSON Schema | Also checked by the reader |
|---|---|---|
| `text(n)` | string, `maxLength` n | NFC (CON-1.12) |
| `id` | string, pattern `^[a-z][a-z0-9_]{1,63}$` | — |
| `draft_id` | string, pattern `^(\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$`: an `id`, or the placeholder `$n` of an edit (CON-5.19), n from 1 to 9 999 | That `$n` names an item the edit created before it (`CYX_EDIT_PLACEHOLDER_UNKNOWN`) |
| `identity` | string, pattern `^sha256:[0-9a-f]{64}$` | — |
| `uuid` | string, pattern `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` (version 7, lower case) | — |
| `integer a..b` | integer, `minimum` a, `maximum` b, never beyond −(2^53 − 1) to 2^53 − 1 | — |
| `boolean` | boolean | — |
| `decimal` | string, pattern `^-?(0|[1-9][0-9]*)(\.[0-9]+)?$` | At most 38 digits in all (ENG-4.5); `-0` and a negative zero with decimals are refused |
| `date` | string, pattern `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$` | A real day of the Gregorian calendar |
| `instant` | string, pattern `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,9})?Z$` | A real day; no leap second |
| `language` | string, pattern `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$` (language, optional script, optional region) | — |
| `enum` | `enum` with the closed list of the Detail | — |
| `object` | object, `additionalProperties: false`, its fields given by its rule or table | — |
| `list ≤ n` | array, `maxItems` n | — |
- **CON-1.24.** Mixed versions. While servers of two versions of Ceyx are alive, each server
  writes the oldest `contract_version` every live server reads (the mechanism of chapter 13,
  STO-7), so that strict reading (CON-1.2) never rejects a document a neighbor wrote.
- **CON-1.25.** Delivery covers what is derived. Delivery (8.5) applies to every document
  derived from a definition, not only to the definition: answers of edits and their inverses,
  change summaries and conflicts, check reports, history, proposals, events and the report of
  an import. No derived document names a catalog item outside the catalog of the person who
  receives it (PRI-8). The rules for edits are CON-5.17.
- **CON-1.26.** The generated reader. The build script of Contracts generates, from every
  schema of `contracts/schemas/`, the Rust type of the contract, its reader (the schema part of
  strict reading, CON-1.2) and its writer; nothing generated is committed (ENG-8.1). A schema
  that uses a keyword, a form of a keyword or a `pattern` outside the tables below fails the
  build, with the file and the JSON Pointer of the keyword; so does a schema two parts of which
  would give the generated code the same name (a `$defs` entry `drill` and a map field `drill`
  at the root give one name to two types), with the file and both JSON Pointers. A field whose
  name is a word the Rust Reference lists as a strict or reserved keyword of edition 2024 (`do`,
  `type`, `yield`) is accepted; the generated code writes it as a raw identifier (`r#do`). A
  field named `crate`, `self` or `super`, which cannot be a raw identifier, fails the build,
  with the file and the JSON Pointer of the field. The reader runs on a document the
  part of strict reading without a schema accepted (8.7: size, JSON, depth, `null`, numbers,
  NFC, envelope); its findings follow CON-1.19. `contract` and `contract_version` at the root
  are left to the envelope check. A value of the wrong `type` gives one finding and none of
  its inner keywords is checked; every other keyword of a value is checked. A field present
  that a `properties` does not name, where `additionalProperties` is `false`, is unknown and
  nothing inside it is checked; where `additionalProperties` is a schema, the object is a map
  and each field an entry, checked by `propertyNames` and then by that schema; where `additionalProperties` is absent,
  it is kept as it is and not checked. A map is written, as every object, with its names in
  the order of CON-1.5.

| Keyword | Accepted form | Finding when it fails |
|---|---|---|
| `$schema`, `$id`, `title` | At the root of a schema | None |
| `$defs` | An object of schemas, at the root of a schema | None |
| `$ref` | Alone with no other keyword, one of: `common.schema.json#/$defs/<name>`; `#/$defs/<name>` of the same schema; `#`, a document of the same contract inside it; `<contract>.schema.json`, a whole document of another contract of "Contracts Ceyx owns" inside it, its `contract` and `contract_version` checked as fields | That form's finding: `id` gives `CYX_CON_ID_INVALID`; the others the findings of the schema named |
| `type` | One of `object`, `string`, `integer`, `boolean`, `array` | `CYX_CON_VALUE_INVALID` |
| `properties`, `additionalProperties` | `additionalProperties` `false`, or one schema: a map, the schema of each of its fields, in an object schema that holds `propertyNames` and no `properties`, `required`, `dependentRequired` or `allOf` | `false`: `CYX_CON_UNKNOWN_FIELD` at the field; a schema: the field's own findings |
| `propertyNames` | Only `{"$ref": "common.schema.json#/$defs/id"}`, beside an `additionalProperties` schema | `CYX_CON_VALUE_INVALID` at the field whose name is not an `id`; nothing inside it is checked |
| `required` | A list of names of `properties` | `CYX_CON_FIELD_MISSING` at the place the field would have |
| `const`, `enum` | Strings; a `const` may also be `true` or `false` | `CYX_CON_VALUE_INVALID`, the accepted values in their order |
| `minLength`, `minimum`, `maximum`, `minItems` | Integers | `CYX_CON_VALUE_INVALID` |
| `minProperties`, `maxProperties` | Integers, on an object schema | `CYX_CON_VALUE_INVALID` at the object |
| `maxLength`, `maxItems` | Integers; length in code points (CON-1.13) | `CYX_CON_LIMIT`, `limit` as CON-1.13, the limit in `accepted` |
| `items` | One schema | The item's own findings |
| `pattern` | Only those of the table of patterns | `CYX_CON_VALUE_INVALID` |
| `oneOf` | A list of schemas each of a different `type`, alone with no other keyword | `CYX_CON_VALUE_INVALID` when the value has none of the types; otherwise the findings of the schema of its type |
| `allOf` | A list of schemas, each holding `if` with `then`, `else` or both | The findings of each |
| `if` | Not empty: `required`, `properties` whose schemas hold only `const` or `enum`, or both | None: it holds when every field it requires is present and every field it names that is present has one of its values |
| `then`, `else` | Not empty: `required`, `not`, or `properties` whose schemas hold only `pattern`; or a `$ref` alone, which applies the whole schema it names to the value | Those of `required` and `pattern`, and of `not`; for a `$ref`, those of the schema named |
| `x-ceyx-code` | A code of the registry of class `invalid_document`, in a schema that also holds `enum`, `const`, `additionalProperties` `false` or `maxItems` | None of its own: the findings of those keywords of the same schema (not of the schemas inside it) take this code instead of theirs, at the same places; a `maxItems` finding then carries no `limit` |
| `not` | Only `{"required": [<one field>]}` | `CYX_CON_VALUE_INVALID` at that field, when it is present |
| `dependentRequired` | Field to the fields it needs | `CYX_CON_FIELD_MISSING` at each needed field absent |
| `x-ceyx-values` | Only `"accipiter"`, alone in a schema, at the places of CON-1.27 | Those of CON-1.27 |

  `x-ceyx-code` is how a contract gives the code its own chapter names: an unknown panel `type`
  is `CYX_CON_TYPE_UNKNOWN`, and a place or an option a type does not have, or more items than
  a place accepts, is `CYX_CON_PLACE_UNKNOWN` (CON-3.1). The build refuses an
  `x-ceyx-code` that is not in the registry.

  The table of patterns, each matched by a function of Contracts written for it (no regular
  expression engine):

| Pattern | Form |
|---|---|
| `^[a-z][a-z0-9_]{1,63}$` | `id` (CON-1.6) |
| `^(\$[1-9][0-9]{0,3}\|[a-z][a-z0-9_]{1,63})$` | `draft_id` (CON-5.19) |
| `^sha256:[0-9a-f]{64}$` | `identity` (CON-1.5) |
| `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$` | `uuid`, version 7 |
| `^-?(0\|[1-9][0-9]*)(\.[0-9]+)?$` | `decimal` (CON-1.9) |
| `^[0-9]{4}-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])$` | `date` |
| `^[0-9]{4}-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,9})?Z$` | `instant` |
| `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}\|[0-9]{3}))?$` | `language` |
| `^1\.[0-9]+\.[0-9]+$` | A contract version of major 1 |
| `^(0\|[1-9][0-9]*)\.(0\|[1-9][0-9]*)\.(0\|[1-9][0-9]*)$` | A version `MAJOR.MINOR.PATCH` |
| `^CYX_[A-Z0-9_]*[A-Z0-9]$` | An error code of Ceyx |
| `^[0-9a-f]{64}$` | A SHA-256 in lowercase hexadecimal (CON-44.2) |
| `^#[0-9a-f]{6}$` | A color `#rrggbb` in lowercase (CON-43.2) |
| `^/brand/[0-9a-f]{64}$` | The path of a brand file (CON-43.3) |

  A pattern is written in a schema with JSON escapes: `\\.` in the file is `\.` in the table.
  A schema file that repeats a property name fails the build. A `$ref` to `id` or to `draft_id` gives
  `CYX_CON_ID_INVALID` whatever the value: a value that is not a string included.
  A tagged choice between two forms of an object (a panel body or a link, CON-2.15) is an `if`
  on the field that tells them apart, with a `$ref` in `then` and in `else`: its findings are
  those of the form chosen, at their own places. A schema that names a missing schema or
  `$defs` entry fails the build.
  The type of a contract holds every field of its schema; a closed list is an enum (ENG-3.8);
  an object whose schema has no `additionalProperties` keeps, besides its named fields, the
  whole object as read. The writer gives the canonical form (CON-1.5) of the type. The
  TypeScript types of the browser are generated from the same schemas by the build of the
  browser application, with the same reader.
- **CON-1.27.** Values of Accipiter. The cells of `rows` (and of `then.rows`) and the `value` of each
  member of `members` in `ceyx.panel_result` are values of the model exactly as Accipiter writes them in
  `json` (Accipiter `contracts/result.md`, the table of the types in JSON), never converted
  (CON-10.7). They are the only places of a contract of Ceyx where `null`, a number that is
  not an integer, a number written with an exponent, the strings `"NaN"`, `"Infinity"` and
  `"-Infinity"` of a `float`, and the object of an `interval` appear. Inside them CON-1.9 and
  the `null` of CON-1.12 do not apply; every other rule of reading does (size, depth, NFC,
  CON-1.13). A number is read as an IEEE 754 binary64 value and written in the form of
  RFC 8785 (section 3.2.2.3), which is the form Accipiter writes, so the same value gives the
  same characters on every platform, in Rust and in TypeScript (ENG-4.1); `-0` is written `0`
  as RFC 8785 says. Ceyx never computes with a `float` (CON-10.6). Each value is checked against its column, in the order
  of CON-1.19: a row whose length differs from that of `columns`, or a value whose form is
  not that of the column's `type` in Accipiter's table, gives `CYX_CON_VALUE_INVALID` at that
  row or value; `null` is accepted only in a column whose `nullable` is `true`. The column of
  a member is the only item of `columns`. A schema marks these places with
  `"x-ceyx-values": "accipiter"` (CON-1.26): the part of strict reading without a schema
  skips the checks of `null` and of numbers only there, the generated type keeps each value
  with its form, and the generated writer writes it as this rule says.
  The check against the columns is that of the contract's reader, after the schema part.

  The check reads Accipiter's table with these precisions, so that every reader decides the
  same:
  - `integer`: a number without fraction whose absolute value is at most 2^53 − 1, or a
    string of decimal digits, with a leading `-` when negative and no leading zero, whose
    absolute value is more than 2^53 − 1; the value is not compared with `bits` or `signed`;
  - `decimal`: the string of the table, whose digits are at most `precision`, the `0` of an integer part
    that is zero not counted, with no point when `scale` is 0;
  - `float`: any number, or one of the three strings;
  - `time`: hours 00 to 23, minutes and seconds 00 to 59; `date` and `timestamp`: a real day,
    as the forms `date` and `instant` of CON-1.23, without `Z` when `with_time_zone` is
    `false`;
  - `interval`: an object of exactly the three fields, `months` and `days` numbers without
    fraction of absolute value at most 2^53 − 1, and `nanoseconds` a signed integer of 64 bits as a string
    of decimal digits, with a leading `-` when negative, no leading zero and never `-0`;
  - `list`: each element in the form of `element`; an element may be `null`, since `element`
    has no `nullable`;
  - a `members` answer whose `columns` does not hold exactly one item gives
    `CYX_CON_VALUE_INVALID` at `/members`; the cells of `then.rows` are checked against
    `columns`, as those of `rows`.

## Contracts Ceyx owns

| Group | Contract | What it is | Written by | Read by | Stored |
|---|---|---|---|---|---|
| Dashboard | `ceyx.dashboard` (11.2) | The dashboard definition: structure (tab groups, tabs), layout, panels, filters, choices for the reader, interactions, named views, conditions, look, screens. A pattern is a dashboard with empty places | Editor, programs | Server, browser | Yes |
| Dashboard | `ceyx.panel` (11.10) | One panel in full: type, data, look, behavior, notes. Used inside a dashboard and as a library panel | Editor, programs | Server, browser | Yes |
| Dashboard | `ceyx.intent` (11.2) | The short form of a panel: only what is asked (metric, fields, purpose). Ceyx completes it into a `ceyx.panel`, the same intent always giving the same panel | Programs, "add by typing" | Server | No |
| Work | `ceyx.edit` (11.3) | A list of edit operations on a draft, applied all or none | Editor, programs | Server | In the draft's history |
| Work | `ceyx.check_report` (11.3, 11.9) | The findings of the check: level, code, place, reason, suggested fix as a `ceyx.edit`; queries and cost class | Server | Editor, programs | No |
| Work | `ceyx.change_summary` (11.3) | The differences between two versions of a dashboard, as data; the words are the interface's | Server | Editor, history | No |
| Viewing | `ceyx.view_state` | What a reader has set: tab, filter values, choices, selections, drill, what was changed in a panel. It is what the address, a personal view and an author's named view hold | Browser | Server, browser | Personal views; long states under a short identifier |
| Viewing | `ceyx.opening` (11.4) | One opening of a dashboard by one caller: its publication, time zone and "today" | Server | Browser, programs | With the session, while it lives |
| Viewing | `ceyx.panel_request` | The request for a panel's data: dashboard, version, panel, view state, part asked | Browser | Server | No |
| Viewing | `ceyx.panel_result` | The answer: columns, rows, values calculated in Ceyx marked with their formula, state of the panel, freshness, the receipt | Server | Browser | Never |
| Viewing | `ceyx.export_request` | Export of what is shown: panel or tab, view state, format | Browser, programs | Server | No |
| Service | `ceyx.capabilities` | What this Ceyx can do for the identity that asks: versions, contracts, panel types and their places, edit operations, rules of the check, limits, languages. The command palette and the editor are built from it | Server | Browser, programs | No |
| Service | `ceyx.error` | Every error, through any door: code of the registry, place, message, what to do | Server | All | No |
| Service | `ceyx.event` | What the server tells an open browser or program without being asked: the events of CON-14.1 | Server | Browser, programs | No |
| Service | `ceyx.installation` (CON-43) | What the browser receives before a session: brand, help address, development mode, default language and locale | Server | Browser | No |
| Service | `ceyx.sign_out` (CON-45.9) | The answer of a sign-out: the provider's sign-out address, when there is one | Server | Browser | No |
| Service | `ceyx.activity_record` | One record of the activity log | Server | Administration | Yes |
| Library | `ceyx.entry` | What a list shows of a dashboard or a library panel: name, folder, owner, versions, state (draft, published, in the Trash bin) | Server | Browser, programs | Yes |
| Library | `ceyx.folder` | A folder and who may view or edit it | Whoever holds the action `folders` or `grant` (ROL-2.5) | Server | Yes |
| Library | `ceyx.library_request` (CON-62) | A request of the library: an act on a folder or an entry, a creation, a search | Browser, programs | Server | No |
| Library | `ceyx.access_preview` (CON-63) | The answer of an act in `try` mode: who gains and who loses access to what | Server | Browser | No |
| Library | `ceyx.page` (CON-64) | One page of a list: its items and the cursor of the next | Server | Browser, programs | No |
| Library | `ceyx.entry_version` (CON-68) | One version of the history of an entry: which, when, who and the note | Server | Browser, programs | No |
| Library | `ceyx.public_link` | A public link: dashboard, pinned version, expiry, limits; never the password itself | Administration | Server | Yes |
| Library | `ceyx.person` | The minimum Ceyx keeps about a person, and what the person set for themselves | Server | Server, browser | Yes |
| Library | `ceyx.sessions` (CON-44) | The sessions of the person who asks, as they see them | Server | Browser | No |
| Library | `ceyx.person_change` (CON-46) | A change of the person's own record, on the state it was read in | Browser | Server | No |
| Administration | `ceyx.admin_person` (CON-67.3) | One person as the area People shows them | Server | Browser | No |
| Administration | `ceyx.admin_personal_folder` (CON-67.4) | One personal folder, with its last use and whether it is unused | Server | Browser | No |
| Administration | `ceyx.health` (CON-67.5) | What the area Health shows, read when asked | Server | Browser | No |
| Administration | `ceyx.activity_verification` (CON-67.6) | The outcome of verifying the chains of a range of days from the screen | Server | Browser | No |
| Storage | `ceyx.step` (11.11) | One step of a sequence: its place, its writer and act, its body or what it settles, its checksum | Server, commands | Server, commands | Yes |
| Storage | `ceyx.feed_records` (11.11) | The records of one step of a server's feed: announcements, ends of acts, notices, signs of life | Server | Server | Yes |
| Storage | `ceyx.server_registration` (11.11) | One step of the registry: a feed identity that starts to serve | Server | Server | Yes |
| Storage | `ceyx.activity_group` (11.11) | The records of the activity log written in one step of a chain | Server | Server, commands | Yes |
| Storage | `ceyx.resources` (CON-47) | One step of the resources sequence: the content names of the files the configuration brings | Server | Server, commands | Yes |
| Storage | `ceyx.layout` (11.11) | One step of the layout sequence: the layout servers write from then on | Server | Server, commands | Yes |
| Storage | `ceyx.entry_state` (CON-48) | One step of an entry's sequence: what is stored of the item, without what is computed per person or from other items | Server | Server, commands | Yes |
| Storage | `ceyx.folder_tree` (CON-49) | One step of the folder tree: the content names of its parts | Server | Server, commands | Yes |
| Storage | `ceyx.folder_tree_part` (CON-50) | The folders of one bucket of the tree, with the last use of each personal folder | Server | Server, commands | As content |
| Storage | `ceyx.grants` (CON-51) | One step of a folder's grants: the whole list | Server | Server, commands | Yes |
| Storage | `ceyx.name_claim` (CON-52) | One step of a name claim: claimed by an item, or released | Server | Server | Yes |
| Storage | `ceyx.work_step` (CON-53) | One step of a work sequence: the turn taken and what it records | Server, commands | Server, commands | Yes |
| Storage | `ceyx.snapshot` (CON-54) | A snapshot of the index: positions in the registry and the feeds, unsettled announcements, the content names of its parts | Server | Server | As content |
| Storage | `ceyx.snapshot_part` (CON-55) | The indexed sequences of one bucket, with the body of each state | Server | Server | As content |
| Storage | `ceyx.condemned` (CON-56) | The names a cleaning turn condemned | Server, commands | Server, commands | As content |
| Storage | `ceyx.activity_joined` (CON-57) | The step of a closed day that names its joined parts | Server | Server, commands | Yes |
| Storage | `ceyx.activity_day` (CON-58) | Records of a closed day in time order, with the delivered outcome of each `attempted` | Server | Server, commands | As content |
| Storage | `ceyx.bundles` (CON-59) | One step of the bundles sequence: every stored version of the browser application | Server | Server, commands | Yes |
| Storage | `ceyx.bundle_files` (CON-60) | The files of one version of the browser application | Server | Server | As content |
| Storage | `ceyx.end` (CON-61) | The last step of a sequence: removed, or a person forgotten | Server, commands | Server, commands | Yes |
| Host | `ceyx.ui_manifest` | What a module contributes to the frame: its pieces, where each mounts, its origin and integrity, the permissions it needs, the minimum host version | The module | Ceyx | Configuration |
| Host | `ceyx.ui_message` | The messages between the frame and a piece | Both | Both | No |
| Host | `ceyx.design_tokens` | The design of 10.1 as design tokens, in the W3C Design Tokens format | Ceyx | Modules | Published with each release |
| Host | `ceyx.search_entry` | What a module gives to the common search | The module | Ceyx | No |
| Host | `ceyx.reference` | A stable reference to an object of any module, so that links between modules survive renames | All | All | Inside other documents |

## Contracts Ceyx consumes

| From | Contract or function | Used for |
|---|---|---|
| Accipiter | `accipiter.capabilities`, with the `limits` and `functions` of the person (Accipiter LIM-11.1, DIS-7.1) | What this Accipiter allows; versions; sizing the queue of each person; hiding what a scope does not allow |
| Accipiter | `accipiter.session` | The session of an open dashboard; reference time of "today" and time zone; `has_live_tables` |
| Accipiter | `accipiter.catalog` | The catalog of the person (editor, exploration, model explorer, Delivery) |
| Accipiter | `accipiter.request` | Every query the planner builds; inside it, Menura's query (`menura.query`) |
| Accipiter | `accipiter.result` | Results in `json` up to 10 000 rows (Accipiter REC-2.8); Arrow streams otherwise |
| Accipiter | `accipiter.receipt` | The signed receipt of every result; for an Arrow stream it is fetched with a second call after the stream ends (Accipiter API-4.2) |
| Accipiter | `accipiter.error` | Errors, mapped to `ceyx.error` without losing the code (ERR-3) |
| Accipiter | `accipiter.job` | Long exports and heavy queries in the background |
| Accipiter | Values of a field (Accipiter DIS-5), "what can be combined" (Accipiter DIS-3.2), "check and estimate" (Accipiter JOB-7) | Filter lists and the editor's catalog card; dimmed items; validity and cost of a panel in the check |
| Accipiter | Freshness of the datasets of the pinned publication (Accipiter DIS-6.1) | "Data as of" per dataset; the model explorer |
| Accipiter | News of the session (Accipiter SES-6: there is no push; Ceyx asks) | The "new data" notice; news of the model in the model explorer |
| Identity provider | OpenID Connect discovery, ID token, access token (RFC 9068 when offered) | Sign-in (12) |
| Design Tokens Community Group (W3C) | Design Tokens Format Module 2025.10 | Form of `ceyx.design_tokens` |

## Verification

- Design Tokens Format Module 2025.10: first stable version, final report of the W3C Design
  Tokens Community Group dated 2025-10-28. It is a community group report, not a W3C standard
  (checked 2026-12-09 at designtokens.org and w3.org).
- `accipiter.catalog` (Accipiter's specification, `contracts/catalog.md`, read 2026-12-28). A
  field carries `reference`, `id`, `label`, `description`, `type`, `is_time`, `grains`,
  `ai_context` and `business`; a metric carries `reference`, `id`, `label`, `description`, `type`,
  `kind`, `reachable_datasets` and `business`; `business` holds `unit`, `synonyms`, `owner`
  and `certification`. Missing for Ceyx: any display format or number of decimals (RDM-5.16).
  Until they exist decimals come from the type of the result. The sample of members comes from "values of a
  field" (Accipiter DIS-5).
- RFC 8785 serializes a number by the ECMAScript algorithm for doubles and orders property
  names by UTF-16 code units. CON-1.9 keeps both inside the range where every implementation
  agrees.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_CON_NOT_JSON` | The body is not a JSON document, or an object repeats a property name | `invalid_document` | The document is not valid JSON. | CON-1.2, CON-1.12 |
| `CYX_CON_UNKNOWN_CONTRACT` | `contract` is absent or names no contract of CON-1.21, or not the one the request expects | `invalid_document` | The contract of the document is not known. | CON-1.2 |
| `CYX_CON_VERSION_UNSUPPORTED` | `contract_version` is not one `ceyx.capabilities` lists | `invalid_document` | This version of the contract is not supported. | CON-1.2, CON-1.17 |
| `CYX_CON_UNKNOWN_FIELD` | A field the schema does not name | `invalid_document` | The document has a field the contract does not have. | CON-1.2 |
| `CYX_CON_FIELD_MISSING` | A required field is absent | `invalid_document` | The document lacks a required field. | CON-1.2 |
| `CYX_CON_VALUE_INVALID` | A value of the wrong type, outside a closed list or outside a range; `null` | `invalid_document` | A value of the document is not accepted. | CON-1.2, CON-1.12 |
| `CYX_CON_NUMBER_INVALID` | A JSON number that is not an integer, or an integer outside −(2^53 − 1) to 2^53 − 1 | `invalid_document` | A number of the document is not an integer in the accepted range. | CON-1.9 |
| `CYX_CON_TEXT_NOT_NORMALIZED` | A string that is not Unicode NFC | `invalid_document` | A text of the document is not in the NFC form. | CON-1.12 |
| `CYX_CON_ID_INVALID` | An identifier that breaks the form of CON-1.6 | `invalid_document` | An identifier does not have the accepted form. | CON-1.6 |
| `CYX_CON_ID_REPEATED` | Two items of one document with the same identifier | `invalid_document` | An identifier is used twice. | CON-1.6 |
| `CYX_CON_LIMIT` | A size, depth, number of items or length over a limit of the contract | `limit` | The document is over a limit of the contract. | CON-1.13 |
| `CYX_CON_REFERENCE_UNRESOLVED` | A reference to an item of the same document that does not exist | `invalid_document` | The document names an item it does not have. | CON-1.14 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every published example, read and written again | The same canonical bytes and identity, in the server and in the browser | CON-1.5, CON-1.18 |
| 2 | A dashboard with a field `foo` at `/tabs/0` | Rejected, `CYX_CON_UNKNOWN_FIELD`, place `/tabs/0/foo`; nothing stored | CON-1.2, CON-1.19 |
| 3 | `contract_version` "9.0.0" | `CYX_CON_VERSION_UNSUPPORTED`, with the supported versions | CON-1.2 |
| 4 | A layout number written `12.0`, `1e3` or 2^53 | `CYX_CON_NUMBER_INVALID` at its place | CON-1.9 |
| 5 | A name written with a decomposed accent (not NFC) | `CYX_CON_TEXT_NOT_NORMALIZED`; the server stores nothing and normalizes nothing | CON-1.12 |
| 6 | A field with the value `null` | `CYX_CON_VALUE_INVALID` | CON-1.12 |
| 7 | A panel and a filter with the same `id`; an `id` "P 1" | `CYX_CON_ID_REPEATED`; `CYX_CON_ID_INVALID` | CON-1.6 |
| 8 | A document of 2 MB plus one byte; a name of 201 code points | `CYX_CON_LIMIT` naming the limit and its value, before the rest is read | CON-1.13 |
| 9 | A placement naming a panel that is not in `panels` | `CYX_CON_REFERENCE_UNRESOLVED` | CON-1.14 |
| 10 | An import of a file whose panel names a metric the model does not have | Accepted and stored as a draft | CON-1.14 |
| 11 | A document with three defects | Three findings, ordered by place and then code | CON-1.19 |
| 12 | A stored document of the previous contract version | Read through the step function; the stored bytes unchanged | CON-1.4 |
| 13 | A schema change that rejects an example of the last release, without a major version | CI fails | CON-1.15 |
| 14 | Each invalid file of the test kit | The code and the place the kit states | CON-1.16 |
| 15 | A schema with a non-integer number type or a non-ASCII property name | The schema check of CI fails | CON-1.9 |
| 16 | An author with a smaller catalog asks for the change summary of a version that added a panel on a metric outside it | The summary names no such metric and no such panel content | CON-1.25 |
| 17 | Two servers alive, one of the next version | Both read every document the other writes | CON-1.24 |
| 18 | A layout number written `-0` | `CYX_CON_NUMBER_INVALID` at its place | CON-1.9 |
| 19 | A document with 150 values `null` | 100 findings in document order and `findings_omitted` 50 | CON-1.19 |
| 20 | A body of 2 000 001 bytes of spaces around a small document, for a limit of 2 MB | `CYX_CON_LIMIT` at `""`, `limit` `document_bytes`, accepted `[2000000]`, before parsing | CON-1.13 |
| 21 | A document without `contract` and `contract_version`, with a `null` at `/b` | `/b` `CYX_CON_VALUE_INVALID`, then `/contract` `CYX_CON_UNKNOWN_CONTRACT`, then `/contract_version` `CYX_CON_VERSION_UNSUPPORTED` | CON-1.2, CON-1.19 |
| 22 | Every file of every test kit, read by the generated reader | The place of `expected.json` as the first finding, and its code; `ceyx.step` gives `CYX_STO_CORRUPT` instead through its own reader (CON-37.5) | CON-1.16, CON-1.26 |
| 23 | A schema with `"format"`, or with a `pattern` outside the table of patterns | The build fails, naming the file and the keyword | CON-1.26 |
| 24 | A `ceyx.error` whose `message` has 10 001 code points | `CYX_CON_LIMIT` at `/message`, `limit` `message_length`, accepted `[10000]` | CON-1.13, CON-1.26 |
| 25 | A `ceyx.error` with `retry_after_seconds` `"5"` (a string) and a `null` elsewhere | Only `CYX_CON_VALUE_INVALID` at the `null`: the schema part does not run | CON-1.26 |
| 26 | The instants 09:00:12.5004 and 09:00:12.9999999 of one day, written | `…T09:00:12.500Z` and `…T09:00:12.999Z`; `…T09:00:12Z` and `…T09:00:12.123456789Z` are both read | CON-1.12 |
| 27 | A map (`additionalProperties` a schema) with an entry whose value breaks that schema | The entry's own finding, at `/<map>/<name>` or inside it | CON-1.26 |
| 28 | A map with the name `Bad Name` | `CYX_CON_VALUE_INVALID` at `/<map>/Bad Name`; nothing inside that entry is checked | CON-1.26 |
| 29 | A map read with its names out of order, then written | The names in the order of CON-1.5 | CON-1.5, CON-1.26 |
| 30 | A schema with `propertyNames` of another form, or without an `additionalProperties` schema beside it; an `additionalProperties` schema without `propertyNames`, or beside `properties`; a schema with `x-ceyx-code` beside an `additionalProperties` schema and no `enum`, `const` or `maxItems` | The build fails, naming the file and the keyword | CON-1.26 |
| 31 | A map `labels` whose entries are texts of at most 3 code points, with the entry `alpha` of 4 | `CYX_CON_LIMIT` at `/labels/alpha`, `limit` `labels_length`, accepted `[3]` | CON-1.13, CON-1.26 |
| 32 | A schema whose `$defs` entry and a field of another shape take the same generated name | The build fails, naming the file and both JSON Pointers | CON-1.26 |
| 33 | A field of form `draft_id` holding `t_summary`, `$1`, `$9999`; holding `$0`, `$10000`, `$01`, `T1` and the integer 1 | The first three accepted; each of the others `CYX_CON_ID_INVALID` at the field | CON-1.23, CON-1.26 |
| 34 | A schema with fields `do`, `yield` and `type`; another with a field `self` | The first builds and reads and writes the three fields by their names; the second fails the build, naming the file and the field | CON-1.26 |
| 35 | A `ceyx.panel_result` whose `rows` hold `null` in a nullable column, `12.5` and `1e-7` in a `float` column, `"NaN"`, and an interval `{"months":1,"days":0,"nanoseconds":"0"}` | Accepted; written again with the same bytes for those values, on every platform | CON-1.27 |
| 36 | The same with `null` in a column whose `nullable` is `false`; with `"12.50"` in a `float` column; with a row of 3 values for 4 columns | `CYX_CON_VALUE_INVALID` at that value; at that value; at that row | CON-1.27 |
| 37 | `null` or `12.5` in any other field of `ceyx.panel_result` or of any other contract | `CYX_CON_VALUE_INVALID`; `CYX_CON_NUMBER_INVALID` | CON-1.9, CON-1.12, CON-1.27 |
| 38 | A schema with `x-ceyx-values` beside another keyword, or with another value | The build fails, naming the file and the keyword | CON-1.26, CON-1.27 |
| 39 | A `float` cell read as `1e21`, `0.000001`, `1E-7`, `-0` and `100.0` | Written `1e+21`, `0.000001`, `1e-7`, `0` and `100` | CON-1.27 |
| 40 | In an `integer` column: `12`, `"9007199254740993"`, `"-9007199254740993"`; `12.5`, `"12"`, `"0012345678901234567"` | The first three accepted; each of the others `CYX_CON_VALUE_INVALID` at that value | CON-1.27 |
| 41 | In a `decimal` column of precision 5 and scale 2: `"123.45"`, `"-0.50"`; `"123.4"`, `"1234.56"`, `"0123.45"`, `12.5` | The first two accepted; each of the others `CYX_CON_VALUE_INVALID` at that value | CON-1.27 |
| 42 | In a `timestamp` column of precision `ms` with time zone: `"2026-06-30T16:00:00.123Z"`; `"2026-06-30T16:00:00Z"`, `"2026-02-30T16:00:00.123Z"`, `"2026-06-30T16:00:00.123"` | The first accepted; each of the others `CYX_CON_VALUE_INVALID` at that value | CON-1.27 |
| 43 | In a `list` column of `text`: `["a", null]`; `["a", 1]` | The first accepted; the second `CYX_CON_VALUE_INVALID` at `1` of that value | CON-1.27 |
| 44 | A `members` answer with two `columns`; a `then.rows` row of 3 values for 4 columns | `CYX_CON_VALUE_INVALID` at `/members`; at that row | CON-1.27 |
| 45 | From 0.5.0: a panel naming a metric that left the catalog | Accepted and stored; broken reference in the panel and in the check | CON-1.14 |
