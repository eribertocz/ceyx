# 10.4 Screens and navigation (continued): the Sign-in screen

The screen a person sees before signing in: whose installation it is, one button that goes to the
company's identity provider, and the language. Its texts are in
[`navigation-texts.md`](navigation-texts.md); what each failure says is SGN-10.1.

## NAV-13 The Sign-in screen

- **NAV-13.1.** **Its look.** It is drawn as the images `reference/sign-in-*.png` show, from
  tokens only (ENG-3.15), on every width of DSG-5.6; a width only changes the sizes said here.
- **NAV-13.2.** **The card.** One card, centered across and a little above the middle (its
  center at 45 % of the height), `signin.card.width` wide and never wider than the screen less
  `space.16` on each side; `surface-raised-1`, `border`, `radius.panel`, padding `space.32`
  (`space.24` across below 640 px). The `h1` is `signin.button`, visually hidden (NAV-6.6). In
  it, in this order:
  1. **Whose it is.** With a logo in `GET /installation` (CON-43.2; `logo_dark` in the dark
     themes when it has one): the logo, scaled to fit inside `signin.logo.width` by
     `signin.logo.height` without changing its proportions, its text alternative the
     installation's `name`, else `frame.product_name`. Without a logo: the mark of Ceyx
     (`reference/ceyx-mark.svg`, 56 px, decorative) and `frame.product_name` in the size
     `title`. Under it, when the installation has a `name`, that name in `text-muted`.
  2. **The notice**, only when the address carried the fragment of CON-43.4, inside the card,
     never as a separate screen: "Could not sign in" (`negative`, its icon and the word
     `common.error`, the text of SGN-10.1 and the request identifier under `common.details`,
     ERR-5.2); "Too many attempts" (`warning`, with `signin.wait` counting down each second);
     "No role" (`text-muted`, a lock icon). The polite live region of NAV-6.9 announces it
     once; it never takes the focus.
  3. **The button**, the primary button of DSG-10.3 across the card: `signin.button`, with the
     icon `log-in`; after "Could not sign in" its text is `common.retry`. It goes to
     `GET /signin` with the place of CON-45.1, the current path. From the press until the page
     leaves it shows a spinner in place of its icon with `aria-busy`, and a second press does
     nothing. During "Too many attempts" it is disabled until the count reaches 0. With
     "No role" there is no button.
  4. **The help line**, `signin.help` in `text-muted`, centered, under the button; not with
     "No role".
- **NAV-13.3.** **The language switch** (NAV-6.5) is outside the card, in the top corner at the
  end of the reading direction, `space.24` from both edges (`space.12` below 640 px): the
  segmented control of DSG-10.3 with the interface languages, each written in its own language
  with its `lang` (`language.es`, `language.en`), and the accessible name `signin.language`. A
  choice redraws the screen in that language at once; it lasts while the page is open and is
  never stored (once signed in, the language comes from Preferences).
- **NAV-13.4.** **The signature.** When the card shows the installation's logo, the mark of Ceyx
  at `icon.20` and `frame.product_name` in `text-muted`, centered under the card. Without a logo
  there is none: the card already shows Ceyx.
- **NAV-13.5.** **The background** is `surface-dimmed` with two soft glows of
  `color.chart.ceyx.1` and `color.chart.ceyx.2`, a dot grid of `border` and two lines like a
  chart along the bottom. It is decorative (`aria-hidden`) and is not drawn under high contrast
  or forced colors (DSG-1.7), where the screen is `surface` alone.
- **NAV-13.6.** **Keyboard.** The first Tab reaches the language switch, the next the button;
  the focus is never covered (DSG-5.7).

## Test cases

| # | Situation | Expected | Rule |
|---|---|---|---|
| 1 | No logo and no name; a light logo and the name "Sales"; the same in a dark theme with only `logo_light` | The mark of Ceyx and "Ceyx", no signature; the logo, "Sales" under it and the signature under the card; `logo_light` | NAV-13.2, NAV-13.4 |
| 2 | A logo of 2 000 × 680 px; one of 100 × 400 px | Scaled to 212 × 72; to 18 × 72; never stretched | NAV-13.2 |
| 3 | `/#signin?code=CYX_SIGN_FAILED&request=r1`; `CYX_SIGN_TOO_MANY_ATTEMPTS&retry=3`; `CYX_SIGN_NO_ROLE` | The notice in the card with "Retry"; the button disabled, the count 3, 2, 1, then enabled; no button and no help line | NAV-13.2, CON-43.4 |
| 4 | The button pressed twice quickly | One navigation to `GET /signin?place=…`; busy from the first press | NAV-13.2 |
| 5 | "English" chosen on the switch, then the page reloaded | The screen in English at once; after the reload, the browser's language again; nothing stored | NAV-13.3, NAV-6.5 |
| 6 | The screen at 390, 834 and 1 440 px, light, dark, high contrast and forced colors | Equal to the reference images; no background under high contrast and forced colors | NAV-13.1, NAV-13.5 |
| 7 | Tab, Tab from the start of the page | The language switch, then the button, each with its visible focus | NAV-13.6 |
