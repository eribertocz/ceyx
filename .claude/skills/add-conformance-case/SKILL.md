---
name: add-conformance-case
description: Add a conformance case in the exact format of spec/engineering/testing-and-ci.md (CFS). Use when a rule needs a test case.
---

# Add a conformance case

1. Read the section CFS of `spec/engineering/testing-and-ci.md` if you have not read it in this session.
2. Find the row of the "Test cases" table the case implements, in a file the issue lists under "Read".
3. Create `conformance/cases/<prefix>/<id>.json` (CFS-1.4): `<prefix>` is the prefix of the first rule in lower case; `<id>` is the first rule in lower case with `_` for `-` and `.`, then `_` and two digits (`con_5_7_01`), equal to the file name.
4. Fill in exactly the fields of CFS-1.1: `id`, `rules`, `title`, `kind`, `given`, `when`, `then`. The file must meet `conformance/case.schema.json`.
5. Use only invented data and the suite's people and fixtures. Never write a model example or an Accipiter document by hand: use the ones their owners publish (TST-1.5).
6. State only what is observable from outside: the status, and the document in canonical form, the error code or the reference image; and, where the rule needs it, what must or must not exist in storage and the text announced.
7. A document larger than 4 KiB, and an image, is a file beside the case, named by it (CFS-1.4).
8. Run `just conformance <id>` and confirm it fails before the implementation exists.
9. An expected document or image is written by the pull request that adds the case; never regenerate an existing one.
