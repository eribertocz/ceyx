# 10.4 Screens and navigation (continued): Folders, the menu of an item, its dialogs and the Trash bin

The screens where a person finds, organizes and recovers the items of the library in 0.3.0.
The addresses and the bars are NAV-16; the acts and their answers are CON-16 and CON-17.

## NAV-18 Folders

- **NAV-18.1.** **The tree.** At 1 024 px or more a start column, as wide as the expanded left
  bar, holds the Tree `folders.tree` (DSG-10.3): first the person's own personal folder (icon
  `folder-lock`), then the shared folders at the top, each level in the order `name` of
  CON-16.4. First come the reads of what the screen shows, the folders of the open folder with
  `parent`. Then every page of `GET /folders` is read behind, one after the other, and kept for
  the visit, so a level opens without a read. That work never keeps a press waiting (PRF-3.26) and
  stops when the person leaves Folders; what was read is kept, and the rest goes on at the return.
  A folder opened in the tree before its folders are known asks for them at once with `parent`;
  until they are known it keeps the mark of a level that opens. At the top, which no `parent`
  asks for, the pages are what the screen shows. Without a tree, below the top, the pages are not
  read. After an act of the
  person, the folders the act touched are read again. An event `library_changed` marks the folder it
  names, and `resync` marks all: what is marked is read again the next time the person opens a
  folder, and nothing on the screen changes by itself; for the open folder, NAV-21.17. A personal
  folder of another person is not in it (ROL-9.6; NAV-15.4 lists them). Choosing a folder opens its address; the open folder is
  the selected item, and its ancestors are expanded. Under 1 024 px there is no tree: the
  folders of the open folder are the first rows of its list, and the Breadcrumb leads up.
  From 0.5.0 the arrow of a folder with folders in it is easy to see and to press: `chevron-right`
  in the color of its text, in a square of its own of at least 32 px, 44 px where the pointer is
  coarse, with its own hover, apart from that of the row. Pressing it opens or closes the level and
  never opens the folder. The arrow turns and the level opens with a transition of UXQ-5; with
  reduced motion both change at once. A thin line, in the color of the borders, joins the folders of
  one level, for decoration.
- **NAV-18.2.** **The open folder.** The `h1` is the name of the open folder, or
  `screen.folders` at the top; under it the Breadcrumb `component.breadcrumb` from
  `screen.folders` to the open folder. Then a toolbar: the Button `folders.new_folder` (icon
  `folder-plus`) when the folder's `may` holds `folders`, and at the top for an administrator
  (ROL-9.4); the Button `folders.import` (icon `file-up`) when its `may` holds `create`; and the
  Segmented control `folders.view` (`folders.view.list`, `folders.view.cards`), list by
  default, kept for the visit and nowhere else (NAV-12.3). At the end of the tree, or of the
  toolbar under 1 024 px, the Link `screen.trash` (icon `trash-2`) to `/trash`, for a person
  whose capabilities hold `delete`.
- **NAV-18.3.** **The list.** The folders directly in the open folder, from the tree, then its
  entries from `GET /entries` with `folder`, in pages, with "Load more". As a List with columns
  `folders.list` (NAV-12.3): name with the icon of its kind, kind, last published
  (the date and who, whose text enters with `publish`, or `folders.never_published`) and the mark
  `folders.reviewed` (icon `badge-check`) of an entry with `endorsed`; the count of broken
  references is absent until CON-16.17 enters. The headers name and last published sort, with
  `order` `name` (the default) and `changed`; a folder row stays first, by name. As cards, each
  card shows what NAV-17.2 says. The name of a folder is a Link to its address; the name of an
  entry is text. With nothing in it: `folders.empty`, and, when the folder's `may` holds
  `create`, the Button `folders.import`.
- **NAV-18.4.** **The menu of an item.** Each row and each card has a Menu button (icon
  `ellipsis`, named `item.menu` with the name). Shift+F10 or the Menu key on a row opens it too.
  Its items, in this order, each present only when the item's `may` holds its action and its act
  exists in the version (ROL-9.1):

| Item | Action | For |
|---|---|---|
| `item.favorite.add` or `item.favorite.remove` | `favorites` | Both |
| `item.pin.add` or `item.pin.remove` | `favorites` | Both; with 20 pinned, `item.pin.add` is disabled with the tooltip `item.pin.full` |
| `item.rename` | `organize`; for a folder `folders` on its parent | Both |
| `item.tags` | `organize` | An entry |
| `item.move` | `organize`; for a folder `folders` on its parent | Both |
| `item.access` | `grant` | A shared folder |
| `item.endorse` or `item.endorse.remove` | `endorse` | A dashboard |
| `item.delete` | `delete`; for a folder `folders` on its parent | Both |

  A separator stands before `item.rename` and before `item.delete`. Adding or removing a
  favorite or a pin sends `PATCH /me` with the whole list changed (CON-19.5) and says
  `item.favorite.added`, `item.favorite.removed`, `item.pin.added` or `item.pin.removed` in the
  polite live region. `item.endorse` and `item.endorse.remove` send their act at once and say
  `item.endorsed` or `item.endorse.removed`; the other items open their dialog (NAV-19).
- **NAV-18.5.** **States.** The tree and the list have the Loading, Empty and Error states of
  DSG-6; a failed read shows `common.retry` in its own place, and the other part stays usable.
- **NAV-18.6.** **The phone.** Under 640 px the cards are one column, the List with columns shows
  the name with the kind under it, the toolbar keeps its Buttons as Icon buttons with their
  tooltips, and the Breadcrumb is the Link to the parent (DSG-10.3).
- **NAV-18.7.** **Keyboard.** Tab reaches the tree, the toolbar, the list or the cards, in that
  order; inside the tree and the list the keys are those of DSG-10.3. Opening a folder moves the
  focus to its `h1`.

## NAV-19 The dialogs of an item

- **NAV-19.1.** **What every dialog does.** A Dialog of DSG-10.3, titled with its act and the
  name of the item. Its Primary Button names the act; `dialog.cancel` and Escape close it
  without sending anything. While the act is sent, the Primary Button is in its loading state
  and a second press does nothing. Done, the dialog closes, the focus goes back to the menu
  button of the item, or to the item when it moved or was created, and the polite live region
  says what was done. Refused, the dialog stays open with the text of the code (ERR-5.10) under
  the field it names, else at its top; a refusal because the item changed meanwhile reads the
  item again, so the next try names its new `identity`.
- **NAV-19.2.** **New folder.** The Text field `dialog.name` and the Primary Button
  `dialog.folder.create`; sends `create_folder` with the open folder as `parent`. Done, the
  tree and the list show the folder, and it says `dialog.folder.created`.
- **NAV-19.3.** **Rename.** The Text field `dialog.name` with the current name, and the Primary
  Button `dialog.rename.confirm`. For an entry it sends `rename` with its current `description`
  unchanged; for a folder `rename_folder`. Done: `dialog.renamed`.
- **NAV-19.4.** **Tags.** The tags of the entry as a `list`, each with an Icon button
  `dialog.tags.remove` (icon `x`); the Text field `dialog.tags.new` and the Button
  `dialog.tags.add`, which adds its text, its spaces at both ends removed, when it is 1 to 50
  characters and not already there (CNV-4). With 20 tags the field is disabled, with the line
  `dialog.tags.full` under it. The Primary Button `dialog.tags.save` sends `set_tags` with the
  whole list. Done: `dialog.tags.saved`.
  The dialog opens with the focus on the field, or on its first control while the field is
  disabled.
- **NAV-19.5.** **Move.** A Tree of the folders, as NAV-18.1, without the item itself and, for a
  folder, without the folders under it. When the folder
  chosen is not the current one and its `may` holds the action of the move (NAV-18.4), the act is
  sent with `try` (CON-17.4) and the dialog shows what it would change (NAV-19.7, NAV-21.7);
  otherwise the line `dialog.move.not_allowed` is under the tree. The Primary Button
  `dialog.move.confirm` sends the act without `try`. Done: `dialog.moved`.
- **NAV-19.6.** **Who can view, edit and manage** (ROL-3.7). A List with columns of the folder's
  `effective` (CON-17.8): group, level (`access.level.*`) and where it comes from (`access.here`,
  or `access.from` with the name of that folder). Under it the folder's own `grants`, each a row
  with its group, a Select of the level and an Icon button `access.remove`; then the Text field
  `access.group`, a Select `access.level` and the Button `access.add`. At 100 grants the field is
  disabled with `access.full`. Any change to the list sends `set_grants` with
  the whole list and `try`, and shows what it would change (NAV-19.7, NAV-21.7); the Primary
  Button `dialog.access.confirm` sends it without `try`. Done: `dialog.access.saved`.
- **NAV-19.7.** **See before doing** (CON-17.4). The answer of `try`, `ceyx.access_preview`, is shown in the
  dialog, above its Buttons, as three lists, each with its heading and only when it has rows:
  `preview.gain` (only `after`), `preview.lose` (only `before`) and `preview.change` (both). A
  row is the group, the name of the folder or entry, and its levels (`access.level.*`, and
  `preview.levels` for a change). With `changes_omitted`, the line `preview.omitted`. With no
  change, the line `preview.none`. The polite live region says the headings with their counts.
- **NAV-19.8.** **Delete.** The text `dialog.delete.entry` or, for a folder,
  `dialog.delete.folder`, and the Primary Button `dialog.delete.confirm`; it sends `delete` or
  `delete_folder` (CON-17.7). Done, the item leaves the list and it says `dialog.deleted`, with
  the Button `dialog.deleted.undo`, which sends the recovery (NAV-20.3).
- **NAV-19.9.** **Import.** The File chooser of DSG-10.3 with the kind and the largest size of
  EXP-7, the line `dialog.import.into` with the open folder, and the Primary Button
  `dialog.import.confirm`, enabled once a file is chosen. It sends `POST /entries` with the file
  (EXP-7.8). Done, the place of the new entry opens (NAV-16.3) and it says
  `dialog.imported`. Refused, the text of the code is under the File chooser.
- **NAV-19.10.** **The phone.** Under 640 px every dialog opens as a sheet (DSG-10.4), and the
  List with columns of NAV-19.6 shows the group with the level under it.

## NAV-20 The Trash bin

- **NAV-20.1.** **The screen.** `/trash`: the `h1` `screen.trash` and the line `trash.intro`,
  then two sections, each an `h2` with a List with columns in pages and "Load more":
  `trash.folders`, from `GET /folders` with `trash`, and `trash.entries`, from
  `GET /entries` with `trash`. A section with no row is absent; with no row in both, the one line
  `trash.empty`.
- **NAV-20.2.** **A row.** Name with the icon of its kind; where it was (the name of the folder
  of `trash.from`, read as in NAV-17.2; `trash.with` with the name of the folder deleted when
  the entry was deleted with it; `trash.from_gone` when that folder no longer exists); deleted
  (`trash.since`) and removed for good (`trash.until`), each a date in the person's format
  (DSG-4.12).
- **NAV-20.3.** **Recover.** The menu of a row holds only `item.recover` (icon `undo-2`), when
  its `may` holds `delete` (ROL-9.5); it sends `recover` or `recover_folder` (CON-17.7) at once.
  Done, the row leaves the list, and the polite live region says `trash.recovered` with the Link
  `trash.recovered.show` to its place (NAV-16.3); a folder recovered with its content takes its
  entries out of the list too. Refused, a negative Notice with the text of the code.
- **NAV-20.4.** **States, phone and keyboard.** As NAV-18.5, NAV-18.6 and NAV-18.7; under 640 px
  a row shows its name with the date it is removed under it.

## The texts of Folders, the menu of an item, its dialogs and the Trash bin

In the subset of ICU MessageFormat of ENG-3.17. The texts of the codes are those of ERR-5.10.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `folders.tree` | Folder tree | Árbol de carpetas | NAV-18.1 |
| `folders.top` | Top level | Nivel superior | NAV-17.2 |
| `folders.new_folder` | New folder | Nueva carpeta | NAV-18.2 |
| `folders.import` | Import | Importar | NAV-18.2 |
| `folders.view` | Show as | Mostrar como | NAV-18.2 |
| `folders.view.list` | List | Lista | NAV-18.2 |
| `folders.view.cards` | Cards | Tarjetas | NAV-18.2 |
| `folders.list` | Contents of {name} | Contenido de {name} | NAV-18.3 |
| `folders.name` | Name | Nombre | NAV-18.3 |
| `folders.kind` | Kind | Tipo | NAV-18.3 |
| `folders.last_published` | Last published | Última publicación | NAV-18.3 |
| `folders.never_published` | Not published | Sin publicar | NAV-18.3 |
| `folders.reviewed` | Reviewed | Revisado | NAV-18.3 |
| `folders.empty` | This folder is empty. | Esta carpeta está vacía. | NAV-18.3 |
| `item.menu` | Actions for {name} | Acciones para {name} | NAV-18.4 |
| `item.favorite.add` | Add to favorites | Agregar a favoritos | NAV-18.4 |
| `item.favorite.remove` | Remove from favorites | Quitar de favoritos | NAV-18.4 |
| `item.favorite.added` | {name} added to favorites. | {name} se agregó a favoritos. | NAV-18.4 |
| `item.favorite.removed` | {name} removed from favorites. | {name} se quitó de favoritos. | NAV-18.4 |
| `item.pin.add` | Pin to the side bar | Fijar en la barra lateral | NAV-18.4 |
| `item.pin.remove` | Unpin | Dejar de fijar | NAV-18.4 |
| `item.pin.full` | You can pin up to 20 items. Unpin one first. | Puede fijar hasta 20 elementos. Primero deje de fijar uno. | NAV-18.4 |
| `item.pin.added` | {name} pinned. | {name} se fijó. | NAV-18.4 |
| `item.pin.removed` | {name} unpinned. | {name} dejó de estar fijado. | NAV-18.4 |
| `item.rename` | Rename | Cambiar el nombre | NAV-18.4 |
| `item.tags` | Tags | Etiquetas | NAV-18.4 |
| `item.move` | Move | Mover | NAV-18.4 |
| `item.access` | Who can view, edit and manage | Quién puede ver, editar y administrar | NAV-18.4 |
| `item.endorse` | Mark as reviewed | Marcar como revisado | NAV-18.4 |
| `item.endorse.remove` | Remove the reviewed mark | Quitar la marca de revisado | NAV-18.4 |
| `item.endorsed` | {name} marked as reviewed. | {name} se marcó como revisado. | NAV-18.4 |
| `item.endorse.removed` | The reviewed mark of {name} was removed. | Se quitó la marca de revisado de {name}. | NAV-18.4 |
| `item.delete` | Move to the trash bin | Mover a la papelera | NAV-18.4 |
| `item.recover` | Recover | Recuperar | NAV-20.3 |
| `dialog.cancel` | Cancel | Cancelar | NAV-19.1 |
| `dialog.name` | Name | Nombre | NAV-19.2 |
| `dialog.folder.title` | New folder in {name} | Nueva carpeta en {name} | NAV-19.2 |
| `dialog.folder.create` | Create the folder | Crear la carpeta | NAV-19.2 |
| `dialog.folder.created` | Folder {name} created. | Se creó la carpeta {name}. | NAV-19.2 |
| `dialog.rename.title` | Rename {name} | Cambiar el nombre de {name} | NAV-19.3 |
| `dialog.rename.confirm` | Rename | Cambiar el nombre | NAV-19.3 |
| `dialog.renamed` | Renamed to {name}. | El nuevo nombre es {name}. | NAV-19.3 |
| `dialog.tags.title` | Tags of {name} | Etiquetas de {name} | NAV-19.4 |
| `dialog.tags.new` | New tag | Nueva etiqueta | NAV-19.4 |
| `dialog.tags.add` | Add | Agregar | NAV-19.4 |
| `dialog.tags.remove` | Remove the tag {name} | Quitar la etiqueta {name} | NAV-19.4 |
| `dialog.tags.full` | An item has at most 20 tags. | Un elemento tiene como máximo 20 etiquetas. | NAV-19.4 |
| `dialog.tags.save` | Save the tags | Guardar las etiquetas | NAV-19.4 |
| `dialog.tags.saved` | Tags of {name} saved. | Se guardaron las etiquetas de {name}. | NAV-19.4 |
| `dialog.move.title` | Move {name} | Mover {name} | NAV-19.5 |
| `dialog.move.confirm` | Move here | Mover aquí | NAV-19.5 |
| `dialog.move.not_allowed` | You cannot move it into this folder. | No puede moverlo a esta carpeta. | NAV-19.5 |
| `dialog.moved` | {name} moved to {folder}. | {name} se movió a {folder}. | NAV-19.5 |
| `dialog.access.title` | Who can view, edit and manage {name} | Quién puede ver, editar y administrar {name} | NAV-19.6 |
| `dialog.access.confirm` | Apply the change | Aplicar el cambio | NAV-19.6 |
| `dialog.access.saved` | Access to {name} changed. | Se cambió el acceso a {name}. | NAV-19.6 |
| `access.group` | Group | Grupo | NAV-19.6 |
| `access.level` | Level | Nivel | NAV-19.6 |
| `access.source` | From | Desde | NAV-19.6 |
| `access.level.view` | Can view | Puede ver | NAV-19.6 |
| `access.level.edit` | Can edit | Puede editar | NAV-19.6 |
| `access.level.manage` | Can manage | Puede administrar | NAV-19.6 |
| `access.here` | This folder | Esta carpeta | NAV-19.6 |
| `access.from` | From {name} | Desde {name} | NAV-19.6 |
| `access.add` | Add the group | Agregar el grupo | NAV-19.6 |
| `access.remove` | Remove the group {name} | Quitar el grupo {name} | NAV-19.6 |
| `access.full` | A folder has at most 100 grants. | Una carpeta tiene como máximo 100 permisos. | NAV-19.6 |
| `preview.gain` | {count, plural, one {# group gains access} other {# groups gain access}} | {count, plural, one {# grupo obtiene acceso} many {# grupos obtienen acceso} other {# grupos obtienen acceso}} | NAV-19.7 |
| `preview.lose` | {count, plural, one {# group loses access} other {# groups lose access}} | {count, plural, one {# grupo pierde el acceso} many {# grupos pierden el acceso} other {# grupos pierden el acceso}} | NAV-19.7 |
| `preview.change` | {count, plural, one {# group changes level} other {# groups change level}} | {count, plural, one {# grupo cambia de nivel} many {# grupos cambian de nivel} other {# grupos cambian de nivel}} | NAV-19.7 |
| `preview.levels` | {before} to {after} | De {before} a {after} | NAV-19.7 |
| `preview.omitted` | And {count, plural, one {# more change} other {# more changes}} not listed. | Y {count, plural, one {# cambio más que no se muestra} many {# cambios más que no se muestran} other {# cambios más que no se muestran}}. | NAV-19.7 |
| `preview.none` | No one gains or loses access. | Nadie obtiene ni pierde acceso. | NAV-19.7 |
| `dialog.delete.title` | Move {name} to the trash bin? | ¿Mover {name} a la papelera? | NAV-19.8 |
| `dialog.delete.entry` | It can be recovered from the trash bin until it is removed for good. | Se puede recuperar desde la papelera hasta que se elimine definitivamente. | NAV-19.8 |
| `dialog.delete.folder` | The folder and everything in it go to the trash bin, and can be recovered together until they are removed for good. | La carpeta y todo su contenido van a la papelera, y se pueden recuperar juntos hasta que se eliminen definitivamente. | NAV-19.8 |
| `dialog.delete.confirm` | Move to the trash bin | Mover a la papelera | NAV-19.8 |
| `dialog.deleted` | {name} moved to the trash bin. | {name} se movió a la papelera. | NAV-19.8 |
| `dialog.deleted.undo` | Undo | Deshacer | NAV-19.8 |
| `dialog.import.title` | Import a dashboard file | Importar un archivo de tablero | NAV-19.9 |
| `dialog.import.into` | Into {name} | En {name} | NAV-19.9 |
| `dialog.import.confirm` | Import | Importar | NAV-19.9 |
| `dialog.imported` | {name} imported as a draft. | {name} se importó como borrador. | NAV-19.9 |
| `trash.intro` | Deleted items stay here for a time and can be recovered. Then they are removed for good. | Los elementos eliminados quedan aquí un tiempo y se pueden recuperar. Después se eliminan definitivamente. | NAV-20.1 |
| `trash.folders` | Folders | Carpetas | NAV-20.1 |
| `trash.entries` | Dashboards and other items | Tableros y otros elementos | NAV-20.1 |
| `trash.empty` | Nothing is in the trash bin. | No hay nada en la papelera. | NAV-20.1 |
| `trash.where` | Where it was | Dónde estaba | NAV-20.2 |
| `trash.with` | Deleted with {name} | Eliminado con {name} | NAV-20.2 |
| `trash.from_gone` | A folder that no longer exists | Una carpeta que ya no existe | NAV-20.2 |
| `trash.since` | Deleted | Eliminado | NAV-20.2 |
| `trash.until` | Removed for good on | Se elimina definitivamente el | NAV-20.2 |
| `trash.recovered` | {name} recovered. | {name} se recuperó. | NAV-20.3 |
| `trash.recovered.show` | Show it | Mostrarlo | NAV-20.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An author with a personal folder and two shared folders at the top, at 1 440 px | The tree: the personal folder first, then the two by name; no personal folder of anyone else | NAV-18.1 |
| 2 | Opening a folder three levels down; then Arrow right on a closed folder of the tree | Its ancestors expanded and it selected; once every folder is read, the level opens without a request | NAV-18.1 |
| 2a | A library of 10 000 folders: the address of a folder opened, and a press while the pages are read; then another screen, and Folders again | The folders of the open folder before the second page of all; the press answered as PRF-3.26 says; no page asked for on the other screen; at the return, no page read twice | NAV-18.1 |
| 2b | Arrow right in the tree on a folder whose folders are not known yet | One request with its `parent` before the next page; its folders under it, or its mark gone when it has none | NAV-18.1 |
| 2c | A folder below the top at 900 px | No page of all the folders is asked for | NAV-18.1 |
| 2d | Another person renames a folder of the tree; the person then opens a folder | Nothing changes until then; the new name after it, and only the folder named by the event is read again, or every page when it is at the top | NAV-18.1 |
| 3 | The same folder at 900 px | No tree; its folders first in the list; the Breadcrumb | NAV-18.1, NAV-18.2 |
| 4 | A folder whose `may` holds `view` only | No "New folder", no "Import"; the menu of its entries holds only the favorite and the pin | NAV-18.2, NAV-18.4 |
| 5 | 60 entries in a folder | 50 rows and "Load 50 more"; after it, 60; no new history step | NAV-18.3, NAV-16.1 |
| 6 | Sorting by "Last published" | `order=changed`; the folder rows stay first, by name | NAV-18.3 |
| 7 | An entry with `endorsed` | The mark "Reviewed" with its icon and its text | NAV-18.3 |
| 8 | 20 items pinned; the menu of a 21st | "Pin to the side bar" disabled with its tooltip | NAV-18.4 |
| 9 | "Add to favorites" | One `PATCH /me` with the whole list; "… added to favorites." in the polite live region | NAV-18.4 |
| 10 | "Rename" and Escape; "Rename" with a name taken | Nothing sent; the text of `CYX_LIB_NAME_TAKEN` under the name, the dialog open | NAV-19.1, NAV-19.3 |
| 11 | Rename of an entry with a description | `rename` with the new name and the description unchanged | NAV-19.3 |
| 12 | A 21st tag; a tag typed twice with another case | The field disabled with "An item has at most 20 tags."; the second not added | NAV-19.4 |
| 13 | Move into a folder where `finance` has `view`, then Move here | `try` first: "1 group gains access", `finance`, "Can view"; then the act without `try`; the entry in its new folder | NAV-19.5, NAV-19.7 |
| 14 | Move of a folder | Neither it nor the folders under it can be chosen | NAV-19.5 |
| 15 | Who can view, edit and manage: a group added, checked, then its level changed | `try` sent again; "Apply the change" disabled until its answer | NAV-19.6 |
| 16 | A preview with 1 000 changes and `changes_omitted` 12 | "And 12 more changes not listed." | NAV-19.7 |
| 17 | Delete of a folder, then Undo | `delete_folder`; then `recover_folder`; the folder and its content back | NAV-19.8, NAV-20.3 |
| 18 | Import of a file into a folder | `POST /entries`; the place of the new entry; "… imported as a draft." | NAV-19.9 |
| 19 | The Trash bin with a folder deleted with 3 entries, and one entry deleted alone | "Folders": the folder; "Dashboards and other items": 4 rows, 3 with "Deleted with …" | NAV-20.1, NAV-20.2 |
| 20 | Recover of the folder | The folder row and its 3 entries leave; "… recovered." with "Show it" | NAV-20.3 |
| 21 | An empty trash bin | One line "Nothing is in the trash bin."; no section | NAV-20.1 |
| 22 | Any dialog at 390 px | A sheet from the bottom | NAV-19.10 |
