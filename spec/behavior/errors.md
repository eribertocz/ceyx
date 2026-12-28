# 20. Errors

How every failure of Ceyx is named, delivered and shown. The contract is `ceyx.error`
(CON-13). It builds on SC-12, 10.5 (panel states) and Accipiter's error rules (Accipiter
ERR).

## ERR-1 Principles

- **ERR-1.1.** Every failure is an error with a code of the registry. No error without a
  code, no free-text error (CON-13.1).
- **ERR-1.2.** One registry, `reference/error-codes.md`, generated from the Errors tables of
  the specification (ERR-4.1): each code once, with its class, its fixed English message and
  the rule it comes from. A check fails when the code emits a code outside it, when a code
  has no message, or when a code has no text in a language of the interface (CON-13.6).
- **ERR-1.3.** A published code never changes meaning and is never reused.
- **ERR-1.4.** A message never holds a data value, a filter value, a name the person may
  not see, a query, an address, a path or a secret (CON-13.2).
- **ERR-1.5.** What does not exist and what belongs to someone else answer the same
  (CON-13.4).
- **ERR-1.6.** One failure never spreads: the error of a panel stays in that panel (10.5),
  the error of a piece in that piece (CON-20.6), and the server never stops because one
  request failed (CON-13.7).
- **ERR-1.7.** An error always says what the person can do next: try again, wait, change
  something, ask the administrator; with the request identifier for support (SC-12).
- **ERR-1.8.** Every code has a message: one fixed English sentence without a placeholder,
  written in the `Message` column of the table that defines the code. What varies (a limit,
  a count, seconds to wait) travels in the fields of `ceyx.error`, never inside the message.

## ERR-2 Classes

- **ERR-2.1.** Over HTTP the body is the `ceyx.error` document in the form of RFC 9457
  (`application/problem+json`), with a stable `type` per code (CON-30.1).
- **ERR-2.2.** `retry_after_seconds` is given in `too_many_requests` and `unavailable`.
- **ERR-2.3.** The classes are this closed list. Each has one meaning, one HTTP status and
  one behavior of the interface:

  | Class | Means | HTTP | The interface |
  |---|---|---|---|
  | `invalid_document` | What was sent breaks a contract | 400 | Shows where; in the editor, at the field |
  | `not_signed_in` | No valid session or token | 401 | Sign-in again, keeping the place (SGN-10) |
  | `not_allowed` | The role, the folder or the scope does not allow it | 403 | "You cannot do this here" |
  | `not_found` | Does not exist, or is someone else's | 404 | "Not found" |
  | `conflict` | Someone changed it first | 409 | Shows the differences (CON-7.4) |
  | `model_changed` | A metric, a field or a resource the panel names is gone | 422 | "This panel uses something that no longer exists"; an author is offered a replacement when the model declares one (EDT-5.10) |
  | `limit` | Too large or too many for a limit | 422 | Says the limit and what would fit |
  | `too_many_requests` | A limit of use | 429 | Waits the seconds given and tries a read again as PRF-5 allows; never for the codes of ERR-3.5 that forbid it |
  | `timeout` | Took longer than the time allowed (PRF-4) | 504 | "Retry"; offers to make it lighter |
  | `cancelled` | Cancelled by the person or by leaving | 409 | Nothing shown |
  | `unavailable` | A neighbor or storage cannot be reached, or the server is overloaded | 503 | "Not available now", says which service; tries again as PRF-5 allows |
  | `receipt_invalid` | A result failed the checks of RCT-2 | 502 | "The result could not be verified"; never shows the data |
  | `not_yet_available` | A function of a later version | 501 | Says in which version |
  | `internal` | Unexpected | 500 | "Something failed", with the request identifier |

## ERR-3 Errors that come from Accipiter and Menura

- **ERR-3.1.** An error of Accipiter or Menura is passed on, never renamed or grouped
  (CON-13.5). `source` names the neighbor, `code` is the neighbor's code unchanged
  (CNV-2.2), and `upstream` keeps its code, class, request identifier, `location` and
  `diagnostics` (Accipiter ERR-2.2, ERR-2.3) as they arrived; the check of the editor uses
  the last two to point at a field of a panel. Ceyx adds its own class by ERR-3.4 and
  ERR-3.5 (the mapping by code is CON-10.13), so the interface has one way to show them.
- **ERR-3.2.** A query refused by Menura for a reason other than the model having changed is
  a defect of Ceyx: it is logged with both request identifiers and counted in `ceyx_accipiter_queries_defective_total`
  (ADM-6.11), which must stay at zero in CI.
- **ERR-3.3.** "Not available with your permissions" (2.4) is not an error: Delivery removed
  the item before asking, and the panel says so without names. A panel whose query Accipiter
  refuses for the person's permissions shows the same sentence, also without names (PRI-8).
- **ERR-3.4.** The class Ceyx gives, by the neighbor's class, where ERR-3.5 does not name
  the code:

  | Accipiter's class | Ceyx's class |
  |---|---|
  | `unauthenticated` | `not_signed_in`, after one renewal was tried (SGN-5.2); never a token sent again, and braked by SGN-5.7 |
  | `forbidden` | `not_allowed` |
  | `not_found`, `gone` | `not_found` |
  | `invalid_query` | `model_changed` when the code says a name is unknown or not authorized; otherwise `internal`, because Ceyx's planner wrote a query Menura refused (ERR-3.2) |
  | `result_limit`, `too_large` | `limit` |
  | `rate_limited` | `too_many_requests` |
  | `cancelled`, `timeout`, `unavailable` | The same |
  | `conflict` | `internal`: Ceyx's `conflict` means only "someone saved first" and no failure of Accipiter is that |
  | `not_implemented` | `not_yet_available` |
  | `internal`, `invalid_request` | `internal` |

- **ERR-3.5.** Codes whose class is too coarse are mapped one by one. Each has its own text
  in the catalog:

  | Accipiter's code | Ceyx's class and what happens |
  |---|---|
  | `ACC_SES_EXPIRED` | Not shown as an error: the session is opened again and the dashboard follows DSH-7.4 |
  | `ACC_SES_PUBLICATION_WITHDRAWN`, `ACC_SES_MODEL_WITHDRAWN`, `ACC_SES_PINNED_STATE_GONE` | `not_found`; the panels become "not current" with the text "The data or the model of this view was withdrawn" and the dashboard follows DSH-7.4 |
  | `ACC_SES_PUBLICATION_NOT_AVAILABLE` | `not_found`; "See as of" and "What changed" say the data of then is no longer kept (CHG-1.7) |
  | `ACC_SES_MODEL_INCOMPATIBLE` | `model_changed` (CHG-1.15, DSH-7.4) |
  | `ACC_JOB_EXPIRED` | `not_found`; a set of pages is made again (PVT-2.6); an export ends (EXP-6.8) |
  | `ACC_JOB_PERMISSIONS_CHANGED` | `not_allowed`; the table is loaded again (PVT-2.11); an export ends (EXP-6.8) |
  | `ACC_JOB_NOT_READY` | Not an error: the server keeps waiting for the job (EXP-6.7) |
  | `ACC_LIM_RATE`, `ACC_LIM_CONCURRENCY` | Normal flow: the server's queue waits and sends again (CON-9.3). They reach the person only when PRF-5 is exhausted, as `too_many_requests` |
  | `ACC_LIM_QUOTA` | `too_many_requests`; text "You have used your query time for today", with the time of the reset from `retry_after_seconds`. Never tried again by Ceyx or by the browser |
  | `ACC_JOB_USER_QUOTA` | `too_many_requests`; text "Your space for stored results is full". Never tried again by Ceyx or by the browser |
  | `ACC_IDN_TOO_MANY_FAILURES` | `unavailable` for the whole installation until the time Accipiter states; no request is sent to Accipiter before it (SGN-5) |

- **ERR-3.6.** Where a rule of Ceyx gives a refusal of a neighbor a Ceyx code of its own
  (for example `CYX_CHG_THEN_NOT_KEPT`, `CYX_EXP_EXPIRED`), the error carries that code,
  `source` still names the neighbor, and `upstream` keeps the neighbor's error whole.
- **ERR-3.7.** Automatic retries of errors that come from a neighbor follow PRF-5 and
  nothing else: no rule of this chapter adds a retry.

## ERR-4 The registry by area

- **ERR-4.1.** Every code is defined in the `## Errors` table of the chapter that owns its
  area, with the columns Code, When, Class, Message and Rule. Nothing is left for an issue:
  the specification fixes a code before the issue that implements it is created (FLU-4.2),
  and an implementer who needs a code that does not exist opens a `spec-defect` issue
  (FLU-7). A code never exists in code alone.
- **ERR-4.2.** The areas. A chapter that is not in this table uses its rule prefix of CNV-1
  as its area (for example `CYX_DSH_`, `CYX_NAV_`). A check fails on a code whose area is
  neither:

  | Prefix | Area | Chapter |
  |---|---|---|
  | `CYX_CON_` | Reading a contract | 11.1 |
  | `CYX_EDIT_` | Edits | 11.3 |
  | `CYX_CHECK_` | Findings of the check | 11.9 |
  | `CYX_VIEW_` | View state and panel requests | 11.4 |
  | `CYX_ACT_` | Activity records | 11.5 |
  | `CYX_EVENT_` | Event streams | 11.5 |
  | `CYX_LIB_` | Entries and folders | 11.6 |
  | `CYX_LINK_` | Public links | 11.6 |
  | `CYX_PERSON_` | The person's own record | 11.6 |
  | `CYX_HOST_` | Pieces | 11.7 |
  | `CYX_HTTP_` | The HTTP binding | 11.8 |
  | `CYX_SIGN_` | Sign-in | 12 |
  | `CYX_STO_` | Storage | 13 |
  | `CYX_CHT_` | Charts | 14 |
  | `CYX_PVT_` | Pivot table and drill | 15 |
  | `CYX_MAP_` | Maps | 16 |
  | `CYX_RCT_` | Receipt | 17 |
  | `CYX_EXP_` | Export and import | 18 |
  | `CYX_ADM_` | Administration, configuration and limits of use | 19 |
  | `CYX_CHG_` | What changed | 25 |

- **ERR-4.3.** Two general codes have no area (CNV-2.2): `CYX_INTERNAL` and
  `CYX_NOT_YET_AVAILABLE`, defined in the Errors table of this chapter. No other code may
  lack an area.

## ERR-5 What the person sees

- **ERR-5.1.** In a panel: the state "error" of 10.5, with a title in plain words, one
  sentence of what to do, "Retry" when it can help, and the request identifier under
  "Details". The other panels keep working.
- **ERR-5.2.** For the whole screen (not signed in, maintenance, no access): one screen with
  the same four parts as ERR-5.1 and nothing else that needs what failed.
- **ERR-5.3.** While saving in the editor: the change stays on screen marked "not saved",
  with the reason; nothing typed is lost (10.8).
- **ERR-5.4.** Connection lost: one notice for the screen; requests are tried again when it
  returns, as PRF-5 allows. Figures already shown follow ERR-5.9.
- **ERR-5.5.** Texts never blame the person, never show a code as the main message, and
  never say "error" alone.
- **ERR-5.6.** Errors are announced to screen readers once, where they happen, through the
  live region of NAV-6.9, without moving focus unless the whole screen changed.
- **ERR-5.7.** One state, one text. Every text a person can read is a key of the text
  catalog (ENG-3.17), and one state has one key: the same words wherever that state is
  shown, on every screen and at every door. A text quoted in this specification is the
  English value of its key; two wordings for one state are a defect of the specification.
  The moment of the data is one key, written "Data as of" at the start of a line and "data
  as of" inside a sentence.
- **ERR-5.8.** The codes of ERR-3.5 that forbid a retry show no "Retry" and no countdown that
  ends in a retry: they show their text and, when given, the time at which asking again can
  work.
- **ERR-5.9.** While the connection is lost (ERR-5.4), figures already shown keep their "data as
  of" (SC-12).
- **ERR-5.10.** **The texts of the codes.** Each code of the registry that is not a finding of
  the check has two keys of the text catalog: `error.<code>.title`, the title, and
  `error.<code>.action`, the one sentence of what to do (ERR-5.1), where `<code>` is the code
  in lower case without `CYX_` (`error.sign_failed.title`). The English title is the message of
  the registry; the other three values are in the table "The texts of the codes" below. The
  texts address the person as *usted* in Spanish. A screen that adds a time, a limit or a name
  to a text (ERR-5.8) does it with a message of its own, never by joining pieces (ENG-3.17).
  The findings of the check have their texts with the editor (0.10.0).

## ERR-6 The technical side

- **ERR-6.1.** The request identifier comes from the randomness and clock ports, is in
  every answer, and joins Ceyx's log with Accipiter's (ADM-6.2).
- **ERR-6.2.** The internal detail (the place in the code, the neighbor's own code and status)
  goes only to the technical log with that identifier, in the members of ADM-6.9, under the
  rules of ADM-6.3. A neighbor's free text is never logged.
- **ERR-6.3.** In the code every failure is a typed error with a code of the registry;
  nothing stops the process on purpose outside tests (ENG-3.1, ENG-3.2).


## The texts of the codes

The values of ERR-5.10. The English title of each code is its message in the registry
(`reference/error-codes.md`).

| Code | Title (es) | What to do (en) | What to do (es) |
|---|---|---|---|
| `CYX_ACT_CHAIN_BROKEN` | El registro de actividad no está completo. | Tell your administrator. | Avise a su administrador. |
| `CYX_ACT_NOT_ALLOWED` | No puede leer estos registros de actividad. | You can read your own activity in Preferences. | Puede leer su propia actividad en Preferencias. |
| `CYX_ACT_UNAVAILABLE` | El registro de actividad no está disponible. No se cambió nada. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_ADM_ACCIPITER_UNSUPPORTED` | Esta versión de Accipiter no es compatible. | Tell your administrator. | Avise a su administrador. |
| `CYX_ADM_ARGUMENTS_INVALID` | Los argumentos del comando no son válidos. | Run the command with --help to see its arguments. | Ejecute el comando con --help para ver sus argumentos. |
| `CYX_ADM_BRAND_LOGO` | El logotipo no se puede usar. | Use a PNG or WebP file within the limits of the logo. | Use un archivo PNG o WebP dentro de los límites del logotipo. |
| `CYX_ADM_CALL_TIMEOUT` | Esto tardó más de lo permitido. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_ADM_CALL_TOO_LARGE` | Esta solicitud es demasiado grande. | Ask for less at once. | Pida menos a la vez. |
| `CYX_ADM_CONFIG_INVALID` | La configuración no es válida. | Tell your administrator. | Avise a su administrador. |
| `CYX_ADM_MAINTENANCE` | Ceyx está en mantenimiento. | Come back in a while. | Vuelva dentro de un rato. |
| `CYX_ADM_NEIGHBOR_UNAVAILABLE` | Un servicio que Ceyx necesita no está disponible ahora. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_ADM_NOT_ADMINISTRATOR` | Solo un administrador puede hacer esto. | Ask your administrator. | Pídaselo a su administrador. |
| `CYX_ADM_OVERLOADED` | Ceyx tiene demasiado trabajo ahora. Vuelva a intentarlo en un momento. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_ADM_RESOURCE_INVALID` | Este archivo no se puede instalar. | Check the file and try another one. | Revise el archivo y pruebe con otro. |
| `CYX_ADM_RESOURCE_IN_USE` | Este recurso está en uso. | Choose what replaces it, then remove it. | Elija qué lo reemplaza y luego quítelo. |
| `CYX_ADM_SECRET_UNREADABLE` | No se puede leer un secreto de la configuración. | Tell your administrator. | Avise a su administrador. |
| `CYX_ADM_TOO_MANY_REQUESTS` | Demasiadas solicitudes. Espere un momento. | Wait a moment and try again. | Espere un momento y vuelva a intentarlo. |
| `CYX_CHECK_SCOPE_UNKNOWN` | La revisión se pidió para un elemento que el tablero no tiene. | Check the whole dashboard again. | Revise de nuevo todo el tablero. |
| `CYX_CHG_MODEL_INCOMPATIBLE` | El modelo de hoy no puede leer los datos de entonces. | Compare with a later date. | Compare con una fecha posterior. |
| `CYX_CHG_NOT_OFFERED` | «Qué cambió» no se ofrece aquí. | Open the dashboard itself to see it. | Abra el propio tablero para verlo. |
| `CYX_CHG_NO_EARLIER_VISIT` | No hay una visita anterior con la cual comparar. | Choose a date to compare with. | Elija una fecha con la cual comparar. |
| `CYX_CHG_THEN_NOT_KEPT` | Los datos de entonces ya no se conservan. | Compare with a later date. | Compare con una fecha posterior. |
| `CYX_CHT_COMPARISON_NO_RANGE` | La comparación necesita un rango de fechas. | Add a date range to the panel. | Agregue un rango de fechas al panel. |
| `CYX_CHT_PLACE_INVALID` | Este lugar no acepta este elemento. | Put it in another place of the panel. | Póngalo en otro lugar del panel. |
| `CYX_CON_CONTAINER_NESTED` | Aquí no se puede poner un contenedor. | Place it at the top level of the tab. | Póngalo en el primer nivel de la pestaña. |
| `CYX_CON_DESIGN_DEFAULTS_UNKNOWN` | El conjunto de valores de diseño no es conocido. | Move the dashboard to a set this Ceyx has. | Pase el tablero a un conjunto que este Ceyx tenga. |
| `CYX_CON_FIELD_MISSING` | Al documento le falta un campo obligatorio. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_FILTER_CYCLE` | Los filtros dependen unos de otros en círculo. | Remove one of the dependencies. | Quite una de las dependencias. |
| `CYX_CON_ID_INVALID` | Un identificador no tiene la forma aceptada. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_ID_REPEATED` | Un identificador se usa dos veces. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_IMAGE_FORMAT` | La imagen no es un archivo PNG, JPEG o WebP. | Use a PNG, JPEG or WebP file. | Use un archivo PNG, JPEG o WebP. |
| `CYX_CON_IMAGE_TOO_LARGE` | La imagen supera un límite. | Use a smaller image. | Use una imagen más pequeña. |
| `CYX_CON_INTENT_ITEM_UNKNOWN` | La intención nombra algo que no está en el catálogo. | Ask again with what the catalog has. | Pida de nuevo con lo que el catálogo tiene. |
| `CYX_CON_INTENT_NOT_SATISFIABLE` | La intención no se puede convertir en un panel. | Ask for something simpler. | Pida algo más simple. |
| `CYX_CON_LIMIT` | El documento supera un límite del contrato. | Make it smaller and send it again. | Redúzcalo y envíelo de nuevo. |
| `CYX_CON_LINK_SCHEME` | Un enlace debe ser una dirección https. | Write an address that starts with https://. | Escriba una dirección que empiece con https://. |
| `CYX_CON_NOT_JSON` | El documento no es JSON válido. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_NUMBER_INVALID` | Un número del documento no es un entero dentro del rango aceptado. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_OPERATOR_TYPE` | El operador del filtro no corresponde al campo. | Choose another operator. | Elija otro operador. |
| `CYX_CON_PLACEMENT_OVERLAP` | Dos paneles se superpondrían o un panel queda fuera de la cuadrícula. | Move the panel to a free place. | Mueva el panel a un lugar libre. |
| `CYX_CON_PLACE_UNKNOWN` | El panel tiene un lugar o una opción que su tipo no tiene. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_REFERENCE_UNRESOLVED` | El documento nombra un elemento que no tiene. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_STRUCTURE_INVALID` | La estructura de pestañas no es válida. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_TEXT_NOT_NORMALIZED` | Un texto del documento no está en la forma NFC. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_TYPE_UNKNOWN` | El tipo del panel no es conocido. | Choose a panel type this Ceyx has. | Elija un tipo de panel que este Ceyx tenga. |
| `CYX_CON_UNKNOWN_CONTRACT` | El contrato del documento no es conocido. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_UNKNOWN_FIELD` | El documento tiene un campo que el contrato no tiene. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_VALUE_INVALID` | Un valor del documento no se acepta. | Correct the document and send it again. | Corrija el documento y envíelo de nuevo. |
| `CYX_CON_VERSION_UNSUPPORTED` | Esta versión del contrato no es compatible. | Reload the page to get the current version. | Vuelva a cargar la página para obtener la versión actual. |
| `CYX_DSG_BRAND_REFUSED` | El color de la marca no se puede usar. | Choose another brand color. | Elija otro color de marca. |
| `CYX_DSG_PALETTE_REFUSED` | La paleta de gráficos no se puede usar. | Choose other colors for the palette. | Elija otros colores para la paleta. |
| `CYX_DSG_TYPEFACE_REFUSED` | A la tipografía le faltan caracteres que Ceyx necesita. | Choose a typeface with Spanish and English characters. | Elija una tipografía con los caracteres del español y del inglés. |
| `CYX_EDIT_ACCEPT_REFUSED` | Este hallazgo no se puede aceptar. | Correct what it points to. | Corrija lo que señala. |
| `CYX_EDIT_BASE_CHANGED` | Otra persona cambió el borrador primero. | Bring their changes, then try again. | Traiga sus cambios y vuelva a intentarlo. |
| `CYX_EDIT_BASE_UNKNOWN` | El cambio se hizo sobre una versión que este borrador no tiene. | Open the draft again. | Abra de nuevo el borrador. |
| `CYX_EDIT_IN_USE` | El elemento todavía se usa en este tablero. | Remove its uses first. | Quite primero sus usos. |
| `CYX_EDIT_KEY_REUSED` | La clave del cambio ya se usó para otro cambio. | Send the change with a new key. | Envíe el cambio con una clave nueva. |
| `CYX_EDIT_LINKED_PANEL` | Un panel de la biblioteca enlazado se cambia en la biblioteca o después de desenlazarlo. | Change it in the library, or unlink it first. | Cámbielo en la biblioteca, o desenlácelo primero. |
| `CYX_EDIT_NOT_ALLOWED` | No puede hacer este cambio aquí. | Ask someone who can edit this folder. | Pídaselo a alguien que pueda editar esta carpeta. |
| `CYX_EDIT_OPERATION_UNKNOWN` | El cambio tiene una operación que no existe. | Correct the change and send it again. | Corrija el cambio y envíelo de nuevo. |
| `CYX_EDIT_OVERLAP` | El panel se superpondría con otro. | Move the panel to a free place. | Mueva el panel a un lugar libre. |
| `CYX_EDIT_PLACEHOLDER_UNKNOWN` | El cambio usa un marcador para un elemento que no crea. | Correct the change and send it again. | Corrija el cambio y envíelo de nuevo. |
| `CYX_EDIT_PROPOSAL_OUT_OF_DATE` | La propuesta está desactualizada y hay que pedirla de nuevo. | Ask for the proposal again. | Pida la propuesta de nuevo. |
| `CYX_EDIT_RESULT_INVALID` | El cambio dejaría el tablero en una forma que no es válida. | Undo it, or change something else first. | Deshágalo, o cambie primero otra cosa. |
| `CYX_EDIT_TARGET_UNKNOWN` | El cambio nombra un elemento que el borrador no tiene. | Open the draft again. | Abra de nuevo el borrador. |
| `CYX_EVENT_TOO_MANY_STREAMS` | Demasiadas ventanas abiertas reciben avisos. | Close a window of Ceyx you no longer use. | Cierre una ventana de Ceyx que ya no use. |
| `CYX_EXP_BACKGROUND_NOT_ALLOWED` | Esta exportación es demasiado grande para hacerla ahora. | Filter to less data and export again. | Filtre menos datos y exporte de nuevo. |
| `CYX_EXP_EXPIRED` | El resultado de esta exportación ya no se conserva. | Export again. | Exporte de nuevo. |
| `CYX_EXP_FAILED` | La exportación se interrumpió. | Export again. | Exporte de nuevo. |
| `CYX_EXP_FORMAT` | Este formato no se ofrece para lo que se pidió. | Choose another format. | Elija otro formato. |
| `CYX_EXP_IMPORT_BUSY` | Otra importación está en curso. | Wait until it ends. | Espere a que termine. |
| `CYX_EXP_IMPORT_INVALID` | El archivo no es un archivo de tablero válido. | Check the file and try another one. | Revise el archivo y pruebe con otro. |
| `CYX_EXP_IMPORT_TOO_LARGE` | El archivo es más grande de lo que un límite permite. | Use a smaller file. | Use un archivo más pequeño. |
| `CYX_EXP_NOT_ALLOWED` | Aquí no se permite exportar. | Ask your administrator. | Pídaselo a su administrador. |
| `CYX_EXP_NOT_CURRENT` | Los datos en pantalla ya no son actuales. Actualice y exporte de nuevo. | Update the data, then export again. | Actualice los datos y exporte de nuevo. |
| `CYX_EXP_NOT_FOUND` | Exportación no encontrada. | Export again. | Exporte de nuevo. |
| `CYX_EXP_PERMISSIONS_CHANGED` | Sus permisos cambiaron desde que pidió esta exportación. | Export again. | Exporte de nuevo. |
| `CYX_EXP_TOO_LARGE` | La exportación es más grande de lo que un límite permite. | Filter to less data and export again. | Filtre menos datos y exporte de nuevo. |
| `CYX_EXP_TOO_MANY` | Demasiadas exportaciones a la vez. | Wait until one ends. | Espere a que termine una. |
| `CYX_HOST_FILE_HASH` | Esta parte de la aplicación no se pudo cargar. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HOST_FILE_NOT_FOUND` | No encontrado. | Go back to the start. | Vuelva al inicio. |
| `CYX_HOST_MANIFEST_REFUSED` | El manifiesto de un módulo no es válido. | Tell your administrator. | Avise a su administrador. |
| `CYX_HOST_MESSAGE_REFUSED` | El mensaje no es válido. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HOST_MODULE_TIMEOUT` | Esta parte de la aplicación tardó demasiado en responder. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_HOST_MODULE_UNAVAILABLE` | Esta parte de la aplicación no está disponible ahora. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_HOST_PIECE_NOT_READY` | Esta parte de la aplicación no arrancó a tiempo. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HOST_PIECE_STOPPED` | Esta parte de la aplicación se detuvo. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HOST_REFERENCE_INVALID` | La referencia no es válida. | Go back to the start. | Vuelva al inicio. |
| `CYX_HOST_REQUEST_REFUSED` | Esta solicitud no está permitida. | Ask your administrator. | Pídaselo a su administrador. |
| `CYX_HOST_REQUEST_TOO_LARGE` | La solicitud es más grande que el límite. | Ask for less at once. | Pida menos a la vez. |
| `CYX_HOST_TOO_MANY_MESSAGES` | Demasiadas solicitudes. Vuelva a intentarlo en un momento. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_HTTP_BODY_INVALID` | No se puede leer el cuerpo de la solicitud. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HTTP_BODY_TOO_LARGE` | La solicitud es demasiado grande. | Send less at once. | Envíe menos a la vez. |
| `CYX_HTTP_CURSOR_INVALID` | Esta posición de la lista ya no es válida. Empiece la lista de nuevo. | Open the list again. | Abra la lista de nuevo. |
| `CYX_HTTP_DOWNLOAD_NOT_FOUND` | Esta descarga no está disponible. | Ask for it again. | Pídala de nuevo. |
| `CYX_HTTP_HEADER_MISSING` | A esta solicitud le falta un encabezado obligatorio. | Reload the page. | Vuelva a cargar la página. |
| `CYX_HTTP_NOT_ACCEPTABLE` | Este resultado es demasiado grande para una sola respuesta JSON. | Ask for it in parts. | Pídalo por partes. |
| `CYX_HTTP_ORIGIN` | Esta solicitud vino de otro sitio. | Open Ceyx from its own address. | Abra Ceyx desde su propia dirección. |
| `CYX_HTTP_PARAMETER_INVALID` | Un parámetro de esta solicitud no es válido. | Open the list again. | Abra la lista de nuevo. |
| `CYX_HTTP_ROUTE_NOT_FOUND` | No encontrado. | Go back to the start. | Vuelva al inicio. |
| `CYX_HTTP_VERSION_UNSUPPORTED` | Esta versión del contrato no es compatible. | Reload the page to get the current version. | Vuelva a cargar la página para obtener la versión actual. |
| `CYX_INTERNAL` | Algo falló. | Try again. If it happens again, give your administrator the request identifier. | Vuelva a intentarlo. Si vuelve a pasar, dé a su administrador el identificador de la solicitud. |
| `CYX_LAY_PRINT_TOO_LARGE` | Demasiados paneles para imprimir a la vez. Imprima una pestaña a la vez. | Print one tab at a time. | Imprima una pestaña a la vez. |
| `CYX_LIB_DEPTH` | Las carpetas no se pueden anidar más. | Put it in a folder higher up. | Póngala en una carpeta más arriba. |
| `CYX_LIB_FOLDER_CYCLE` | Una carpeta no se puede mover dentro de sí misma. | Choose another folder. | Elija otra carpeta. |
| `CYX_LIB_GROUP_UNKNOWN` | Este grupo no está declarado. | Choose a group of the list. | Elija un grupo de la lista. |
| `CYX_LIB_NAME_TAKEN` | Ese nombre ya se usa aquí. | Choose another name. | Elija otro nombre. |
| `CYX_LIB_NOT_ALLOWED` | No puede hacer esto aquí. | Ask someone who manages this folder. | Pídaselo a alguien que administre esta carpeta. |
| `CYX_LIB_NOT_FOUND` | No encontrado. | Go back to the library. | Vuelva a la biblioteca. |
| `CYX_LIB_NOT_PUBLISHABLE` | Este borrador no se puede publicar hasta que pase su revisión. | Correct what the check found. | Corrija lo que encontró la revisión. |
| `CYX_LIB_PANEL_IN_USE` | Este panel de la biblioteca está en uso. | Unlink it from the dashboards that use it first. | Desenlácelo primero de los tableros que lo usan. |
| `CYX_LIB_PROGRAM_NOT_ALLOWED` | Un programa no puede hacer esto. | Do it in Ceyx yourself. | Hágalo usted en Ceyx. |
| `CYX_LIB_STATE_CHANGED` | Este elemento cambió. Cárguelo de nuevo. | Load it again. | Cárguelo de nuevo. |
| `CYX_LIB_TOO_MANY` | Se alcanzó el límite de elementos. | Remove one you no longer need. | Quite uno que ya no necesite. |
| `CYX_LIB_WRONG_STATE` | Esto no se puede hacer con este elemento ahora. | Load the item again to see its state. | Cargue el elemento de nuevo para ver su estado. |
| `CYX_LINK_BUSY` | Este enlace está ocupado. Vuelva a intentarlo en breve. | Try again shortly. | Vuelva a intentarlo en breve. |
| `CYX_LINK_LIMITS_EXCEED_LANE` | Los límites de los enlaces públicos superan lo que Accipiter permite. | Lower the limits of the links. | Baje los límites de los enlaces. |
| `CYX_LINK_NOT_AVAILABLE` | Este enlace no está disponible. | Ask whoever shared it for a new one. | Pida uno nuevo a quien lo compartió. |
| `CYX_LINK_PASSWORD_REQUIRED` | Este enlace necesita su contraseña. | Type the password of the link. | Escriba la contraseña del enlace. |
| `CYX_LINK_QUOTA` | Este enlace llegó a su límite de hoy. | Come back tomorrow. | Vuelva mañana. |
| `CYX_LINK_TOO_MANY_ATTEMPTS` | Demasiados intentos. Vuelva a intentarlo más tarde. | Wait, then try again. | Espere y vuelva a intentarlo. |
| `CYX_LINK_VERSION_INVALID` | Un enlace público necesita una versión publicada. | Publish the dashboard first. | Publique primero el tablero. |
| `CYX_MAP_BOUNDARIES_MISSING` | Los límites que usa este mapa no están instalados. | Tell your administrator. | Avise a su administrador. |
| `CYX_MAP_FILE_INVALID` | El archivo del mapa no se puede leer. | Check the file and try another one. | Revise el archivo y pruebe con otro. |
| `CYX_MAP_PROPERTY_MISSING` | Los límites ya no tienen la propiedad que usa este mapa. | Choose another property for the map. | Elija otra propiedad para el mapa. |
| `CYX_MAP_RESOURCE_NOT_FOUND` | No encontrado. | Choose another map resource. | Elija otro recurso de mapa. |
| `CYX_MAP_TOO_LARGE` | El archivo del mapa es más grande que el límite. | Use a smaller file. | Use un archivo más pequeño. |
| `CYX_MDL_ITEM_NOT_FOUND` | No encontrado. | Go back to the model explorer. | Vuelva al explorador del modelo. |
| `CYX_NAV_SHORTCUT_REFUSED` | Esta combinación de teclas no se puede usar. | Choose another combination. | Elija otra combinación. |
| `CYX_NAV_VIEW_LIMIT` | Llegó al número de vistas de este tablero. | Delete a view you no longer use. | Borre una vista que ya no use. |
| `CYX_NAV_VIEW_NAME_TAKEN` | Ya tiene una vista con ese nombre. | Choose another name. | Elija otro nombre. |
| `CYX_NOT_YET_AVAILABLE` | Esta función no está disponible en esta versión. | It arrives in a later version of Ceyx. | Llega en una versión posterior de Ceyx. |
| `CYX_PERSON_NOT_FOUND` | Persona no encontrada. | Go back to the list of people. | Vuelva a la lista de personas. |
| `CYX_PERSON_PREFERENCE_INVALID` | Este valor de preferencia no se acepta. | Choose a value of the list. | Elija un valor de la lista. |
| `CYX_PERSON_STATE_CHANGED` | Su configuración cambió en otra ventana. | Your settings were loaded again; make the change again. | Su configuración se cargó de nuevo; haga el cambio otra vez. |
| `CYX_PERSON_TOO_MANY` | Se alcanzó el límite de elementos. | Remove one you no longer need. | Quite uno que ya no necesite. |
| `CYX_PVT_BLOCK_RANGE` | El bloque pedido está fuera de la tabla. | Scroll back into the table. | Vuelva a desplazarse dentro de la tabla. |
| `CYX_PVT_COPY_TOO_LARGE` | La selección tiene demasiadas celdas para copiar. | Select fewer cells, or export. | Seleccione menos celdas, o exporte. |
| `CYX_PVT_ORDER_TOO_LARGE` | La tabla tiene demasiadas filas para ordenarla por una columna de valores. | Filter to fewer rows first. | Filtre primero menos filas. |
| `CYX_PVT_TOO_MANY_COLUMNS` | La tabla tiene demasiadas columnas. | Filter to fewer columns. | Filtre menos columnas. |
| `CYX_RCT_INVALID` | El resultado no se pudo verificar con su recibo. | The figure is not shown. Tell your administrator. | La cifra no se muestra. Avise a su administrador. |
| `CYX_RCT_KEYS_UNAVAILABLE` | Las claves que verifican los recibos no están disponibles. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_RCT_NOT_FOUND` | Recibo no encontrado. | Open the figure again. | Abra la cifra de nuevo. |
| `CYX_RCT_SUMMARY_UNAVAILABLE` | El recibo del tablero ya no está disponible. | Open the dashboard again. | Abra el tablero de nuevo. |
| `CYX_SIGN_ACCIPITER_AUDIENCE` | Inició sesión, pero los datos no se pueden leer con su cuenta. Pregunte a su administrador. | Ask your administrator. | Pregunte a su administrador. |
| `CYX_SIGN_ACCIPITER_BRAKED` | Los datos no están disponibles por ahora. Vuelva a intentarlo más tarde. | Try again later. | Vuelva a intentarlo más tarde. |
| `CYX_SIGN_FAILED` | No se pudo iniciar sesión. | Try signing in again. If it happens again, ask your administrator. | Intente iniciar sesión de nuevo. Si vuelve a pasar, pregunte a su administrador. |
| `CYX_SIGN_NO_ROLE` | No tiene acceso a Ceyx. Pregunte a su administrador. | Ask your administrator for access. | Pida acceso a su administrador. |
| `CYX_SIGN_PROVIDER_UNAVAILABLE` | Iniciar sesión no está disponible por ahora. Vuelva a intentarlo más tarde. | Try again later. | Vuelva a intentarlo más tarde. |
| `CYX_SIGN_PUBLIC_UNAVAILABLE` | Este enlace no está disponible por ahora. Vuelva a intentarlo más tarde. | Try again later. | Vuelva a intentarlo más tarde. |
| `CYX_SIGN_REQUIRED` | Inicie sesión para continuar. | Sign in. | Inicie sesión. |
| `CYX_SIGN_SCOPE` | El token no permite esto. | Use a token with the scope this needs. | Use un token con el alcance que esto necesita. |
| `CYX_SIGN_SESSION_ENDED` | Su sesión terminó. | Sign in again. | Inicie sesión de nuevo. |
| `CYX_SIGN_TOKEN_INVALID` | El token no es válido. | Get a new token. | Obtenga un token nuevo. |
| `CYX_SIGN_TOO_MANY_ATTEMPTS` | Demasiados intentos. Vuelva a intentarlo en un momento. | Wait, then sign in again. | Espere y luego inicie sesión de nuevo. |
| `CYX_SIGN_TOO_MANY_FAILURES` | Demasiados intentos fallidos. Vuelva a intentarlo más tarde. | Wait, then try again. | Espere y vuelva a intentarlo. |
| `CYX_STO_ARCHIVE_EXISTS` | El archivo de respaldo ya existe. | Choose another file name. | Elija otro nombre de archivo. |
| `CYX_STO_ARCHIVE_INVALID` | El respaldo no se puede restaurar. | Use another backup. | Use otro respaldo. |
| `CYX_STO_CLOCK_SKEW` | El reloj de este servidor está mal. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_CONFLICT` | Otra persona cambió esto primero. | Load it again, then make your change. | Cárguelo de nuevo y haga su cambio. |
| `CYX_STO_CORRUPT` | Un objeto guardado está dañado. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_FOLDER_IN_USE` | Otro servidor de Ceyx está usando esta carpeta. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_FOLDER_UNSUPPORTED` | Esta carpeta no se puede usar para guardar datos. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_INDEX_BEHIND` | Este servidor se está poniendo al día. Vuelva a intentarlo. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_STO_LAYOUT_NEWER` | El almacén lo escribió un Ceyx más nuevo. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_NOT_EMPTY` | El almacén no está vacío. | Use an empty store. | Use un almacén vacío. |
| `CYX_STO_NOT_SUPPORTED` | Este almacén no hace lo que Ceyx necesita. | Tell your administrator. | Avise a su administrador. |
| `CYX_STO_READ_ONLY` | Ceyx está en solo lectura ahora. No se puede guardar nada. | Try again later; what you read still works. | Vuelva a intentarlo más tarde; lo que lee sigue funcionando. |
| `CYX_STO_ROLLBACK_REFUSED` | La vuelta atrás no se puede hacer ahora. | Stop every server first. | Detenga primero todos los servidores. |
| `CYX_STO_STORE_IN_USE` | Un servidor está usando el almacén. | Stop every server first. | Detenga primero todos los servidores. |
| `CYX_STO_UNAVAILABLE` | El almacenamiento no está disponible ahora. | Try again in a moment. | Vuelva a intentarlo en un momento. |
| `CYX_VIEW_ASK_REPEATED` | Un identificador de consulta está repetido. | Reload the page. | Vuelva a cargar la página. |
| `CYX_VIEW_NOT_ALLOWED` | Esta vista fija algo que aquí no está permitido. | Open the dashboard without the view. | Abra el tablero sin la vista. |
| `CYX_VIEW_OPEN_NOT_FOUND` | Esta apertura no se encontró. | Open the dashboard again. | Abra el tablero de nuevo. |
| `CYX_VIEW_PANEL_NOT_FOUND` | Este panel no se encontró. | Open the dashboard again. | Abra el tablero de nuevo. |
| `CYX_VIEW_PART_INVALID` | Esta parte no se puede pedir a este panel. | Open the dashboard again. | Abra el tablero de nuevo. |
| `CYX_VIEW_QUEUE_FULL` | Demasiadas consultas en espera. Vuelva a intentarlo más tarde. | Try again later. | Vuelva a intentarlo más tarde. |
| `CYX_VIEW_SELECTION_TOO_LARGE` | La selección tiene demasiados miembros. | Select fewer members. | Seleccione menos miembros. |
| `CYX_VIEW_STATE_INVALID` | El estado de la vista no es válido. | Open the dashboard without the view. | Abra el tablero sin la vista. |
| `CYX_VIEW_STORED_NOT_FOUND` | Este estado guardado no se encontró. | Open the dashboard without it. | Abra el tablero sin él. |
| `CYX_VIEW_TOO_LARGE` | El estado de la vista supera un límite. | Change fewer things at once. | Cambie menos cosas a la vez. |
| `CYX_VIEW_TOO_MANY_ASKS` | Demasiadas consultas a la vez. | Try again in a moment. | Vuelva a intentarlo en un momento. |

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_INTERNAL` | An unexpected failure | `internal` | Something failed. | CON-13.7, ERR-4.3 |
| `CYX_NOT_YET_AVAILABLE` | A function of a later version | `not_yet_available` | This function is not available in this version. | RDM-4.1, ERR-4.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every code the server can emit | Is in the registry, with message, rule and a text per language | ERR-1.2, ERR-1.8 |
| 2 | A dashboard of someone else and one that does not exist | Same answer, same body | ERR-1.5 |
| 3 | One panel's query fails | That panel in error; the rest work | ERR-1.6 |
| 4 | An Accipiter error with code `EQRY-04` | `upstream` keeps it; Ceyx class `internal`; the zero metric rises | ERR-3.1, ERR-3.2 |
| 5 | A metric removed from the model | `model_changed`; the author is offered a replacement when the model declares one | ERR-3.4, EDT-5.10 |
| 6 | `too_many_requests` on a read | The interface waits the seconds given and tries again once | ERR-2.3, PRF-5 |
| 7 | An unexpected failure | `CYX_INTERNAL`, request identifier, no detail; the server keeps serving | CON-13.7 |
| 8 | Any error message | No value, name, address or secret in it; no placeholder | ERR-1.4, ERR-1.8 |
| 9 | Save fails in the editor | Change kept on screen as "not saved" | ERR-5.3 |
| 10 | An error with a screen reader | Announced once, in place | ERR-5.6 |
| 11 | A Menura refusal with `location` and two `diagnostics` | `upstream` carries both unchanged | ERR-3.1 |
| 12 | Accipiter answers `ACC_LIM_QUOTA` with 7 200 seconds | The quota text with the time; no request sent again in the next 7 200 seconds unless the person asks | ERR-3.5, ERR-5.8 |
| 13 | Accipiter answers `ACC_SES_MODEL_INCOMPATIBLE`; `ACC_JOB_PERMISSIONS_CHANGED`; `ACC_JOB_NOT_READY` | `model_changed`; `not_allowed`; no error at all | ERR-3.5 |
| 14 | Any other Accipiter error of class `conflict` | Ceyx class `internal`; never the screen of an edit conflict | ERR-3.4 |
| 15 | A publication withdrawn while a dashboard is open | Panels "not current" with the withdrawn text | ERR-3.5 |
| 16 | A code with the prefix `CYX_FOO_` in the code base | The check fails | ERR-4.2 |
| 17 | A code used by the code base that no Errors table defines | The check fails | ERR-4.1 |
| 18 | The same state shown on two screens | One key; identical text | ERR-5.7 |
| 19 | A query refused by Accipiter for the person's permissions | "Not available with your permissions"; no name | ERR-3.3 |
| 20 | `CYX_EXP_EXPIRED` after `ACC_JOB_EXPIRED` | Ceyx code, `source` accipiter, `upstream` whole | ERR-3.6 |
| 21 | The connection is lost with figures on screen | The notice; each figure keeps its "data as of" | ERR-5.9 |
| 22 | The connection is lost on a screen, then returns | One notice; requests tried again as PRF-5 allows | ERR-5.4 |
| 23 | Every code of the registry that is not a finding | Its two keys in `es` and `en`; the English title equal to the message of the registry | ERR-5.10 |
| 24 | `CYX_SIGN_TOO_MANY_ATTEMPTS` shown with 30 seconds to wait | One message with the seconds as an argument, not the title followed by a number | ERR-5.10, ERR-5.8 |
