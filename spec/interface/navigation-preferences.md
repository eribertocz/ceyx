# 10.4. Navigation (continued): the Preferences screen

The screen at `/preferences` (NAV-1.7): what it shows, in which order, and how a change is
saved. The texts are in [`navigation-texts.md`](navigation-texts.md); the preferences
themselves in CON-19.6.

## NAV-14 The Preferences screen

- **NAV-14.1.** **Look.** The screen is drawn as `reference/preferences-*.png`, inside the frame
  (NAV-2), from the tokens alone (ENG-3.15). Its column is at most 760 px wide (`size-class.large.width` + 2 × `space.48` + `space.24`); at 1 024 px or
  more an index of its three sections sits at its start side (NAV-14.6).
- **NAV-14.2.** **Order.** The `h1` `screen.preferences`, and under it `preferences.intro` in
  `text-muted`; then four cards (`surface-raised-1`, `radius.panel`), each with an `h2` but the
  first:
  1. the person: the initials of the name in a circle, the name and, under it, the e-mail in
     `text-muted`, as SGN-3.7 copies them (without a name, the e-mail alone; without either,
     no card);
  2. `preferences.section.language`: `preferences.language` (a Segmented control of the two
     languages, each written in its own language and `lang`) and `preferences.formats` (a
     Select of the closed list of capabilities, under its label `preferences.formats.example`
     with the number 1234567.89 and the date 2026-12-18, short and numeric, in the chosen format,
     joined by ` · `);
  3. `preferences.section.appearance`: `preferences.theme` as three choices drawn as small
     previews of a light screen, a dark screen and one half of each, named
     `preferences.theme.light`, `preferences.theme.dark` and `preferences.as_system` (a
     `radiogroup`; the chosen one has the focus ring color as its border and a check mark);
     then `preferences.high_contrast`, `preferences.reduced_motion` and
     `preferences.density` as Segmented controls, each with its hint under its label
     (`.hint` keys);
  4. `preferences.sessions`, with `preferences.sessions.hint`, and the list of NAV-14.5.
- **NAV-14.3.** **Rows.** At 640 px or more the label and its hint are at the start and the
  control at the end of the row; under 640 px, or where the label or its hint would take more
  than two lines beside it, the control is under the label at the full width of the card.
- **NAV-14.4.** **Saving.** A change applies at once to the screen, the language included
  without a reload (DSG-9.2), and is saved (CON-19.8). Once saved, `preferences.saved` shows
  beside the `h1` with a check mark in `positive`, stays until the next change, and is announced once in
  the polite live region (NAV-6.9). A change that fails is undone on screen and shown as an
  error notice of the card.
- **NAV-14.5.** **Sessions.** One row per session of `GET /me/sessions` (CON-44): the icon of
  its device kind, its kind's text (SGN-4.15), `preferences.sessions.started` and
  `preferences.sessions.last_used` with their moments (the date as in NAV-14.2, then hours and
  minutes of 24 hours, in the device's time zone) in the person's formats, the current one too; the current
  session carries the mark `preferences.sessions.current` in `positive` and has no button;
  every other has a Button `preferences.sessions.end`, which ends it (CON-44.3) and leaves
  `preferences.sessions.ended` in its place. Under 640 px the two moments are on two lines
  and the button under them.
- **NAV-14.6.** **Index.** A `navigation` landmark named `preferences.sections`, a list of the
  three section names as links to their `h2`; the section in view is marked as current
  (`aria-current="true"`).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The screen at 1 440 px in light and dark, at 390 px in light and in Spanish dark, and under forced colors | Equal to `reference/preferences-*.png` | NAV-14.1 |
| 2 | The order of headings and controls | One `h1`, three `h2`, the controls in the order of NAV-14.2 | NAV-14.2 |
| 3 | A person without a name and without an e-mail | No card of the person | NAV-14.2 |
| 4 | Language changed to Español | The screen in Spanish without a reload; "Guardado" once in the live region | NAV-14.4 |
| 5 | A change the server refuses | The control back to its value; an error notice in the card | NAV-14.4 |
| 6 | "End session" on the phone's session | That row reads "Session ended"; the current row has no button | NAV-14.5 |
| 7 | The screen at 390 px | Each control under its label at the full width; no index | NAV-14.3, NAV-14.6 |
