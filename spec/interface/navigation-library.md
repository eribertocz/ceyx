# 10.4 Screens and navigation (continued): the addresses, the bars and Home of 0.3.0

The addresses of every screen of 0.3.0, the bars of the frame of 0.3.0, what an item of a list
leads to while no dashboard can be opened, and Home with its search results. Folders, the menu
of an item, its dialogs and the Trash bin are in
[`navigation-folders.md`](navigation-folders.md); Administration in
[`navigation-administration.md`](navigation-administration.md).

## NAV-16 The addresses and the bars of 0.3.0

- **NAV-16.1.** **The addresses of 0.3.0.** Besides those of NAV-1.7:

| Address | Screen |
|---|---|
| `/?search=<text>` | Home with the results of a search (NAV-17.3) |
| `/folders` | Folders, at the top of the tree (NAV-18.1) |
| `/folders/<folder>` | Folders, with that folder open |
| `/folders/<folder>?item=<entry>` | The place of an entry (NAV-16.3) |
| `/trash` | The Trash bin (NAV-20) |
| `/admin`, `/admin/<area>`, `/activity` | NAV-15.1, NAV-15.7 |

  `<folder>` and `<entry>` are the `id` of the item and `<text>` the search text, each
  percent-encoded as RFC 3986 says. A folder or an entry the person may not view, one in the
  trash bin and one that does not exist answer `CYX_LIB_NOT_FOUND`, and the screen is the notice
  screen "Not found", one screen for all three (NAV-1.3). `/trash` is "Not found" for a person
  whose capabilities do not hold `delete` (ROL-2.5). Opening a folder, a place or a search adds
  a step to the history; sorting a list, choosing list or cards and "Load more" do not
  (NAV-8.2).
  `<area>` is one of `folders`, `people`, `library`, `activity` and `health` (NAV-15.3 to
  NAV-15.8); any other is "Not found". A `search` that is empty, starts or ends with a space or
  is longer than 200 characters opens Home without a search. A parameter that a screen does not
  read is left aside. A place whose entry is not in the folder of its address is "Not found".
- **NAV-16.2.** **The bars of 0.3.0.** At 640 px or more the left bar holds, in this order, Home
  (`screen.home`, a Link to `/`), Folders (`screen.folders`, icon `folder`, a Link to
  `/folders`), Favorites (`home.favorites`, icon `star`, a Link to `/#favorites`, the section
  of Home, whose heading takes the focus) and Administration (NAV-15.1), then the pinned items
  (NAV-16.4). The top bar holds the logo, the search field of NAV-17.3 and the person's menu:
  Preferences, `screen.activity` (NAV-15.7), Help, Keyboard shortcuts and Sign out, in that
  order. Under 640 px the bottom bar holds Home, Search (`frame.search`, icon `search`) and More;
  the top bar has no search field, and Search opens Home with the focus in its search field.
  More holds Folders, Favorites, Administration and the pinned items, in that order. The item
  of the screen shown has `aria-current="page"`. The Trash bin is not an item of the bars: it is
  reached from Folders (NAV-18.2). Every other item of NAV-2.1 and NAV-2.3 is absent
  (NAV-2.7).
- **NAV-16.3.** **What an entry leads to in 0.3.0.** No dashboard can be opened in 0.3.0
  (RDM-4.1). A favorite entry, a pinned entry and a search result lead to the place of the
  entry, `/folders/<its folder>?item=<id>`: Folders opens at its folder, reads the entry with
  `GET /entries/{entry}`, and draws its row first, above the list, selected, with the focus on
  it; the list under it does not repeat it. Its menu (NAV-18.4) is the way to act on it. A
  favorite or pinned folder leads to `/folders/<id>`. Nothing leads to a screen that does not
  exist.
- **NAV-16.4.** **The pinned items.** Under the items of NAV-16.2, after a separator, a `list`
  named `frame.pinned` of the items of `pinned` (CON-19.5), in the person's order, each a Link
  with the icon of its kind (`folder`, `folder-lock` for a personal folder,
  `layout-dashboard`) and its name, to its address (NAV-16.3). In the collapsed bar each shows
  its icon, with its name as its tooltip. While they are read, one skeleton row per item
  (DSG-6.3); an item answered `CYX_LIB_NOT_FOUND` is left out without notice (NAV-2.6); when a
  read fails otherwise, the list is one line, `frame.pinned.error`, and an Icon button
  `common.retry`.
- **NAV-16.5.** **A read tried again after the limit** (ADM-5.2). A read answered
  `CYX_ADM_TOO_MANY_REQUESTS` keeps its place in the Loading state while the browser waits as
  PRF-5.2 says, and the polite live region (NAV-6.9) says `frame.retrying` once, with the whole
  seconds to wait, rounded up. When the second read succeeds nothing more is said; when it
  fails, the place shows the Error state with the text of its code and `common.retry`. A write
  over the limit is never sent again by itself: its dialog shows the text of
  `CYX_ADM_TOO_MANY_REQUESTS` (ERR-5.10), and the person sends it again.

## NAV-17 Home and the search results of 0.3.0

- **NAV-17.1.** **Its parts in 0.3.0.** Home shows, in this order, the `h1` `screen.home`
  (visually hidden, NAV-6.6), the search field (NAV-17.3) and the section Favorites
  (NAV-17.2). The sections "Recent", "Shared with me" and "To repair" of NAV-12.1 are absent
  until their rules enter. The text `home.empty` of 0.2.0 is not shown.
- **NAV-17.2.** **Favorites.** The `h2` `home.favorites`, with the `id` `favorites`, then the
  items of `favorites` (CON-19.5) in the person's order, as Cards in a grid: in each, the icon of
  its kind, its name as the heading and a Link to its address (NAV-16.3), its place under it
  (the name of its folder, read with `GET /folders/{folder}` once per folder shown; for a folder
  at the top, `folders.top`) and its menu button (NAV-18.4). A card shows no thumbnail until
  NAV-12.4 enters. The first 20 are shown, and "Load more" (DSG-10.3) adds the next 20. An item
  answered `CYX_LIB_NOT_FOUND` is left out without a count (NAV-12.2). With none:
  `home.favorites.empty`. While read: four skeleton cards; on a failure: the Error state with
  `common.retry`.
- **NAV-17.3.** **Search.** The Search field `search.label`, on Home across the content and in
  the top bar on every screen with a frame. Enter with a text of 1 to 200 characters, its spaces
  at both ends removed, opens `/?search=<text>`; Enter with no text does nothing. On that
  address the field holds the text, and in place of the sections Home shows the `h2`
  `search.results` and a List with columns of the answer of `POST /search` (CON-16.5): name with
  the icon of its kind, kind (`kind.*`), folder (its name, read as in NAV-17.2) and last
  published (as NAV-18.3 says it, or `folders.never_published`), in the order of the answer,
  with "Load more" for the next page. The polite live region says `search.count` when a page
  arrives. Choosing a row leads to its place (NAV-16.3). With no result:
  `search.empty`, and the Link `search.back` to `/`. Escape in the field clears it and, on the
  results, opens `/`.
- **NAV-17.4.** **The phone.** Under 640 px the cards of Favorites are one column and the List
  with columns of the results shows the name with the folder under it; kind and last published
  are left out.

## The texts of the addresses, the bars and Home of 0.3.0

In the subset of ICU MessageFormat of ENG-3.17. The texts of the codes are those of ERR-5.10.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `screen.folders` | Folders | Carpetas | NAV-16.2 |
| `screen.trash` | Trash bin | Papelera | NAV-20.1 |
| `frame.search` | Search | Buscar | NAV-16.2 |
| `frame.pinned` | Pinned | Fijados | NAV-16.4 |
| `frame.pinned.error` | Pinned items could not be loaded. | No se pudieron cargar los elementos fijados. | NAV-16.4 |
| `frame.retrying` | Too many requests at once. Trying again in {seconds, plural, one {# second} other {# seconds}}. | Demasiadas solicitudes a la vez. Se volverá a intentar en {seconds, plural, one {# segundo} many {# segundos} other {# segundos}}. | NAV-16.5 |
| `home.favorites` | Favorites | Favoritos | NAV-17.2 |
| `home.favorites.empty` | No favorites yet. Add one from the menu of a folder or a dashboard. | Aún no tiene favoritos. Agregue uno desde el menú de una carpeta o de un tablero. | NAV-17.2 |
| `search.label` | Search the library | Buscar en la biblioteca | NAV-17.3 |
| `search.results` | Results for “{text}” | Resultados para «{text}» | NAV-17.3 |
| `search.count` | {count, plural, one {# result} other {# results}} shown | {count, plural, one {# resultado mostrado} many {# resultados mostrados} other {# resultados mostrados}} | NAV-17.3 |
| `search.empty` | Nothing matches “{text}”. Check the spelling or search for fewer words. | Nada coincide con «{text}». Revise la ortografía o busque menos palabras. | NAV-17.3 |
| `search.back` | Back to Home | Volver al inicio | NAV-17.3 |
| `kind.folder` | Folder | Carpeta | NAV-17.3 |
| `kind.dashboard` | Dashboard | Tablero | NAV-17.3 |
| `kind.pattern` | Pattern | Patrón | NAV-17.3 |
| `kind.library_panel` | Library panel | Panel de biblioteca | NAV-17.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | `/folders/f9` for a folder the person may not view, one in the trash bin and one that does not exist | The same notice screen "Not found" for the three | NAV-16.1, NAV-1.3 |
| 2 | A Reader opens `/trash` | The notice screen "Not found" | NAV-16.1 |
| 3 | Opening a folder, then sorting its list and choosing cards; then Back | Back returns to the screen before the folder: sorting and cards added no step | NAV-16.1, NAV-8.2 |
| 4 | An author at 1 440 px, then at 390 px | The left bar Home, Folders, Favorites; no Model, no Administration; at 390 px the bottom bar Home, Search, More, and More holds Folders and Favorites | NAV-16.2, NAV-2.7 |
| 5 | A pinned dashboard chosen in the bar | `/folders/<its folder>?item=<id>`: its row first, selected, focused, not repeated in the list | NAV-16.3 |
| 6 | Three pinned items, one of them no longer visible | Two Links; no notice | NAV-16.4, NAV-2.6 |
| 7 | The read of Favorites answered `CYX_ADM_TOO_MANY_REQUESTS` with 3 seconds, then 200 | Skeleton cards; "Trying again in 3 seconds" said once; the cards; nothing more said | NAV-16.5 |
| 8 | The same, and the second read also refused | The Error state with the text of the code and "Retry" | NAV-16.5, PRF-5.2 |
| 9 | Rename refused with `CYX_ADM_TOO_MANY_REQUESTS` | The dialog stays and shows the text of the code; nothing is sent again by itself | NAV-16.5 |
| 10 | Home of a person with 23 favorites | 20 cards, then "Load 3 more"; no "Recent", no "Shared with me", no "To repair" | NAV-17.1, NAV-17.2 |
| 11 | Home with no favorites | "No favorites yet…" in `text-muted`, not as an error | NAV-17.2, DSG-6.4 |
| 12 | "  sales " and Enter in the top bar of Preferences | `/?search=sales`; the field holds "sales"; the results in a List with columns | NAV-17.3 |
| 13 | A search with no result; then Escape in the field | "Nothing matches…" and "Back to Home"; then `/` | NAV-17.3 |
| 14 | The results at 390 px | Each row the name with its folder under it | NAV-17.4 |
