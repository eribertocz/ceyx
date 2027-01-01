# 10.4 Screens and navigation (continued): the texts of the first figure

The words of the screens of 0.5.0, and the windows that publish a dashboard and show its history.
What each screen does is in the rule each text names.

## NAV-22 The words of 0.5.0

- **NAV-22.1.** Each table below is the closed list of the keys its area adds to the text catalog, in
  the subset of ENG-3.17. A value, a date or a range inside a text is formatted first (DSG-4.5). A text
  that already exists is used as it is (ERR-5.7): "Retry" is `common.retry`, "Details" is
  `common.details`, "Cancel" is `dialog.cancel`, and a failure shows the texts of its code (ERR-5.10).
- **NAV-22.2.** **Publish.** The menu of an entry (NAV-18.4) has `publish.item` when its `may` holds
  `publish` and it has a draft that is not the published version. It opens a Dialog titled
  `publish.title` that says who will see it (`publish.who`, or `publish.who.personal`), with the field
  `publish.note` and the Button `publish.item`. It ends as NAV-19.1 says, with `publish.done`. When the
  answer is `CYX_LIB_NOT_PUBLISHABLE`, the Dialog stays open with `publish.not_publishable`,
  `publish.findings` and each finding of the check with its place in the dashboard; nothing changed. The
  summary of the changes enters with EDT-22.2.
- **NAV-22.3.** **History.** The menu of an entry has `history.item` when its `may` holds `view`. It
  opens a Dialog titled `history.title` with the versions of `GET /entries/{entry}/versions`, newest
  first: number, `publish.last` and the note; the published one says `history.current`. The number is its
  place from the oldest, which is 1. For who holds `edit`, every version but the published one has
  `history.restore`, named `history.restore.of`; it asks once with `history.restore.confirm`, then says
  `history.restored`. Loading, empty and error are those of NAV-18.5, with `history.empty`.
- **NAV-22.4.** The item `item.download_definition` is in the menu of an entry when its `may` holds
  `download_definition`. The three items stand after `item.access`, in the order publish, history,
  download.
- **NAV-22.5.** **Accipiter in Health.** The area Health (NAV-15.8, NAV-21.12) has after the identity
  provider the card `admin.health.accipiter`, drawn from `accipiter` of CON-67.5: its state in the
  words that exist (`admin.health.reachable`, `admin.health.unreachable`), its version, and
  `admin.health.accipiter.supported` or `admin.health.accipiter.not_supported`. Absent without the member.

## The texts of the KPI card

| Key | English | Spanish | Rule |
|---|---|---|---|
| `kpi.no_value` | no value | sin valor | KPI-1.7 |
| `kpi.no_basis` | no basis for comparison | sin base para comparar | KPI-1.3 |
| `kpi.negative_base` | No percentage: the value compared with is negative | Sin porcentaje: el valor de comparación es negativo | KPI-1.3 |
| `kpi.overflow` | The change is too large to calculate | El cambio es demasiado grande para calcularlo | KPI-1.3 |
| `kpi.status.good` | Good | Bien | KPI-2.1 |
| `kpi.status.warning` | Attention | Atención | KPI-2.1 |
| `kpi.status.bad` | Bad | Mal | KPI-2.1 |
| `kpi.status.neutral` | Neutral | Neutral | KPI-2.1 |
| `kpi.in_progress` | in progress | en curso | KPI-1.2 |
| `kpi.other_unit` | reference in another unit | referencia en otra unidad | KPI-1.5 |
| `kpi.vs.previous_period` | vs previous period | frente al periodo anterior | KPI-1.10 |
| `kpi.vs.last_year` | vs same period last year | frente al mismo periodo del año anterior | KPI-1.10 |
| `kpi.vs.target` | vs target | frente al objetivo | KPI-1.10 |
| `kpi.vs.metric` | vs "{name}" | frente a «{name}» | KPI-1.10 |
| `kpi.vs.period` | vs {period} | frente a {period} | KPI-1.10 |
| `kpi.vs.ranges` | {now} against {then} | {now} frente a {then} | KPI-1.2 |
| `kpi.points` | {value} pp | {value} pp | KPI-1.4 |
| `kpi.target` | {percentage} of the target | {percentage} del objetivo | KPI-2.1 |
| `kpi.target.author` | author's reference | referencia del autor | KPI-2.1 |
| `kpi.trend.range` | {period, select, day {{count, plural, one {last day} other {last # days}}} week {{count, plural, one {last week} other {last # weeks}}} month {{count, plural, one {last month} other {last # months}}} quarter {{count, plural, one {last quarter} other {last # quarters}}} other {{count, plural, one {last year} other {last # years}}}} | {period, select, day {{count, plural, one {último día} many {últimos # días} other {últimos # días}}} week {{count, plural, one {última semana} many {últimas # semanas} other {últimas # semanas}}} month {{count, plural, one {último mes} many {últimos # meses} other {últimos # meses}}} quarter {{count, plural, one {último trimestre} many {últimos # trimestres} other {últimos # trimestres}}} other {{count, plural, one {último año} many {últimos # años} other {últimos # años}}}} | KPI-1.20 |
| `kpi.trend.lowest` | Lowest | Mínimo | KPI-2.1 |
| `kpi.trend.highest` | Highest | Máximo | KPI-2.1 |
| `kpi.trend.last` | Latest | Último | KPI-2.1 |
| `kpi.short.thousand` | {value} K | {value} mil | DSG-4.5 |
| `kpi.short.million` | {value} M | {value} M | DSG-4.5 |
| `kpi.short.billion` | {value} B | {value} mil M | DSG-4.5 |
| `kpi.negative` | minus {value} | menos {value} | DSG-4.6 |
| `kpi.copy_value` | Copy value | Copiar el valor | KPI-1.22 |
| `kpi.read.value` | {title}: {value}. | {title}: {value}. | KPI-1.14 |
| `kpi.read.no_value` | {title}: no value. | {title}: sin valor. | KPI-1.14 |
| `kpi.read.change` | {direction, select, up {Up {change}} down {Down {change}} other {No change}} {label}. | {direction, select, up {Sube {change}} down {Baja {change}} other {Sin cambio}} {label}. | KPI-1.14 |
| `kpi.read.no_basis` | No basis for comparison {label}. | Sin base para comparar {label}. | KPI-1.14 |
| `kpi.read.target` | {percentage} of target {value}. | {percentage} del objetivo de {value}. | KPI-1.14 |
| `kpi.read.status` | Status: {status}. | Estado: {status}. | KPI-1.14 |
| `kpi.read.trend` | Trend over {period, select, day {{count, plural, one {# day} other {# days}}} week {{count, plural, one {# week} other {# weeks}}} month {{count, plural, one {# month} other {# months}}} quarter {{count, plural, one {# quarter} other {# quarters}}} other {{count, plural, one {# year} other {# years}}}}: from {first} to {last}; lowest {lowest}, highest {highest}. | Tendencia de {period, select, day {{count, plural, one {# día} many {# días} other {# días}}} week {{count, plural, one {# semana} many {# semanas} other {# semanas}}} month {{count, plural, one {# mes} many {# meses} other {# meses}}} quarter {{count, plural, one {# trimestre} many {# trimestres} other {# trimestres}}} other {{count, plural, one {# año} many {# años} other {# años}}}}: de {first} a {last}; mínimo {lowest}, máximo {highest}. | KPI-1.14 |
| `kpi.read.data_as_of` | Data as of {instant}. | Datos al {instant}. | KPI-1.14 |

## The texts of the states of a panel

| Key | English | Spanish | Rule |
|---|---|---|---|
| `panel.loading` | Loading "{title}" | Cargando «{title}» | DSH-6.11 |
| `panel.updating` | Updating | Actualizando | DSH-6.1 |
| `panel.waited` | {count, plural, one {Waiting for # second} other {Waiting for # seconds}} | {count, plural, one {Esperando desde hace # segundo} many {Esperando desde hace # segundos} other {Esperando desde hace # segundos}} | DSH-6.1 |
| `panel.cancel` | Cancel the request | Cancelar la consulta | DSH-6.1 |
| `panel.cancelled` | You cancelled this request. | Usted canceló esta consulta. | DSH-6.2 |
| `panel.no_results` | No data with these filters | No hay datos con estos filtros | DSH-6.11 |
| `panel.no_results.filter` | {filter}: {value} | {filter}: {value} | DSH-6.11 |
| `panel.no_results.remove` | Remove the filter "{filter}" | Quitar el filtro «{filter}» | DSH-6.11 |
| `panel.no_results.none` | There is no data for this figure yet | Todavía no hay datos para esta cifra | DSH-6.11 |
| `panel.waiting` | Choose "{filter}" to see this panel | Elija «{filter}» para ver este panel | DSH-6.11 |
| `panel.waiting.choose` | Choose | Elegir | DSH-6.11 |
| `panel.partial` | {part} could not be obtained | No se pudo obtener: {part} | DSH-6.11 |
| `panel.part.value` | The value | el valor | KPI-1.18 |
| `panel.part.comparison` | The comparison | la comparación | KPI-1.18 |
| `panel.part.target` | The target | el objetivo | KPI-1.18 |
| `panel.part.trend` | The trend | la tendencia | KPI-1.18 |
| `panel.part.secondary` | A secondary value | un valor secundario | KPI-1.18 |
| `panel.part.ranking` | The ranking | la clasificación | KPI-1.18 |
| `panel.not_current` | Not current | No actual | DSH-6.11 |
| `panel.not_current.publication_gone` | The data of that moment is no longer kept. These figures stay until you update. | Los datos de ese momento ya no se guardan. Estas cifras quedan hasta que actualice. | DSH-7.4 |
| `panel.not_current.model_changed` | The model changed. These figures stay until you update. | El modelo cambió. Estas cifras quedan hasta que actualice. | DSH-7.4 |
| `panel.not_current.past_only` | There is newer data. These figures stay until you update. | Hay datos más recientes. Estas cifras quedan hasta que actualice. | DSH-7.4 |
| `panel.update` | Update | Actualizar | DSH-7.4 |
| `panel.date.week` | W{week} {year} | S{week} {year} | DSG-4.5 |
| `panel.date.quarter` | Q{quarter} {year} | T{quarter} {year} | DSG-4.5 |

## The texts of a dashboard

| Key | English | Spanish | Rule |
|---|---|---|---|
| `panel.menu` | Menu of "{title}" | Menú de «{title}» | DSH-5.2 |
| `panel.full_screen` | Full screen | Pantalla completa | DSH-5.5 |
| `panel.full_screen.of` | Full screen of "{title}" | Pantalla completa de «{title}» | DSH-5.5 |
| `panel.back` | Back to the dashboard | Volver al tablero | DSH-5.5 |
| `panel.receipt` | See the receipt | Ver el recibo | DSH-5.2 |
| `panel.copy_link` | Copy link | Copiar el enlace | DSH-5.2 |
| `panel.notes` | Notes of the author | Notas del autor | DSH-5.1 |
| `panel.announce.start` | {count, plural, one {Updating # panel} other {Updating # panels}} | {count, plural, one {Actualizando # panel} many {Actualizando # paneles} other {Actualizando # paneles}} | DSH-6.10 |
| `panel.announce.done` | {count, plural, one {# panel updated} other {# panels updated}} | {count, plural, one {# panel actualizado} many {# paneles actualizados} other {# paneles actualizados}} | DSH-6.10 |
| `panel.announce.no_results` | {count, plural, one {# with no results} other {# with no results}} | {count, plural, one {# sin resultados} many {# sin resultados} other {# sin resultados}} | DSH-6.10 |
| `panel.announce.failed` | {count, plural, one {# failed: {titles}} other {# failed: {titles}}} | {count, plural, one {# falló: {titles}} many {# fallaron: {titles}} other {# fallaron: {titles}}} | DSH-6.10 |
| `panel.empty` | This dashboard has no panels yet | Este tablero todavía no tiene paneles | NAV-2.2 |
| `panel.tabs` | Tabs of the dashboard | Pestañas del tablero | NAV-6.3 |

## The texts of the receipt

| Key | English | Spanish | Rule |
|---|---|---|---|
| `receipt.title` | Receipt | Recibo | RCT-3.5 |
| `receipt.of` | Receipt of "{title}" | Recibo de «{title}» | RCT-3.5 |
| `receipt.verified` | Verified figure | Cifra verificada | RCT-1.1 |
| `receipt.data_as_of` | Data as of {instant} | Datos al {instant} | RCT-3.5 |
| `receipt.live` | Live data, no fixed moment | Datos en vivo, sin un momento fijo | RCT-3.5 |
| `receipt.published` | Published {instant} | Publicados el {instant} | RCT-3.5 |
| `receipt.calculated` | Calculated at {instant} | Calculada a las {instant} | RCT-3.5 |
| `receipt.from_memory` | Calculated at {computed}; taken from memory at {delivered} | Calculada a las {computed}; tomada de la memoria a las {delivered} | RCT-3.5 |
| `receipt.today` | Today, for this dashboard, is {date} ({zone} time) | Para este tablero, hoy es {date} (hora de {zone}) | RCT-3.5 |
| `receipt.trust.verifiable` | Can be repeated exactly | Se puede repetir igual | RCT-3.5 |
| `receipt.trust.until` | Can be repeated exactly until {date} | Se puede repetir igual hasta el {date} | RCT-3.5 |
| `receipt.trust.warnings` | Can be repeated, with warnings | Se puede repetir, con avisos | RCT-3.5 |
| `receipt.trust.none` | Cannot be repeated: live data | No se puede repetir: datos en vivo | RCT-3.5 |
| `receipt.trust.none.past` | Cannot be repeated exactly | No se puede repetir igual | RCT-3.5 |
| `receipt.notice.data_stale` | The data is later than it should be. | Los datos llevan más retraso del previsto. | RCT-3.5 |
| `receipt.notice.engine_untested_version` | The data engine runs a version that was not tested. | El motor de datos usa una versión que no se ha probado. | RCT-3.5 |
| `receipt.notice.past_session` | This figure looks at a past moment. | Esta cifra mira un momento pasado. | RCT-3.5 |
| `receipt.notice.live_tables` | Some data is live: asking again may give another figure. | Hay datos en vivo: si vuelve a consultar, la cifra puede cambiar. | RCT-3.5 |
| `receipt.columns` | What each figure means | Qué significa cada cifra | RCT-3.5 |
| `receipt.unit` | Unit: {unit} | Unidad: {unit} | RCT-3.5 |
| `receipt.permissions` | This result reflects your access permissions. | Este resultado refleja sus permisos de acceso. | RCT-3.5 |
| `receipt.model` | Model: {model} | Modelo: {model} | RCT-3.5 |
| `receipt.data_version` | Data version: {id} | Versión de los datos: {id} | RCT-3.5 |
| `receipt.id` | Receipt: {id} | Recibo: {id} | RCT-3.5 |
| `receipt.in_ceyx` | Calculated in Ceyx | Calculado en Ceyx | RCT-3.3 |
| `receipt.formula.difference` | {now} minus {then} is {result} | {now} menos {then} es {result} | RCT-3.3 |
| `receipt.formula.percentage_difference` | The difference between {now} and {then}, divided by {then}, is {result} | La diferencia entre {now} y {then}, dividida entre {then}, es {result} | RCT-3.3 |
| `receipt.formula.percentage_of` | {part} divided by {whole} is {result} | {part} dividido entre {whole} es {result} | RCT-3.3 |
| `receipt.parts` | Its receipts | Sus recibos | RCT-3.2 |

## The texts of publishing and of the history

| Key | English | Spanish | Rule |
|---|---|---|---|
| `publish.item` | Publish | Publicar | NAV-22.2 |
| `publish.title` | Publish "{name}"? | ¿Publicar «{name}»? | NAV-22.2 |
| `publish.who` | Everyone who can view "{folder}" will see it as soon as you publish it. | En cuanto lo publique, lo verán todas las personas que pueden ver «{folder}». | NAV-22.2 |
| `publish.who.personal` | It is in your personal folder: only you will see it. | Está en su carpeta personal: solo usted lo verá. | NAV-22.2 |
| `publish.note` | Note for the history (optional) | Nota para el historial (opcional) | NAV-22.2 |
| `publish.done` | "{name}" is published. | «{name}» está publicado. | NAV-22.2 |
| `publish.not_publishable` | It cannot be published yet | Todavía no se puede publicar | NAV-22.2 |
| `publish.findings` | {count, plural, one {# thing to correct} other {# things to correct}} | {count, plural, one {# punto por corregir} many {# puntos por corregir} other {# puntos por corregir}} | NAV-22.2 |
| `publish.last` | {instant} · {person} | {instant} · {person} | NAV-18.3 |
| `history.item` | History | Historial | NAV-22.3 |
| `history.title` | History of "{name}" | Historial de «{name}» | NAV-22.3 |
| `history.what` | Every version published is kept. | Se guarda cada versión publicada. | NAV-22.3 |
| `history.version` | Version {number} | Versión {number} | NAV-22.3 |
| `history.current` | Published now | Publicada ahora | NAV-22.3 |
| `history.empty` | It has not been published yet | Todavía no se ha publicado | NAV-22.3 |
| `history.restore` | Restore | Recuperar | NAV-22.3 |
| `history.restore.of` | Restore version {number} | Recuperar la versión {number} | NAV-22.3 |
| `history.restore.confirm` | Version {number} becomes your draft and replaces the one there is. Readers see no change until you publish. | La versión {number} pasa a ser el borrador y reemplaza al que haya. Quienes lo leen no ven ningún cambio hasta que publique. | NAV-22.3 |
| `history.restored` | Version {number} is now the draft. | La versión {number} es ahora el borrador. | NAV-22.3 |
| `item.download_definition` | Download definition | Descargar la definición | EXP-7.1 |
| `home.recent` | Recent | Recientes | NAV-12.1 |
| `home.recent.empty` | The dashboards you open will be here. | Aquí estarán los tableros que abra. | NAV-12.1 |

## The texts of the folder trees

| Key | English | Spanish | Rule |
|---|---|---|---|
| `trees.open` | Open "{name}" | Abrir «{name}» | NAV-18.1 |
| `trees.close` | Close "{name}" | Cerrar «{name}» | NAV-18.1 |
| `trees.open_all` | Open all | Abrir todas | NAV-21.10 |
| `trees.close_all` | Close all | Cerrar todas | NAV-21.10 |
| `trees.loading` | Loading the folders in "{name}" | Cargando las carpetas de «{name}» | NAV-18.1 |
| `trees.failed` | The folders in "{name}" could not be read | No se pudieron leer las carpetas de «{name}» | NAV-18.1 |

## The texts of Accipiter in Health

| Key | English | Spanish | Rule |
|---|---|---|---|
| `admin.health.accipiter` | Data service (Accipiter) | Servicio de datos (Accipiter) | NAV-22.5 |
| `admin.health.accipiter.supported` | This version of Ceyx works with it | Esta versión de Ceyx funciona con ella | NAV-22.5 |
| `admin.health.accipiter.not_supported` | This version of Ceyx does not work with it | Esta versión de Ceyx no funciona con ella | NAV-22.5 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Each key of the tables, in the two languages | In the catalog with these values, and used by a screen | NAV-22.1 |
| 2 | "Publish" in a shared folder; in the personal one | `publish.who` with the name of the folder; `publish.who.personal` | NAV-22.2 |
| 3 | "Publish" of a draft whose check finds two things | The Dialog open with the two, each with its place; the published version the same | NAV-22.2 |
| 4 | The menu of an entry published and without changes; of one whose `may` holds `view` only | No "Publish"; "History" and no "Restore" in it | NAV-22.2, NAV-22.3 |
| 5 | "Restore" version 2 of 3 | One question; then a draft with its content; readers still see version 3 | NAV-22.3 |
| 6 | The menu of an entry whose `may` holds everything | Publish, history and download, in this order, after who can view | NAV-22.4 |
| 7 | Health with Accipiter unreachable; with its version outside the matrix | The card says each, and `admin.health.attention` counts it | NAV-22.5 |
