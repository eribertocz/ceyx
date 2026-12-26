# 1. Vision

## What Ceyx is
Ceyx is the BI application of Ornis: dashboards, charts, filters and a dashboard editor, all in
the browser. It shows what Accipiter answers. It has no data or business logic of its own: it
stores the definitions of dashboards, the map resources and the little it needs to work
(personal views, folders, links, sessions, the activity log; PRI-14), and never a result.

Ceyx is also the host of the platform's interface: it owns the frame, sign-in, navigation, search
and theme, and mounts inside it, isolated, the screens other modules contribute (11.7).

## Its name: calm and precision
Every module of the platform has the name of a bird. *Ceyx* is a genus of small kingfishers, and
the name fits the part of the platform that people see, for two reasons:

| | The bird | The application |
|---|---|---|
| Calm | In the Greek myth, Ceyx and Alcyone become kingfishers, and for some days the winds stop and the sea is still: the halcyon days | A screen shows at first sight only what is used most, and never overloads the person (UXQ-7) |
| Precision | It waits still, watches, and dives only when it sees its prey | A figure is shown only once its receipt is verified (PRI-4) |

**In one sentence:** Ceyx is where a company sees its data on dashboards and can trust every
figure. **As a motto:** calm to see, precision to decide.

The logo, the palette and the drawings of Ceyx say these two things, calm and precision
(chapter 30).

## Who it serves
| Who | What they do |
|---|---|
| Reader | Views, filters, explores and exports the dashboards shared with them, on a computer or a phone |
| Author | Also creates and edits dashboards, on a computer only |
| Ceyx administrator | Organizes folders and permissions, creates public links, manages the installation's resources |
| Program | Acts for a signed-in person through the program door: it builds drafts; it never publishes or shares |
| Public | Anyone, without an account, views public dashboards (with the link's password if the administrator sets one) |

## What it promises
1. Every number is exactly the one Accipiter delivered, with its receipt one click away. Never an
   approximate or truncated number.
2. Every person sees only what their permissions allow. No Ceyx role grants access to more data.
3. A dashboard does not change its figures while someone is looking at it. If there is new data,
   it says so, and the person decides when to update.
4. What you cannot see is not hinted at: no names, no counts, no reasons.
5. Nobody installs anything: only a browser.
6. Public dashboards for anyone, showing only the data the public identity may see.
7. Every dashboard is a document with history: it can be restored, exported and imported.

## What it is not
| It is not | Who does it |
|---|---|
| A semantic layer: it does not define metrics, joins or permissions | Menura |
| A query service or a data store | Accipiter, DuckLake, ClickHouse |
| A data loader or transformer | Mergus |
| Artificial intelligence | Nucifraga (later, as a side panel) |
| An identity provider: it stores no accounts and no passwords of people (the optional password of a public link belongs to no person) | The company's identity provider |
| A free-form SQL editor or a spreadsheet | — |
