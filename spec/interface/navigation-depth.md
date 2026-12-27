# 10.4 Screens and navigation (continued): the finished screens of 0.4.0

What the 25 final sketches that the maintainer approved on 2026-12-23 change on the screens of
0.2.0 and 0.3.0 (FLU-6.6). How they are drawn is in DSG-11 and DSG-12 of
[`components.md`](components.md), and how they move in UXQ-5 of [`excellence.md`](excellence.md).
Where this file and an earlier rule of a screen differ, this one holds from 0.4.0; everything it
does not name stays: the addresses, the acts, the order of the keyboard and the texts.

## NAV-21 The finished screens

- **NAV-21.1.** **The left bar and the top bar.** From 640 px the left bar starts with the logo or
  the name of the installation, else the mark of Ceyx (ADM-10.3), and ends with the Button that expands or collapses it. On the bar the logo
  is `logo_dark` in the light and dark themes, else `logo_light` on a plate of `surface`; in high
  contrast, that of the theme. Collapsed, the bar shows the logo when it fits in it, else the mark
  of Ceyx, with the name of the installation as its accessible name and its tooltip. The item
  `screen.folders` has the icon `layout-dashboard`. The top bar holds the Breadcrumb of the screen
  at its start (in Administration, `screen.administration` and the open area; on any other screen
  than those of NAV-18, its name), then the Search field, except on Home and Search, which have
  their own, and the person's menu. All stand on one line: the Search field gives up its room first,
  then the Breadcrumb has its form of under 640 px. It stays in sight while the content moves under it.
- **NAV-21.2.** **The phone.** Under 640 px the top bar holds the logo and the person's menu. The
  bottom bar holds Home, `screen.folders`, Search and More, in columns of equal width; More holds
  Favorites, the Trash bin for a person who may open it, Administration and the pinned items.
- **NAV-21.3.** **Home** starts with the hero (DSG-12.1): its `h1` is `home.question`, under it
  `home.question.what` with the name of the installation, absent without one, and the Search field.
  Favorites follow, with their count beside the heading once every one was read.
- **NAV-21.4.** **Search is a screen**, at `/?search=<text>` and, with no text yet, at `/?search=`.
  Its `h1` is `frame.search`, and its Search field has the focus and holds the text. The results
  follow what is typed: from 2 characters, a search is sent when no key was pressed for
  `delay.rest`, or at once with Enter. The answer to an earlier text is never shown, and the
  results on screen stay until the new ones arrive. Typing replaces the address and adds no step to
  the history; arriving from another screen adds one. In each name, the part that matches (CNV-4)
  is a `mark`, on `selection`. A field elsewhere opens this screen on Enter; Search of the bottom
  bar opens it with no text. With no result, `search.empty` and no Link back.
- **NAV-21.5.** **A star on a card.** A card has, on its cover, an Icon button that adds the item to
  the favorites or removes it, with `item.favorite.add` or `item.favorite.remove` as its name, its
  star full when it is one. It answers at once and goes back if the server refuses (UXQ-5.4).
- **NAV-21.6.** **What was done is also seen.** What the polite live region says after an act (NAV-18.4,
  NAV-19, NAV-20.3, NAV-15.4) is shown too as a Notice at the bottom, in the center, over the
  content and the bottom bar, with the Button or the Link its rule gives. It takes no focus. It
  leaves after `delay.notice`, never while the pointer or the focus is in it. The next one takes
  its place. It is said once, not twice.
- **NAV-21.7.** **What changes is seen without asking.** In the dialogs Move and Who can view, edit
  and manage, choosing a folder, or changing the list, sends the act with `try` by itself, 200 ms
  (`delay.feedback`) after the last change, and shows its answer (NAV-19.7). The Primary Button is
  the act, disabled until the answer to exactly what is chosen is on screen. There is no Button to
  ask for it.
- **NAV-21.8.** **The Trash bin** has in each row the Button `item.recover`, not a menu. Under
  640 px it is an Icon button with that name.
- **NAV-21.9.** **The areas of Administration** are tabs over the content: Links in one line in the
  landmark `admin.areas`, the open one Selected (DSG-11.4) with `aria-current="page"`. When they
  do not fit, the line scrolls sideways by itself, never the page, and the open one is in sight.
  There is no list at the side and no Select.
- **NAV-21.10.** **Administration, Folders** is a List with columns of every folder in the order of
  the tree, each with its depth as an indent, said to a screen reader after the name
  (`admin.folders.depth`, never drawn), and its menu: the name, and
  `admin.folders.who`, the levels of the folder's `effective` (CON-17.8) as `admin.folders.level`,
  joined as a list of the person's language; `admin.folders.nobody` when it has none, and
  `folders.personal` for a personal folder, whose menu holds `admin.people.reassign`. They are read
  with `GET /folders/{folder}`, once for each folder whose row stays in view for `delay.rest`, at
  most 4 at a time, and kept until that folder or one above it changes. Opening a folder shows its
  items as in NAV-15.3. From 0.5.0 each folder with folders in it has the arrow and the
  lines of NAV-18.1. The screen opens with the folders at the top alone; what the person opens is
  kept for the visit. One Button over the list opens every level, or closes them all when any is
  open. A closed level has no rows, so nothing of it is read; the arrow says to a screen reader
  whether its level is open, with the name of the folder.
- **NAV-21.11.** **People.** Each row starts with the initials of the person in a circle, as in
  NAV-14.2, for decoration; the role is a chip without a state (`skeleton`, `text`).
- **NAV-21.12.** **Health** starts with one line that sums it up, from the same answer as its cards:
  `admin.health.well` with `circle-check` when every state is good, else `admin.health.attention`
  with how many are not and the worst icon among them; under it, when it was read, and beside it the
  Button `admin.health.refresh`. The numbers of a card (the entries of the index, the servers, the
  limit) are drawn in the size of a main figure.
- **NAV-21.13.** **One's own activity** asks with `person`, the person of the session (CON-67.9), so an
  administrator sees there only what they did; under its `h1`, `activity.own.what`.
- **NAV-21.14.** **Sign-in.** From 1 024 px the screen has two halves: at the start side, the hero
  with the mark of Ceyx, `frame.product_name`, the `h2` `signin.panel` and a drawing of a dashboard
  without a figure (`aria-hidden`); at the end side, the language switch in its corner and, in the
  middle, `signin.card.width` wide, the logo when there is one, the `h1` with the name of the
  installation, else `frame.product_name`, `signin.what`, the notice, the button and the help line
  of NAV-13.2. Under 1 024 px the hero is a band on top with the mark and `frame.product_name`. The
  card, the signature and the background of NAV-13 are gone. Under high contrast and forced colors
  the hero has no drawing.
- **NAV-21.15.** **Preferences.** The theme is chosen among three small drawings of a screen, light,
  dark and half of each, with its name under each; it is still a radio group with the options of
  NAV-14.2. Each session starts with the icon of its kind of device (`monitor`,
  `smartphone` or `tablet`), for decoration.
- **NAV-21.16.** **Nothing to show is a card** with the icon of what is missing, its text and, when
  its rule gives one, its Button, in the place of the list.
- **NAV-21.17.** **What another person changed is offered.** In Folders, and in Folders of
  Administration, when an event `library_changed` names the open folder, or `resync` comes, the
  part of the folder that is on the screen is read again behind, at most once every 5 seconds, and
  compared with what is shown. When it differs, an offer comes: a floating layer in the place of
  the Notice of NAV-21.6, on its surface and with full rounded ends. It has the icon `refresh-cw` in
  a circle; `folders.changed` with the count of items added, changed and removed; under it their
  names; the Primary Button `folders.changed.show`; and the Icon button `common.close`. An act of the person's own makes no
  difference to compare, so it makes no offer.
  1. **Nothing moves until it is pressed.** The offer takes no focus and does not leave by itself.
     The polite live region says `folders.changed` once, and again only when the count changes. A
     Notice takes its place while it is shown. The names are those of the items added and changed,
     in the order of the folder, then of those removed, as a list of the language (ENG-3.17); what
     does not fit on their line is cut with an ellipsis.
  2. **Pressed, the list shows what was read,** at once and without a load of the page: with the
     same order, view and place of the scroll. An item enters, leaves or slides as UXQ-5.1 says. An
     added item carries the chip `folders.changed.added` beside its name, and a changed one
     `folders.changed.edited`, and the row or the card of each is lit until `delay.notice` passes,
     when its light fades; the chips stay until the folder is opened again. When none
     of them is in sight, the first comes into it. The focus goes to it, or to the `h1` when items
     only left.
  3. **Closed,** the offer comes back only with another change.
  4. **When the reading is refused,** the offer says `folders.changed.unread`, and the Button shows what the opening
     of that folder answers now.
  5. **The light says what is new.** The circle, 44 px, has the light of the hero (`hero-glow` to
     `hero-surface`, as the lit row of REL-6.1) and its icon `hero-text`. Behind the layer, never
     over it, stands a soft light in `hero-glow`, about 56 px wider than the layer at its top and bottom and
     72 px at its sides, at 30 % in the light theme and 55 % in the dark one. A lit row or card has
     `hero-glow` at 20 % at its start, which is gone before its end, and its square takes the light of
     the circle. Both chips have the surface `selection`, their word in `action` and a thin line in
     `action` at 28 %. The lights are decoration: hidden from assistive technology, never in the way of the pointer,
     never a reason to scroll, and every text over them keeps its contrast (DSG-2.1). Under high contrast and forced
     colors there is none, and a lit row or card has a line in `action` around it.
  6. **The finish is that of the application** (UXQ-5). The finer sketch, which the maintainer
     approved on 2026-12-24, is the least it must be, and the finish goes beyond it (DSG-12, UXQ-6). The
     offer and its lights move as UXQ-5.1 says. Under 640 px it stands over the bottom bar, as wide as
     the screen less its margins, with the count on one line in the languages of Ceyx, and each control is 44 px.

## The texts of the finished screens

In the subset of ICU MessageFormat of ENG-3.17.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `home.question` | What do you want to find? | ¿Qué quiere encontrar? | NAV-21.3 |
| `home.question.what` | Folders and dashboards of {name}. | Carpetas y tableros de {name}. | NAV-21.3 |
| `folders.personal` | Personal folder | Carpeta personal | NAV-21.10 |
| `admin.folders.who` | Who has access | Quién tiene acceso | NAV-21.10 |
| `admin.folders.level` | {group}: {level} | {group}: {level} | NAV-21.10 |
| `admin.folders.depth` | Level {level} | Nivel {level} | NAV-21.10 |
| `admin.folders.nobody` | No group | Ningún grupo | NAV-21.10 |
| `admin.health.well` | Everything works | Todo funciona | NAV-21.12 |
| `admin.health.attention` | {count, plural, one {# thing needs attention} other {# things need attention}} | {count, plural, one {# punto necesita atención} many {# puntos necesitan atención} other {# puntos necesitan atención}} | NAV-21.12 |
| `activity.own.what` | Only what you did | Solo lo que hizo usted | NAV-21.13 |
| `signin.panel` | Your company's data, in one place. | Los datos de su empresa, en un solo lugar. | NAV-21.14 |
| `signin.what` | Sign in to see your dashboards. | Inicie sesión para ver sus tableros. | NAV-21.14 |
| `folders.changed` | {count, plural, one {# change in this folder} other {# changes in this folder}} | {count, plural, one {# cambio en esta carpeta} many {# cambios en esta carpeta} other {# cambios en esta carpeta}} | NAV-21.17 |
| `folders.changed.unread` | This folder changed | Esta carpeta cambió | NAV-21.17 |
| `folders.changed.show` | Show | Ver | NAV-21.17 |
| `folders.changed.added` | New | Nuevo | NAV-21.17 |
| `folders.changed.edited` | Changed | Cambió | NAV-21.17 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An administrator at 1 440 px in Administration, People | The logo at the top of the left bar; "Dashboards" with `layout-dashboard`; the top bar with "Administration" and "People", the Search field and the menu | NAV-21.1 |
| 2 | An author at 390 px; More opened | Home, Dashboards, Search, More, of equal width; Favorites, Trash bin and the pinned items; no Administration | NAV-21.2 |
| 3 | Home of an installation with the name "Sales"; without a name | "Folders and dashboards of Sales."; that line absent | NAV-21.3 |
| 4 | "sto", "stor", "store" typed without a rest of 300 ms; then Back | One search, of "store"; "Store margin" with "Store" marked; Back leaves Search | NAV-21.4 |
| 5 | The answer to "sto" arriving after that to "store" | Not shown | NAV-21.4 |
| 6 | The star of a card pressed; the server refuses | Full at once; then empty, with a negative Notice | NAV-21.5 |
| 7 | An entry moved to the trash bin, the pointer left on the Notice for 20 s, then taken away | The Notice stays with "Undo", then leaves; the live region said it once; the focus never went to it | NAV-21.6 |
| 8 | Move: three folders chosen quickly | One `try`, of the last; "Move here" disabled until its answer | NAV-21.7 |
| 9 | A row of the Trash bin at 1 440 and 390 px | The Button "Recover"; an Icon button with that name | NAV-21.8 |
| 10 | Administration, Health at 390 px | The tabs scroll sideways, "Health" in sight; the page does not | NAV-21.9 |
| 11 | Administration, Folders with 10 000 folders, scrolled quickly to the end | No read for the rows passed by; at most 4 at a time for those in view; "sales: Can edit" | NAV-21.10 |
| 12 | Health with all well; with storage read-only and one server that differs | "Everything works"; "2 things need attention" with `triangle-alert` | NAV-21.12 |
| 13 | An administrator opens `/activity` | The request holds `person`; only their own acts | NAV-21.13 |
| 14 | Sign-in at 1 440, 834 and 390 px, with and without a logo, and in high contrast | Two halves; a band and the form; no drawing in high contrast | NAV-21.14 |
| 15 | The choice of the theme through the keyboard | A radio group: the arrows choose and the theme changes at once | NAV-21.15 |
| 16 | Another person adds an item to the open folder and renames one | "2 changes in this folder" and the names of both; no row moved, no focus taken; the count said once | NAV-21.17 |
| 17 | "Show" pressed | The new item with "New" and the renamed one with "Changed", both lit, and dark again after `delay.notice` with their chips; the scroll where it was; the focus on the first of them | NAV-21.17 |
| 18 | The person's own rename; 30 changes of others within 5 s | No offer; one more reading at most, and one offer with their count | NAV-21.17 |
| 19 | The offer closed; then another change; then "Undo" offered by a Notice | Nothing until that change; the offer again; the Notice in its place, then the offer | NAV-21.17 |
| 20 | The open folder deleted by another person | "This folder changed"; "Show" gives what its address answers | NAV-21.17 |
| 21 | The offer at 390 px in Spanish, in both themes, and with reduced motion | The count on one line, and the names cut, over the bottom bar; only its opacity changes | NAV-21.17 |
