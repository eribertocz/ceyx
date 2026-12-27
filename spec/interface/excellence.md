# 29. The bar of every screen

What every screen of Ceyx meets, in every version from 0.4.0, whatever it does. The other
chapters of the interface say what a screen is; this one says how good it must be, in numbers a
test reads. The maintainer asked for it on 2026-12-22, for all versions.

## UXQ-1 The walk of a screen

- **UXQ-1.1.** **The walk.** Each screen has a walk: a script that opens it, uses every function
  it has, brings each of its states (DSG-6.3) and leaves it, in a real browser. A new screen
  enters `main` with its walk; a changed one changes it. UXQ-1.2 to UXQ-1.9 are checked during
  every walk, and none has an exception list.
- **UXQ-1.2.** **Nothing jumps.** The layout shift the browser reports outside the 500 ms after a
  press is 0, from the first drawing to the last. What arrives later has its place kept
  (DSG-6.3). Measured in Chromium, the browser that reports it.
- **UXQ-1.3.** **It answers at once.** Every press shows its first visible answer within the bound
  of PRF-8.5, on every screen that exists, and not only on the four it began with.
- **UXQ-1.4.** **Movement is cheap and never in the way.** A transition or an animation of the
  page changes only `transform` and `opacity`; the marks of a chart, which are drawn, follow
  DSG-7.2. A press during a movement acts at once: nobody waits for a movement to end.
- **UXQ-1.5.** **Every width.** At 320, 390, 600, 834, 1 024, 1 440, 1 920, 2 560 and 3 840 CSS
  pixels, no part leaves the window, covers another or scrolls in a second direction outside
  LAY-1.11, and a text that is shortened gives its whole text (DSG-6.1).
- **UXQ-1.6.** **Nothing is lost.** After a refusal, a failure or a lost connection, what the
  person typed and chose in a form or a dialog is still there, and trying again takes one press.
  Two presses on one control do its act once.
- **UXQ-1.7.** **One thing, one look.** The same act has the same component, icon and text on every
  screen. The walks of all screens together give one list of act, icon and text; an act with two
  icons or two texts, and an icon with two meanings, fail. Every color, size of text, space,
  radius and duration the browser computed on the screen is a value of the design system
  (DSG-1).
- **UXQ-1.8.** **One main act.** A screen or an open dialog shows at most one Primary Button
  (DSG-10.5).
- **UXQ-1.9.** **Few presses.** The walk counts the presses of each task from the screen where it
  begins, without those that type a value or choose it from a list: at most 3 by pointer, and
  the same task done with the keyboard alone. The counts are committed; a count that grows fails.
  A dialog that confirms what cannot be undone counts and is never removed to save a press. In
  the editor EDT-26.8 counts instead.

## UXQ-2 Before it is built

- **UXQ-2.1.** **Every control has a task.** The plan of a version lists, for each new screen, the
  tasks a person does there. A control that serves none of them is not specified. When one
  default serves the readers of the screen, there is no option for it.
- **UXQ-2.2.** **A choice is backed.** A choice of interface or of technology that shapes more than
  one screen states, where it is made, what was compared and the primary source or the
  measurement that decided it.
- **UXQ-2.3.** **No debt.** A screen that misses a rule of this chapter is an open defect of its
  version, and the version is not released with it (RDM-3). A bound is lowered in quality only by
  the maintainer, in a specification pull request that says why.
- **UXQ-2.4.** **Compared before it is planned.** Before the plan of a version that brings a
  component or a function of the editor, the specification author compares it with what the best
  professional tools of the day do, from their public documentation and from published research,
  and writes in `decisions/`, by function and naming no product (FLU-10.2): what they all do and
  Ceyx does not, why each such thing is taken or left, and in what Ceyx is better, with the
  number that shows it. A gap left without a reason stops the plan. Libraries are looked at
  again in the same document (ENG-7).

## UXQ-3 Every component that shows or asks for data

This section covers each type of CHT-2.5, each map, each control of DSH-2, the detail window and
every component a later version adds to a dashboard.

- **UXQ-3.1.** **The sheet of a component.** Each has one page of a gallery, built from the
  application's own code and opened with the previews (CIN-3.6), that draws it in every size
  class (LAY-1.12), state (DSH-6), appearance (TST-2.3) and option it has. A component without
  its sheet does not enter `main`. The gallery is never in the release.
- **UXQ-3.2.** **Hard data.** The sheet draws it too with each of these, where the component takes
  it: no row; one row; no value among values; all values equal; zero; negative with positive;
  values a million times apart; names of 200 characters, names without a space, names in Arabic,
  Chinese and emoji; the "most" of CHT-6.2. Every one is an image test, and none cuts a figure,
  covers a label with another or needs the author to correct it.
- **UXQ-3.3.** **Large data is not slow.** With its "most" of CHT-6.2, a component is drawn within
  500 ms of the last byte of its answer, at the 95th percentile, and answers the pointer, the
  keyboard and a selection within PRF-1.7, on the reference computer. Movement keeps 60 frames
  per second (PRF-1.1). [to measure before the version that brings each]
- **UXQ-3.4.** **The defaults are the finished work.** With its places filled and no option
  touched, a component passes every rule of chapter 10.6. Each option says what it changes in the
  words of the author, shows its effect at once, and returns to its default with one press
  (EDT-8.2).
- **UXQ-3.5.** **One component, one place.** A type lives in one folder: how it is drawn, its
  options, its texts, its table view and its sheet. The rest of the application knows it only
  through the catalog of types; `boundaries` fails when another module names a type. So a type
  is added, or its engine changed (CHT-2.4), without touching another one.
- **UXQ-3.6.** **No two that do the same.** What two components share (axes, legend, detail window,
  list of values, calendar, skeleton) exists once and both use it.

## UXQ-4 The builder of dashboards

- **UXQ-4.1.** **It keeps up with the hand.** With a tab of 50 panels on the reference computer:

| What | Budget |
|---|---|
| The editor open and ready, from the press on "Edit", the dashboard already drawn | 1 s, median |
| Moving or resizing a panel, the others making room | 60 frames per second (PRF-1.1) |
| An option of Look, from the press to its effect on the canvas | 100 ms, 95th percentile |
| Undo and redo of any step | 100 ms, 95th percentile |
| The search of the catalog, of the options and of what exists, from the key | 100 ms, 95th percentile, over 10 000 items |

  An option that asks data shows the panel's own waiting state (DSH-6) within the same 100 ms.
  [to measure before 0.10.0]
- **UXQ-4.2.** **Free where it matters.** The author decides the place, the size and the order of
  every panel, to one column and one row, in each of the three arrangements (LAY-1.5).
  Others make room only while the author moves or resizes a panel (EDT-7.3); adding one, or a
  proposal not accepted, moves nothing they placed (CON-5.4). Panels do not overlap (LAY-1.1): that
  is what keeps a dashboard readable on a phone, on paper and by a screen reader.
- **UXQ-4.3.** **From nothing to published.** A person who never used Ceyx, with a model of 50
  metrics and a written guide of one sentence, builds and publishes a dashboard of three charts,
  one table and one filter in at most 10 minutes. It is one of the tasks of TST-2.6; everybody
  but one reaches it, or the version waits.

## UXQ-5 How it moves and how it feels

The maintainer asked on 2026-12-23 that the finish go beyond the sketch they approve: the sketch
says how a screen looks, and this section how it behaves in the hand.

- **UXQ-5.1.** **One grammar of movement.** These are the movements of the application, and no
  screen or component has another. Each says where a thing comes from or goes to. Durations and
  easings are those of DSG-7:

| What happens | How it moves |
|---|---|
| A press on a Button, a card or an item of a bar | It shrinks to 0.98 at once and returns on release: `duration.touch` |
| A menu, a Select, a tooltip | It grows from 0.96, with its opacity, out of the corner next to what opened it: `duration.open`, `easing.enter` |
| A dialog | It rises 8 px and grows from 0.98, with its opacity, and the scrim fades: `duration.open`, `easing.enter`. Under 640 px it comes up from the lower edge |
| Any of them closing | The same way back: `duration.touch`, `easing.exit` |
| Another screen | Only the content fades and rises 8 px: `duration.open`. The bars do not move |
| The mark of the chosen item in tabs and segmented controls | It slides from the old one to the new one: `duration.open`, `easing.move` |
| An item leaves, enters or changes place in a list | It fades; the others slide to their place: `duration.open`, `easing.move` |
| The left bar expands or contracts | The content slides to its new place: `duration.open`, `easing.move` |
| The choices of a screen that asks for one (REL-6.1) | The `h1`, the line under it and each choice fade and rise 8 px, 30 ms after the one before: `duration.move`, `easing.enter` |
| A row that leads somewhere is pointed at | Its colors change and its chevron moves 4 px to the end: `duration.touch`. The surface behind it slides from the row before: `duration.open`, `easing.move` |
| The light that follows a choice (REL-6.1) | It goes to the height of the row, and the drawing of the hero 6 px: `duration.move`, `easing.enter`. It comes and goes with a fade: `duration.open` |
| An offer comes (NAV-21.17) | It rises 16 px and grows from 0.96, with its opacity: `duration.open`, `easing.enter`. The light behind it fades in, and its icon turns half a turn once: `duration.move`, `easing.enter`. Another count: its words fade and rise 6 px, and the icon turns once more |
| An offer goes | The same way back: `duration.touch`, `easing.exit` |
| An item another person changed is shown (NAV-21.17) | Its light comes with it, and fades: `duration.move`, `easing.exit` |
| What was awaited arrives | It takes the place of its skeleton with a fade: `duration.touch` |

- **UXQ-5.2.** **It is never in the way.** A movement reversed halfway goes back from where it is,
  without a jump, and none waits in a queue. Nothing moves by itself, repeats or calls attention,
  except the marks of waiting and an offer, once for what it says. No movement delays the act it shows. A press answers at once,
  what it opens is drawn next, and the movement starts when that is drawn, at the latest 100 ms after
  the press. What a person did not ask for with that press, read behind, is drawn when the movement
  ends. What they wait for is drawn at once when nothing moves; when it arrives during a movement,
  drawing it would stop that movement for a moment, so it is drawn when the movement ends, at most
  250 ms after it arrived. Reduced motion is DSG-7.3.
- **UXQ-5.3.** **It is smooth on an ordinary phone.** Each movement of UXQ-5.1 and the scrolling of
  each list keep 60 frames per second (PRF-1.1) with the processor slowed 4 times and lists of
  10 000 items. Measured every night, beside PRF-8.5. [to measure before 0.4.0]
- **UXQ-5.4.** **Seen as a film.** Each movement of UXQ-5.1 has image tests of its start, its 25,
  50 and 75 % and its end, with the clock of the animation set by the test, in the light and dark
  themes. The preview (CIN-3.6) plays them, so that the maintainer sees the movement and not only
  its end.
- **UXQ-5.5.** **What is the person's own does not wait.** A favorite, a pin and a preference show
  their new state in the frame after the press, before the server answers. A refusal brings back
  the old state with the notice of its code (ERR-5.10). An act on what others share waits for the
  server and says so (DSG-6.3).
- **UXQ-5.6.** **Seen as the server sends it.** The application is tested, measured and shown in the
  preview with the content policy of ADM-8.9, and a test fails when the browser refuses anything
  because of it. Every icon and picture of the application is a file Ceyx serves: none is written
  into a script or a style sheet. An icon drawn for the first time makes no task of its own.

## UXQ-6 How the interface is made

- **UXQ-6.1.** **The look lives in one place.** Colors, shadows, radii, type and movements are in the
  design layer and the base components. A screen only places components: its styles set layout and
  nothing else, and `styles` fails otherwise. So a change of look touches no screen.
- **UXQ-6.2.** **It does not grow with the data or with time.** A list of 10 000 items keeps at most
  200 rows in the page. After its walk is done 50 times in one window, a screen holds no
  element that left the page, and its memory is at most 10 % above that after the 5th, without
  the code the engine of the browser compiled, which grows with use and not with what Ceyx holds.
  The whole memory, that code in it, is a record (PRF-8.1). Measured every night.
  [to measure before 0.4.0]
- **UXQ-6.3.** **It does not get heavier.** Each screen is a chunk of its own, loaded when it is
  first opened and prepared when a pointer or the focus reaches its link. The bytes of the entry
  chunk and of each screen are committed; a pull request that raises one by more than 2 % says
  why, and the bound of PRF-3.17 never rises for a look.
- **UXQ-6.4.** **Used before it is shown.** Before the maintainer is asked to see a pull request that
  draws a screen, the specification author uses its preview at 390 and 1 440 px, in the light and
  dark themes, with the keyboard alone and with reduced motion, compares it with the approved
  sketch, and writes in the pull request what they found. A finish below the sketch, in one
  detail, is a blocking finding (FLU-6.2). A finish above it needs no new sketch while no part, text
  or place changes.

## UXQ-7 Simple at first sight

The maintainer asked for it on 2026-12-25, for every screen, from 0.5.0: a screen never
overwhelms; at first sight it shows only what is most used and what is required, and it is easy,
friendly and understood without help.

- **UXQ-7.1.** **One question for each screen.** The sketch of a screen (FLU-6.6) opens with one
  sentence that says what the person comes to do or to know there. What answers it is what stands
  out: the largest text or the Primary Button. A screen that needs two sentences is two screens,
  or a screen and a dialog.
- **UXQ-7.2.** **Few things in sight.** Without a press, the content of a screen shows at most 5
  controls of its own, and each row or card of a list at most its name, 4 facts and 2 controls,
  its menu among them. The frame, the areas of Administration, the rows, the fields of a form and
  what an author placed on a dashboard are not counted. The walk of the screen counts them
  (UXQ-1.1). The editor follows EDT-26 instead.
- **UXQ-7.3.** **The rest is one press away.** What is less used is in the menu of its item, under
  "More" or behind an arrow that opens it, always where the person expects it and with a name that
  says what is inside. Nothing is taken away: UXQ-1.9 still holds.
- **UXQ-7.4.** **What is never hidden to look simple.** An error, a refusal, the moment of the data
  and the mark of data that is past or stale (PRI-11), the mark of a figure that was not verified
  (PRI-4), what an act will change before it is done, and that a list holds more than it shows.
  Each says it in one short line, and its detail is one press away.
- **UXQ-7.5.** **Plain words.** A text at first sight has at most 20 words in one sentence, uses the
  words of a person who works with the figures and no word of how Ceyx is made. A code, an
  identifier or a technical name shows only in a detail the person opens. An empty screen says
  what it is for and offers the first step.
- **UXQ-7.6.** **Long things start short.** A hierarchy opens with its first level and the way to the
  chosen item; a list says how many items it holds when it knows, and searches or filters when it
  has more than 50.
- **UXQ-7.7.** **Checked with the sketch and with the real screen.** Both are shown to the maintainer
  with the sentence of UXQ-7.1 and the count of UXQ-7.2. The screens that existed before 0.5.0 are
  counted in 0.5.0; one over a bound is corrected in that version, after its sketch.

## Test cases

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | A test page whose list arrives after 1 s without its place kept; the same with it kept | The walk fails and names the element that moved; passes | UXQ-1.2 |
| 2 | A test page that animates `height`; one that animates `transform` | Fails and names the element and the property; passes | UXQ-1.4 |
| 3 | A dialog opening, and Escape pressed in the middle of its movement | It closes at once; the focus is back on what opened it | UXQ-1.4 |
| 4 | Every walk at the nine widths, in English, Spanish and the pseudo-language | No part outside the window or over another | UXQ-1.5 |
| 5 | The dialogs "Rename", "New folder" and "Tags" with the server answering an error, then well | What was typed is still there; one press does it | UXQ-1.6 |
| 6 | Two presses 50 ms apart on the control of each act | One request | UXQ-1.6 |
| 7 | A test page that draws "Rename" with another icon; one with a color that is no token | Fails and names both places; fails and names the element | UXQ-1.7 |
| 8 | Renaming, tagging, moving, sharing, deleting and recovering an item; creating a folder; ending a session; changing the theme | At most 3 presses each, and each by keyboard alone | UXQ-1.9 |
| 9 | A screen in the list of screens without a walk | The check fails and names it | UXQ-1.1 |
| 10 | A type whose folder has no sheet; one named in a module outside its folder and the catalog | `boundaries` fails and names it, both | UXQ-3.1, UXQ-3.5 |
| 11 | The sheet of `bar` with values a million times apart and names of 200 characters | Every bar readable, no label over another, each whole name on focus | UXQ-3.2 |
| 12 | `scatter` with 50 000 members, `line` with 8 series of 10 000 points | Drawn within 500 ms; the detail window follows the pointer within 100 ms | UXQ-3.3 |
| 13 | A tab of 50 panels; one dragged across it for 5 s, dropped, undone | 60 frames per second; undone within 100 ms, each panel back in its place | UXQ-4.1 |
| 14 | Three panels placed by hand; a fourth added by typing; "Arrange" not pressed | The three where they were | UXQ-4.2 |
| 15 | A menu opened and closed again at half its opening; a dialog closed with Escape at 25 % | Each goes back from where it was; no frame jumps; the act of the press is done at once | UXQ-5.2 |
| 15a | A tab pressed: its answer before 100 ms; its answer in the middle of the slide; a page read behind in the middle of the slide | The mark slides once the answer is drawn; the answer drawn when the slide ends, and at once when nothing moves; the page drawn after the slide | UXQ-5.2 |
| 16 | A component with a transition of its own, outside the grammar; a screen that sets a shadow | `styles` fails and names both | UXQ-5.1, UXQ-6.1 |
| 17 | People, Folders and Activity with 10 000 items scrolled for 5 s, the processor slowed 4 times | 60 frames per second; at most 200 rows in the page | UXQ-5.3, UXQ-6.2 |
| 18 | The five images of each movement in two themes; the same with reduced motion | Equal to the approved ones; only opacity changes | UXQ-5.4 |
| 19 | The star of a card pressed with a server that answers after 2 s, then one that refuses | Filled in the next frame; empty again, with the notice of the code | UXQ-5.5 |
| 20 | The walk of each screen done 50 times in one window | No detached element; memory without compiled code at most 10 % above the 5th | UXQ-6.2 |
| 21 | A pull request that adds 3 % to a screen without a reason | The check fails and names the screen and its bytes | UXQ-6.3 |
| 22 | Every screen opened from the built application, with the policy of ADM-8.9 on its document | Every icon and the logo drawn; nothing refused by the browser; no address `data:` in the scripts or the style sheets | UXQ-5.6 |
| 23 | A test page with 6 controls of its own at first sight; one with 5; one whose rows show 5 facts | Fails and gives the count; passes; fails and names the row | UXQ-7.2 |
| 24 | A list of Administration of 300 folders in three levels, opened | The first level in sight, the rest closed, each with its arrow | UXQ-7.6 |
| 25 | A catalog text of a screen at first sight with a sentence of 21 words, in English and in Spanish | The check fails and names the text | UXQ-7.5 |
| 26 | A dashboard with stale data, at 390 and 1 440 px | The mark of stale data in sight without a press | UXQ-7.4 |
