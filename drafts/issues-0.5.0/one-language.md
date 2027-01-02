The entry of the browser application has no room left: 199 138 of its 200 000 bytes with the KPI card. It carries the texts of both languages, and a person reads one.

It goes in the issue of "The folder trees" (#900), which is the next one that adds texts, or before it.

## Rule IDs

- PRF-3.25, with what it says now of the texts of a language.

## Files it needs besides those of #900

- `browser/src/texts/`
- `browser/src/main.ts`
- `browser/src/shell/`
- `browser/src/design_layer/language/`
- `browser/src/base_components/texts.ts`
- `browser/tests/texts/`, `browser/tests/shell/`, `browser/tests/speed/`
- `scripts/ci/check_size_budget.mjs`, `scripts/ci/tests/test_check_size_budget.py`, `scripts/ci/size_budgets/`

## Acceptance criteria it adds

1. The entry weighs at least 9 000 bytes less than before it (the Spanish texts are some 10 800 with Brotli, measured on 0ce7ec0f), and its record is lowered to what it measures.
2. A page opened by a person in Spanish draws no word in English, and asks its texts beside the first requests: the time to the first drawing of Home does not grow in `browser-speed`.
3. A page in English asks no file of another language.
4. The language changed in Preferences and on the switch of Sign-in is on screen within the bound of a press (PRF-8.5) once its choice had the pointer or the focus.
5. With the file of the language refused, the language stays as it was and the failure is said.
