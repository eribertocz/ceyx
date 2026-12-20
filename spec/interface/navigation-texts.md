# 10.4 Screens and navigation (continued): the texts of the screens

The second part of 10.4, split from `interface/navigation.md` only for length (CNV-1). It holds
the values of NAV-1.6 and no rule of its own.

## The texts of the screens of 0.2.0

The values of NAV-1.6, in the subset of ICU MessageFormat of ENG-3.17.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `frame.skip_link` | Skip to content | Saltar al contenido | NAV-6.1 |
| `frame.bar.label` | Main navigation | Navegación principal | NAV-6.6 |
| `frame.bar.expand` | Expand the bar | Expandir la barra | NAV-2.1 |
| `frame.bar.collapse` | Collapse the bar | Contraer la barra | NAV-2.1 |
| `screen.home` | Home | Inicio | NAV-1.1, NAV-2.1, NAV-2.3 |
| `frame.more` | More | Más | NAV-2.3 |
| `frame.menu.label` | Your menu | Su menú | NAV-2.1 |
| `screen.preferences` | Preferences | Preferencias | NAV-1.1 |
| `frame.menu.help` | Help | Ayuda | NAV-1.5 |
| `frame.menu.shortcuts` | Keyboard shortcuts | Atajos de teclado | NAV-1.5 |
| `frame.menu.sign_out` | Sign out | Cerrar sesión | SGN-7.1 |
| `frame.product_name` | Ceyx | Ceyx | ADM-10.3 |
| `frame.development` | Development mode: not for real use | Modo de desarrollo: no es para uso real | ADM-8.8 |
| `frame.connection_too_old.title` | This connection is too old for Ceyx | Esta conexión es demasiado antigua para Ceyx | ADM-8.11 |
| `frame.connection_too_old.action` | Ask your administrator to serve Ceyx over HTTP/2. | Pida a su administrador que sirva Ceyx con HTTP/2. | ADM-8.11 |
| `common.retry` | Retry | Reintentar | ERR-5.1 |
| `common.details` | Details | Detalles | ERR-5.1 |
| `common.request_id` | Request identifier: {id} | Identificador de la solicitud: {id} | ERR-5.1 |
| `common.close` | Close | Cerrar | NAV-6.9 |
| `common.continue` | Continue | Continuar | SGN-4.7 |
| `common.no_results` | No results | Sin resultados | DSG-6.3 |
| `common.error` | Error | Error | DSG-6.4 |
| `signin.button` | Sign in | Iniciar sesión | NAV-1.1 |
| `signin.sign_in_again` | Sign in again | Iniciar sesión de nuevo | SGN-10.1 |
| `signin.wait` | {seconds, plural, one {You can try again in # second.} other {You can try again in # seconds.}} | {seconds, plural, one {Puede intentarlo de nuevo en # segundo.} other {Puede intentarlo de nuevo en # segundos.}} | SGN-10.1, ERR-5.8 |
| `signin.language` | Language | Idioma | NAV-6.5 |
| `signin.help` | You will sign in with your company account. | Iniciará sesión con la cuenta de su empresa. | NAV-13.2 |
| `language.es` | Español | Español | NAV-6.5, DSG-9.2 |
| `language.en` | English | English | NAV-6.5, DSG-9.2 |
| `session.ending.minutes` | {minutes, plural, one {Your session ends in # minute.} other {Your session ends in # minutes.}} | {minutes, plural, one {Su sesión termina en # minuto.} other {Su sesión termina en # minutos.}} | SGN-4.7, SGN-10.1 |
| `session.ending.seconds` | {seconds, plural, one {Your session ends in # second.} other {Your session ends in # seconds.}} | {seconds, plural, one {Su sesión termina en # segundo.} other {Su sesión termina en # segundos.}} | SGN-4.7, SGN-10.1 |
| `notice.not_found.title` | This page does not exist. | Esta página no existe. | NAV-1.1, PRI-8 |
| `notice.not_found.action` | Go back to the start. | Vuelva al inicio. | NAV-1.1 |
| `notice.go_home` | Go to Home | Ir al inicio | NAV-1.1 |
| `notice.offline.title` | You are offline. | No tiene conexión. | NAV-1.1 |
| `notice.offline.action` | Ceyx tries again when the connection returns. | Ceyx lo intentará de nuevo cuando vuelva la conexión. | NAV-1.1 |
| `connection.lost` | The connection was lost. Ceyx tries again when it returns. | Se perdió la conexión. Ceyx lo intentará de nuevo cuando vuelva. | ERR-5.4 |
| `connection.back` | The connection is back. | La conexión volvió. | ERR-5.4 |
| `home.empty` | There is nothing here yet. | Aún no hay nada aquí. | NAV-1.1 |
| `preferences.intro` | Your choices follow you on every device and apply at once. | Sus elecciones le siguen en cada dispositivo y se aplican al instante. | NAV-14.2 |
| `preferences.sections` | Sections | Secciones | NAV-14.6 |
| `preferences.section.language` | Language and formats | Idioma y formatos | NAV-14.2 |
| `preferences.section.appearance` | Appearance | Apariencia | NAV-14.2 |
| `preferences.language` | Language | Idioma | DSG-9.2 |
| `preferences.formats` | Number and date formats | Formato de números y fechas | DSG-4.12 |
| `preferences.formats.example` | Example: {example} | Ejemplo: {example} | DSG-4.12 |
| `preferences.theme` | Theme | Tema | DSG-1.5 |
| `preferences.theme.light` | Light | Claro | DSG-1.5 |
| `preferences.theme.dark` | Dark | Oscuro | DSG-1.5 |
| `preferences.as_system` | As the system | Como el sistema | DSG-1.5, DSG-1.6, DSG-7.3 |
| `preferences.high_contrast` | High contrast | Alto contraste | DSG-1.6 |
| `preferences.high_contrast.hint` | Stronger text and borders, for easier reading. | Texto y bordes más marcados, para leer mejor. | NAV-14.2 |
| `preferences.on` | On | Activado | DSG-1.6, DSG-7.3 |
| `preferences.off` | Off | Desactivado | DSG-1.6 |
| `preferences.reduced_motion` | Reduce motion | Reducir el movimiento | DSG-7.3 |
| `preferences.reduced_motion.hint` | Fewer animations and movement on screen. | Menos animaciones y movimiento en pantalla. | NAV-14.2 |
| `preferences.density` | Density | Densidad | DSG-5.4 |
| `preferences.density.hint` | How much fits on a dashboard. | Cuánto cabe en un tablero. | NAV-14.2 |
| `preferences.density.dashboard` | As the dashboard | Como el tablero | DSG-5.4 |
| `preferences.density.comfortable` | Comfortable | Cómoda | DSG-5.4 |
| `preferences.density.compact` | Compact | Compacta | DSG-5.4 |
| `preferences.saved` | Saved | Guardado | CON-19.8 |
| `preferences.sessions` | Your sessions | Sus sesiones | SGN-4.6 |
| `preferences.sessions.hint` | Where you are signed in. End any session you do not recognize. | Dónde tiene la sesión iniciada. Termine la que no reconozca. | NAV-14.2 |
| `preferences.sessions.device.computer` | Computer | Computadora | SGN-4.15 |
| `preferences.sessions.device.tablet` | Tablet | Tableta | SGN-4.15 |
| `preferences.sessions.device.phone` | Phone | Teléfono | SGN-4.15 |
| `preferences.sessions.device.unknown` | Unknown device | Dispositivo desconocido | SGN-4.15 |
| `preferences.sessions.screen` | Screen mode | Modo pantalla | SGN-4.9 |
| `preferences.sessions.started` | Started {started} | Iniciada {started} | SGN-4.6 |
| `preferences.sessions.last_used` | Last used {last_used} | Último uso {last_used} | SGN-4.6 |
| `preferences.sessions.current` | This device | Este dispositivo | CON-44.2 |
| `preferences.sessions.end` | End session | Terminar sesión | CON-44.3 |
| `preferences.sessions.ended` | Session ended | Sesión terminada | CON-44.3 |
| `locale.es_es` | Spanish (Spain) | Español (España) | DSG-4.12 |
| `locale.es_mx` | Spanish (Mexico) | Español (México) | DSG-4.12 |
| `locale.es_ar` | Spanish (Argentina) | Español (Argentina) | DSG-4.12 |
| `locale.es_bo` | Spanish (Bolivia) | Español (Bolivia) | DSG-4.12 |
| `locale.es_cl` | Spanish (Chile) | Español (Chile) | DSG-4.12 |
| `locale.es_co` | Spanish (Colombia) | Español (Colombia) | DSG-4.12 |
| `locale.es_pe` | Spanish (Peru) | Español (Perú) | DSG-4.12 |
| `locale.es_us` | Spanish (United States) | Español (Estados Unidos) | DSG-4.12 |
| `locale.en_us` | English (United States) | Inglés (Estados Unidos) | DSG-4.12 |
| `locale.en_gb` | English (United Kingdom) | Inglés (Reino Unido) | DSG-4.12 |

## The texts of the base components of 0.3.0

The texts the components of 0.3.0 of DSG-10.3 draw themselves, in the subset of ICU MessageFormat
of ENG-3.17. The label of each component comes from the screen that uses it. A size (`{size}`)
is written in decimal units, `kB`, `MB` or `GB`, the largest that keeps the number at 1 or more,
with at most one decimal, in the person's formats (`Intl.NumberFormat` with `style: "unit"`). The
two errors of the File chooser are drawn in `negative` with its icon and `common.error`
(DSG-6.4), under the chooser, and the file is not chosen.

| Key | English | Spanish | Rule |
|---|---|---|---|
| `component.text_field.limit` | {count} of {limit} characters | {count} de {limit} caracteres | DSG-10.3 |
| `component.load_more` | Load {count} more | Cargar {count} más | DSG-10.3 |
| `component.load_more.done` | {count, plural, one {# more loaded} other {# more loaded}} | {count, plural, one {# más cargado} other {# más cargados}} | DSG-10.3 |
| `component.breadcrumb` | Folder path | Ruta de la carpeta | DSG-10.3 |
| `component.file.choose` | Choose a file | Elegir un archivo | DSG-10.3 |
| `component.file.drop` | or drop it here | o suéltelo aquí | DSG-10.3 |
| `component.file.accepts` | {kinds}, up to {size} | {kinds}, hasta {size} | DSG-10.3 |
| `component.file.remove` | Remove {name} | Quitar {name} | DSG-10.3 |
| `component.file.wrong_kind` | This kind of file cannot be used. Use {kinds}, up to {size}. | Este tipo de archivo no se puede usar. Use {kinds}, hasta {size}. | DSG-10.3 |
| `component.file.too_large` | This file is larger than {size}. | Este archivo supera {size}. | DSG-10.3 |
