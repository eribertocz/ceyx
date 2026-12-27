# 10.4 Navigation (continued): the Administration screen and one's own activity

The screens of the areas of Administration of 0.3.0 (ADM-3.4) and the screen where a person
reads their own activity. Their routes are in
[`contracts/administration-routes.md`](../contracts/administration-routes.md); the screens of
the library a person uses every day are in their own chapter.

## NAV-15 Administration

- **NAV-15.1.** **Addresses.** The areas of 0.3.0 are at `/admin/folders`, `/admin/people`,
  `/admin/library`, `/admin/activity` and `/admin/health`; `/admin` opens the first of these the
  person may see, in that order. An area the person's capabilities do not hold (ADM-3.1) answers
  the notice screen "Not found" (NAV-1.3), like any address that does not exist. The item
  `screen.administration` of the left bar (icon `shield`) opens `/admin` and is present only
  when the capabilities hold at least one area.
- **NAV-15.2.** **The frame of the areas.** Inside the frame (NAV-2), the `h1`
  `screen.administration`, then a `navigation` landmark named `admin.areas`: at 1 024 px or more
  a list of Links at the start side, one per area the person may see, the open one with
  `aria-current="page"`; under 1 024 px a Select of the same areas above the content, which
  changes the address. The open area has an `h2` with its name.
- **NAV-15.3.** **Folders** (ADM-3.5). The Tree of every folder at the start side (under
  1 024 px above the list), the open folder's items as a List with columns (name, kind, last
  published), and the menu of an item and its dialogs as in the Folders screen, with the rights
  of an administrator. A change of grants shows "see before doing" first (ADM-1.3), with the
  dialog and the texts of the Folders screen. The Tree holds the person's own personal folder,
  the shared folders, then the personal folders of everyone else in the order of `GET
  /admin/personal_folders`, each with the icon `folder-lock`.
- **NAV-15.4.** **People** (ADM-3.7). A List with columns of `GET /admin/people`: name with the
  e-mail under it, role, groups, last sign-in, sessions alive; sorted by name (the default) or by
  last sign-in from its header; "Load more" (DSG-10.3) for the next page. The menu of a row
  (icon `ellipsis`, named `admin.people.menu` with the name) holds `admin.people.sessions`, a
  Dialog with the person's sessions as in NAV-14.5, each with `preferences.sessions.end`;
  `admin.people.activity`, which opens Activity filtered by that person; and
  `admin.people.forget`, an `alertdialog` that says `admin.people.forget.what` and acts only by
  its Button `admin.people.forget.confirm`. Under the list, the section
  `admin.people.personal_folders`: a List with columns of `GET /admin/personal_folders` (owner,
  last used, and the mark `admin.people.unused`), each with the menu item
  `admin.people.reassign`, a Dialog that lists the people with a Search field and a List with
  columns whose rows are chosen, and the Button `admin.people.reassign.confirm`.
  - A person is shown by `name`, else `email`, else the `subject` of `id`, everywhere in
    Administration.
  - The Dialog of reassign lists every person but the present owner, in pages with "Load more".
    Enter in its Search field reads the pages left and keeps the people whose name or e-mail
    contains the text, without regard to case or accents; none is `common.no_results`. The
    first cell of a row is a Checkbox labeled with the person; choosing one replaces the one
    chosen before. Until one is chosen the Button is disabled and reads `admin.people.reassign`.
  - The Dialog of sessions has the title `admin.people.sessions`; with none it says
    `common.no_results`.
  - After forgetting or reassigning, the Dialog closes, the lists are read again and the focus
    goes to the menu of the row, or to the heading of the list when the row is gone.
- **NAV-15.5.** **Library** (ADM-3.8). A List with columns of every entry (`GET /entries` with
  `library_admin`): name, kind, folder, last published. A Segmented control `admin.library.show`
  chooses between `admin.library.all` and `admin.library.trash` (the trash bin of everyone).
  The menu of a row holds `admin.library.open_folder`, which opens its folder in Folders, and,
  in the trash bin, `admin.library.recover`.
- **NAV-15.6.** **Activity** (ADM-3.11). Above a List with columns of `GET /activity` (when,
  who, act, object, outcome, door; newest first; "Load more"): a Select `activity.range`
  (`activity.range.today`, `activity.range.7_days`, `activity.range.31_days`), a Select
  `activity.act` (`activity.act.all` and each act of CON-15.8 that 0.3.0 has, by its text) and a
  Segmented control `activity.outcome` (`activity.outcome.all`, `.done`, `.refused`,
  `.failed`). Then two Buttons: `admin.activity.verify`, which sends `POST
  /admin/activity/verify` for the range and shows a Notice, positive with
  `admin.activity.whole` or negative with `admin.activity.broken` and the first problem; and
  `admin.activity.download`, which downloads the range (CON-67.7). A filter by person (from
  People) shows as a line `activity.person` with a Button `activity.person.clear`. A person
  forgotten is shown as `activity.former_member` (CON-19.3).
  "Who" is, for a person, the `name` of `ceyx.admin_person` (CON-67.3) when the pages of People
  read hold them, else `activity.former_member`; for an operator `activity.actor.operator` with
  its `command`; for the system `activity.actor.system`. "On" is `activity.object.<kind>` with
  the `id`, and no read per row (PRI-19). The range counts days in the device's time zone, as
  NAV-14.5 does: `from` is the start of today, or of the day 6 or 30 days before, and `to` the
  start of tomorrow; verify and download send the same days. The filter by person is held in
  the memory of Administration and the address stays `/admin/activity` (NAV-16.1), so a reload
  shows everyone. Moments are written as NAV-14.5 writes them; the groups of a person in People
  are joined as a list of the person's language, with the whole text as the accessible name of
  the cell when it is shortened (DSG-6.1).
  When People was not read, Activity reads its pages one after the other until every person of
  the rows shown is found or no page is left, and Administration keeps them in memory. "Who" is
  empty while they are read and when that read fails; `activity.former_member` is shown only
  once every page was read without the person.
- **NAV-15.7.** **One's own activity.** The screen `/activity`, `screen.activity`, from the item
  of the same name in the person's menu, after Preferences: the list and the filters of
  NAV-15.6 without "who", the person filter, verify and download, on the person's own records
  only (CON-67.9).
- **NAV-15.8.** **Health** (ADM-3.12). Cards, in this order: the identity provider, storage,
  the servers alive (a List with columns: name, version, configuration, last sign of life), the
  feeds, the index, damage found and the limits of use. Each state is said by an icon and a
  text, never by color alone (DSG-1.4); a server whose configuration differs is marked
  `admin.health.configuration_differs`. It is read when the area opens and by the Button
  `admin.health.refresh`; nothing is read by itself.
  Each field of `ceyx.health` (CON-67.5) is a line with its text of the table below; an instant
  is shown as the moments of NAV-15.6, a number in the person's formats (`Intl.NumberFormat`) and `memory_bytes` as a size of the
  texts of the base components (`navigation-texts.md`). The icons of a state (DSG-8.1), in the color of the state
  (DSG-2.6): `circle-check` in `positive` for reachable, writable and no damage found;
  `triangle-alert` in `warning` for read only and a configuration that differs; `circle-exclamation-point`
  in `negative` for unreachable and for damage found, this last with the text
  `admin.health.damage`. Among the servers of one version, those whose configuration is not the
  most frequent one are marked; on a tie, every server of that version is. A configuration is
  shortened by the width of its column, the whole text being the accessible name. The List of damage has the columns found,
  where and finding, newest first; `damaged` is a line of its card, absent when Health has none.
- **NAV-15.9.** **States and the phone.** Each list has the Loading, Empty and Error states of
  DSG-6 (the empty lines are the `.empty` keys below). Under 640 px a List with columns shows the
  first column with the second under it; the menu of a row keeps only its acts. In Activity the
  row is the moment, with who and the act under it, and the Chip of the outcome beside the moment
  when it is not `done`, so that a refused act never reads as done. A Dialog opens as a sheet (DSG-10.4).
- **NAV-15.10.** **The chunk.** Administration and the screen `/activity` are one chunk, loaded
  only when one of their addresses opens (PRF-3.24, PRF-3.25).

## The texts of Administration and of one's own activity

In the subset of ICU MessageFormat of ENG-3.17. The texts of the acts and of the kinds of an
object are those of the activity log: one key per act of CON-15.8, `activity.act.<act>`, and
one per kind of object, `activity.object.<kind>`, in this table. The Select `activity.act`
offers the acts 0.3.0 records.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `screen.administration` | Administration | Administración | NAV-15.1 |
| `screen.activity` | Your activity | Su actividad | NAV-15.7 |
| `admin.areas` | Areas of administration | Áreas de administración | NAV-15.2 |
| `admin.area.folders` | Folders | Carpetas | NAV-15.3 |
| `admin.area.people` | People | Personas | NAV-15.4 |
| `admin.area.library` | Library | Biblioteca | NAV-15.5 |
| `admin.area.activity` | Activity | Actividad | NAV-15.6 |
| `admin.area.health` | Health | Estado | NAV-15.8 |
| `admin.people.name` | Name | Nombre | NAV-15.4 |
| `admin.people.role` | Role | Rol | NAV-15.4 |
| `admin.people.role.reader` | Reader | Lector | NAV-15.4 |
| `admin.people.role.author` | Author | Autor | NAV-15.4 |
| `admin.people.role.administrator` | Administrator | Administrador | NAV-15.4 |
| `admin.people.role.unknown` | Not signed in | Sin sesión | CON-67.3 |
| `admin.people.groups` | Groups | Grupos | NAV-15.4 |
| `admin.people.last_sign_in` | Last sign-in | Último inicio de sesión | NAV-15.4 |
| `admin.people.sessions_alive` | Sessions | Sesiones | NAV-15.4 |
| `admin.people.menu` | Actions for {name} | Acciones para {name} | NAV-15.4 |
| `admin.people.sessions` | See sessions | Ver las sesiones | NAV-15.4 |
| `admin.people.activity` | See activity | Ver la actividad | NAV-15.4 |
| `admin.people.forget` | Forget this person | Olvidar a esta persona | NAV-15.4 |
| `admin.people.forget.what` | {name} will be erased: name, e-mail, preferences, favorites and personal views. Their sessions end. The activity log keeps only "former member". This cannot be undone. | Se borrará a {name}: nombre, correo, preferencias, favoritos y vistas personales. Sus sesiones terminan. El registro de actividad solo conserva «antiguo miembro». No se puede deshacer. | CON-19.3 |
| `admin.people.forget.confirm` | Forget {name} | Olvidar a {name} | NAV-15.4 |
| `admin.people.empty` | No one has signed in yet. | Nadie ha iniciado sesión todavía. | NAV-15.9 |
| `admin.people.personal_folders` | Personal folders | Carpetas personales | NAV-15.4 |
| `admin.people.owner` | Owner | Propietario | NAV-15.4 |
| `admin.people.last_used` | Last used | Último uso | NAV-15.4 |
| `admin.people.unused` | Unused | Sin uso | ROL-8.3 |
| `admin.people.reassign` | Reassign | Reasignar | NAV-15.4 |
| `admin.people.reassign.title` | Reassign the folder of {name} | Reasignar la carpeta de {name} | NAV-15.4 |
| `admin.people.reassign.search` | Search people | Buscar personas | NAV-15.4 |
| `admin.people.reassign.confirm` | Reassign to {name} | Reasignar a {name} | NAV-15.4 |
| `admin.people.personal_folders.empty` | No one has a personal folder yet. | Nadie tiene todavía una carpeta personal. | NAV-15.9 |
| `admin.library.show` | Show | Mostrar | NAV-15.5 |
| `admin.library.all` | Every entry | Todas las entradas | NAV-15.5 |
| `admin.library.trash` | Trash bin of everyone | Papelera de todos | NAV-15.5 |
| `admin.library.folder` | Folder | Carpeta | NAV-15.5 |
| `admin.library.open_folder` | Open its folder | Abrir su carpeta | NAV-15.5 |
| `admin.library.recover` | Recover | Recuperar | NAV-15.5 |
| `admin.library.empty` | The library is empty. Import a dashboard file to start. | La biblioteca está vacía. Importe un archivo de tablero para empezar. | NAV-15.9 |
| `admin.library.trash.empty` | The trash bin is empty. | La papelera está vacía. | NAV-15.9 |
| `activity.range` | Period | Periodo | NAV-15.6 |
| `activity.range.today` | Today | Hoy | NAV-15.6 |
| `activity.range.7_days` | Last 7 days | Últimos 7 días | NAV-15.6 |
| `activity.range.31_days` | Last 31 days | Últimos 31 días | NAV-15.6 |
| `activity.act` | Act | Acto | NAV-15.6 |
| `activity.act.all` | Every act | Todos los actos | NAV-15.6 |
| `activity.outcome` | Outcome | Resultado | NAV-15.6 |
| `activity.outcome.all` | All | Todos | NAV-15.6 |
| `activity.outcome.done` | Done | Hecho | CON-15.4 |
| `activity.outcome.not_done` | Not done | No hecho | CON-15.4 |
| `activity.outcome.refused` | Refused | Rechazado | CON-15.4 |
| `activity.outcome.failed` | Failed | Fallido | CON-15.4 |
| `activity.when` | When | Cuándo | NAV-15.6 |
| `activity.who` | Who | Quién | NAV-15.6 |
| `activity.object` | On | Sobre | NAV-15.6 |
| `activity.door` | From | Desde | NAV-15.6 |
| `activity.door.browser` | Browser | Navegador | CON-15.7 |
| `activity.door.command` | Command | Comando | CON-15.7 |
| `activity.door.server` | Server | Servidor | CON-15.7 |
| `activity.act.sign_in` | Signed in | Inicio de sesión | CON-15.8 |
| `activity.act.sign_out` | Signed out | Cierre de sesión | CON-15.8 |
| `activity.act.sessions_ended` | Sessions ended | Sesiones terminadas | CON-15.8 |
| `activity.act.forget_person` | Person forgotten | Persona olvidada | CON-15.8 |
| `activity.act.export_asked` | Export asked | Exportación pedida | CON-15.8 |
| `activity.act.receipt_failed` | Receipt not verified | Recibo no verificado | CON-15.8 |
| `activity.act.download_definition` | Definition downloaded | Definición descargada | CON-15.8 |
| `activity.act.create_folder` | Folder created | Carpeta creada | CON-15.8 |
| `activity.act.rename_folder` | Folder renamed | Carpeta renombrada | CON-15.8 |
| `activity.act.move_folder` | Folder moved | Carpeta movida | CON-15.8 |
| `activity.act.delete_folder` | Folder moved to the trash bin | Carpeta movida a la papelera | CON-15.8 |
| `activity.act.recover_folder` | Folder recovered | Carpeta recuperada | CON-15.8 |
| `activity.act.set_grants` | Access changed | Acceso cambiado | CON-15.8 |
| `activity.act.reassign_personal_folder` | Personal folder reassigned | Carpeta personal reasignada | CON-15.8 |
| `activity.act.resource_changed` | Resource changed | Recurso cambiado | CON-15.8 |
| `activity.act.refusals_summed` | Refusals counted together | Rechazos contados juntos | CON-15.8 |
| `activity.act.create_dashboard` | Dashboard created | Tablero creado | CON-15.8 |
| `activity.act.import` | Dashboard imported | Tablero importado | CON-15.8 |
| `activity.act.save_library_panel` | Library panel saved | Panel de biblioteca guardado | CON-15.8 |
| `activity.act.delete_library_panel` | Library panel deleted | Panel de biblioteca eliminado | CON-15.8 |
| `activity.act.rename` | Renamed | Renombrado | CON-15.8 |
| `activity.act.set_tags` | Tags changed | Etiquetas cambiadas | CON-15.8 |
| `activity.act.move` | Moved | Movido | CON-15.8 |
| `activity.act.publish` | Published | Publicado | CON-15.8 |
| `activity.act.restore` | Version restored | Versión restaurada | CON-15.8 |
| `activity.act.delete` | Moved to the trash bin | Movido a la papelera | CON-15.8 |
| `activity.act.recover` | Recovered | Recuperado | CON-15.8 |
| `activity.act.endorse` | Marked reviewed | Marcado como revisado | CON-15.8 |
| `activity.act.remove_endorsement` | Review mark removed | Marca de revisión quitada | CON-15.8 |
| `activity.act.restore_point_named` | Restore point named | Punto de restauración nombrado | CON-15.8 |
| `activity.act.restore_point_returned` | Returned to a restore point | Vuelta a un punto de restauración | CON-15.8 |
| `activity.act.create_link` | Public link created | Enlace público creado | CON-15.8 |
| `activity.act.change_link` | Public link changed | Enlace público cambiado | CON-15.8 |
| `activity.act.renew_link` | Public link renewed | Enlace público renovado | CON-15.8 |
| `activity.act.revoke_link` | Public link revoked | Enlace público revocado | CON-15.8 |
| `activity.act.move_link_version` | Public link moved to another version | Enlace público movido a otra versión | CON-15.8 |
| `activity.act.module_changed` | Module changed | Módulo cambiado | CON-15.8 |
| `activity.act.chain_opened` | Log chain opened | Cadena del registro abierta | CON-15.8 |
| `activity.act.chain_closed` | Log chain closed | Cadena del registro cerrada | CON-15.8 |
| `activity.act.day_closed` | Log day closed | Día del registro cerrado | CON-15.8 |
| `activity.act.records_removed` | Old records removed | Registros antiguos eliminados | CON-15.8 |
| `activity.object.dashboard` | Dashboard {id} | Tablero {id} | NAV-15.6 |
| `activity.object.pattern` | Pattern {id} | Patrón {id} | NAV-15.6 |
| `activity.object.library_panel` | Library panel {id} | Panel de biblioteca {id} | NAV-15.6 |
| `activity.object.folder` | Folder {id} | Carpeta {id} | NAV-15.6 |
| `activity.object.public_link` | Public link {id} | Enlace público {id} | NAV-15.6 |
| `activity.object.person` | Person | Persona | NAV-15.6 |
| `activity.object.session` | Session {id} | Sesión {id} | NAV-15.6 |
| `activity.object.resource` | Resource {id} | Recurso {id} | NAV-15.6 |
| `activity.object.module` | Module {id} | Módulo {id} | NAV-15.6 |
| `activity.object.log` | Log {id} | Registro {id} | NAV-15.6 |
| `activity.actor.operator` | Command {command} | Comando {command} | NAV-15.6 |
| `activity.actor.system` | Server | Servidor | NAV-15.6 |
| `activity.door.program` | Program | Programa | CON-15.7 |
| `activity.door.mcp` | Assistant | Asistente | CON-15.7 |
| `activity.person` | Activity of {name} | Actividad de {name} | NAV-15.6 |
| `activity.person.clear` | Show everyone | Mostrar a todos | NAV-15.6 |
| `activity.former_member` | Former member | Antiguo miembro | CON-19.3 |
| `activity.empty` | Nothing was done in this period. | No se hizo nada en este periodo. | NAV-15.9 |
| `admin.activity.verify` | Verify the log | Verificar el registro | NAV-15.6 |
| `admin.activity.whole` | The activity log of this period is whole. | El registro de actividad de este periodo está completo. | CON-67.6 |
| `admin.activity.broken` | The activity log is not whole: {what} on {day}. | El registro de actividad no está completo: {what} el {day}. | CON-67.6 |
| `admin.activity.what.missing_record` | a record is missing | falta un registro | CON-67.6 |
| `admin.activity.what.altered_record` | a record was altered | se alteró un registro | CON-67.6 |
| `admin.activity.what.missing_day` | a day is missing | falta un día | CON-67.6 |
| `admin.activity.what.signature` | the signature does not match | la firma no coincide | CON-67.6 |
| `admin.activity.download` | Download | Descargar | NAV-15.6 |
| `admin.health.refresh` | Refresh | Actualizar | NAV-15.8 |
| `admin.health.identity_provider` | Identity provider | Proveedor de identidad | NAV-15.8 |
| `admin.health.storage` | Storage | Almacenamiento | NAV-15.8 |
| `admin.health.servers` | Servers alive | Servidores activos | NAV-15.8 |
| `admin.health.feeds` | Feeds | Fuentes de cambios | NAV-15.8 |
| `admin.health.index` | Index | Índice | NAV-15.8 |
| `admin.health.damage` | Damage found | Daños encontrados | NAV-15.8 |
| `admin.health.limits` | Limits of use | Límites de uso | NAV-15.8 |
| `admin.health.reachable` | Reachable | Accesible | NAV-15.8 |
| `admin.health.unreachable` | Unreachable | Inaccesible | NAV-15.8 |
| `admin.health.writable` | Writable | Con escritura | NAV-15.8 |
| `admin.health.read_only` | Read only | Solo lectura | ADM-6.6 |
| `admin.health.configuration_differs` | Its configuration differs | Su configuración es distinta | ADM-2.4 |
| `admin.health.no_damage` | No damage found. | No se encontraron daños. | NAV-15.9 |
| `admin.health.checked_at` | Last checked | Última comprobación | NAV-15.8 |
| `admin.health.last_proof_at` | Last proof of writing | Última prueba de escritura | NAV-15.8 |
| `admin.health.clock_offset` | Clock offset | Desfase del reloj | NAV-15.8 |
| `admin.health.seconds` | {seconds, plural, one {# second} other {# seconds}} | {seconds, plural, one {# segundo} many {# segundos} other {# segundos}} | NAV-15.8 |
| `admin.health.server.name` | Name | Nombre | NAV-15.8 |
| `admin.health.server.version` | Version | Versión | NAV-15.8 |
| `admin.health.server.configuration` | Configuration | Configuración | NAV-15.8 |
| `admin.health.server.last_sign_of_life` | Last sign of life | Última señal de vida | NAV-15.8 |
| `admin.health.feeds_lag` | Age of the last round | Antigüedad de la última ronda | NAV-15.8 |
| `admin.health.index.entries` | Entries | Entradas | NAV-15.8 |
| `admin.health.index.memory` | Memory | Memoria | NAV-15.8 |
| `admin.health.damage.found_at` | Found | Encontrado | NAV-15.8 |
| `admin.health.damage.sequence` | Where | Dónde | NAV-15.8 |
| `admin.health.damage.finding` | Finding | Hallazgo | NAV-15.8 |
| `admin.health.damaged` | {count, plural, one {# damaged object in the last verification} other {# damaged objects in the last verification}} | {count, plural, one {# objeto dañado en la última verificación} many {# objetos dañados en la última verificación} other {# objetos dañados en la última verificación}} | NAV-15.8 |
| `admin.health.limits.requests_per_minute` | Requests per minute | Solicitudes por minuto | NAV-15.8 |
| `admin.health.limits.servers_alive` | Servers that share it | Servidores que lo comparten | NAV-15.8 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An administrator with `people` only opens `/admin` | People opens; the list of areas holds People alone | NAV-15.1, NAV-15.2 |
| 2 | A Reader opens `/admin/people` | The notice screen "Not found"; no Administration item in the bar | NAV-15.1 |
| 3 | The window at 1 440 px and at 900 px | The areas as Links at the start side; then as a Select | NAV-15.2 |
| 4 | "Forget this person" and Escape | The `alertdialog` stays; nothing is sent until "Forget {name}" | NAV-15.4 |
| 5 | "See activity" on a row of People | Activity with "Activity of {name}" and only their records | NAV-15.4, NAV-15.6 |
| 6 | "Verify the log" over a range with an altered record | A negative notice with "a record was altered" and its day | NAV-15.6 |
| 7 | A Reader opens `/activity` from their menu | Their own records; no "Who", no verify, no download | NAV-15.7 |
| 8 | Health with two configurations | That server marked "Its configuration differs", by icon and text | NAV-15.8 |
| 9 | Opening Home | No file of the chunk of Administration is asked | NAV-15.10 |
| 10 | Health with storage unreachable and two damaged objects | Storage with `circle-exclamation-point` and "Unreachable"; damage with the same icon and its List of two rows | NAV-15.8 |
