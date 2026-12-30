# 2. People, roles and permissions

Section 2.n of this chapter is `ROL-n`: a reference to "2.4" elsewhere means `ROL-4`.

## ROL-1 Where roles come from
- **ROL-1.1.** Ceyx has no accounts of its own. At sign-in it reads the person's groups sent by the identity
  provider.
- **ROL-1.2.** The Ceyx configuration states which group grants which role (for example "bi-authors" → Author).
- **ROL-1.3.** Whoever is in no configured group does not get in: closed by default.
- **ROL-1.4.** If a person has several roles, the highest one applies.
- **ROL-1.5.** The administrator declares in the configuration the groups dashboards can be shared with, each
  with a display name. Ceyx does not query the company directory.
- **ROL-1.6.** A Ceyx role grants no data: seeing data also requires the person's permissions in Accipiter and
  Menura.
- **ROL-1.7.** A change of group or role applies from the next sign-in or session renewal; the longest wait is
  the lifetime of the token (SGN-6.2).

## ROL-2 What each role does
- **ROL-2.1.** No role, the administrator included, sees data beyond their own permissions.
- **ROL-2.2.** A personal view is private. Its link works only for someone who can already view the dashboard,
  and that person sees the data with their own permissions.
- **ROL-2.3.** A program acts for a person and can do at most what that person's role allows, narrowed
  by its scope (SGN-8.3). It never publishes, shares, changes permissions or creates links,
  never restores from the trash bin and never moves an item into a shared folder (CON-16.20).
- **ROL-2.4.** A module's own permissions (CON-21) are given to groups in the Ceyx configuration, like
  roles; a piece exists for a person only when the person holds the permission it declares.
- **ROL-2.5.** The table that follows is the closed list of actions. Each action has a name; capabilities
  (CON-12, `may`) list, for the person who asks, exactly the names of this table they may do,
  and every act of the contracts names the action it needs. "As permitted" means within the
  folder permissions of ROL-3; a Reader never gets more than reading, whatever the folder grants.

| Action | Name | Public | Reader | Author | Administrator |
|---|---|---|---|---|---|
| Open a dashboard | `view` | Link only | As permitted | As permitted | As permitted |
| Filter, select, drill on the author's path, see a chart as a table, sort, full screen | `interact` | Yes | Yes | Yes | Yes |
| See the receipt of a figure and of a dashboard | `receipt` | Yes | Yes | Yes | Yes |
| Explore without saving: date level, "break down by", change chart type (DSH-10) | `explore` | No | Yes | Yes | Yes |
| "What changed" | `what_changed` | No | Yes | Yes | Yes |
| Save, rename, delete personal views; mark one as "my start"; share their link | `personal_views` | No | Yes | Yes | Yes |
| Favorites and recent | `favorites` | No | Yes | Yes | Yes |
| Export data: CSV, Excel, Parquet | `export` | If the link allows | Yes | Yes | Yes |
| Browse the model explorer (10.10) | `model_explorer` | No | Yes | Yes | Yes |
| Read one's own activity records and one's own sessions; end one's sessions | `own_activity` | No | Yes | Yes | Yes |
| Create a dashboard (empty, from a pattern, from a metric, by importing a file), duplicate it | `create` | No | No | With Edit | Yes |
| Edit a draft, check it, undo, restore points | `edit` | No | No | With Edit | Yes |
| Publish a version; restore an earlier version as the draft | `publish` | No | No | With Edit | Yes |
| Rename, set tags, move within folders where Edit is held on both | `organize` | No | No | With Edit | Yes |
| Delete to the trash bin; recover from it | `delete` | No | No | With Manage | Yes |
| Mark a dashboard "reviewed" | `endorse` | No | No | With Manage | Yes |
| Create, rename and delete folders | `folders` | No | No | With Manage on the parent | Yes |
| Grant permissions on folders | `grant` | No | No | With Manage | Yes |
| Save, change and delete library panels | `library` | No | No | With Edit on the folder | Yes |
| Download a dashboard definition as a file | `download_definition` | No | No | With Edit | Yes |
| Personal folder | `personal_folder` | No | No | Yes | Yes |
| Create, renew and revoke public links; preview as public | `public_links` | No | No | No | Yes |
| See every definition (through Delivery, ROL-4.1), reassign, list inactive personal folders | `library_admin` | No | No | No | Yes |
| Read the whole activity log | `activity` | No | No | No | Yes |
| People: list, end their sessions, forget a person | `people` | No | No | No | Yes |
| Resources: brand, map resources, company typefaces, company patterns | `resources` | No | No | No | Yes |
| Hosted modules and their permissions; health | `operate` | No | No | No | Yes |

- **ROL-2.6.** A session of kind `screen` (a wall display, SGN-4.9) has the actions of a Reader
  whatever the person's groups, without `export`.

## ROL-3 Folder permissions
- **ROL-3.1.** Dashboards live in folders, which may have subfolders. Permissions are granted only to groups
  and only on folders (1.0 decision: no individual people, no per-dashboard permissions).
- **ROL-3.2.** Three levels: View, Edit (create, change, publish, rename and move dashboards) and Manage
  (also permissions, delete, endorse and folders inside it).
- **ROL-3.3.** Permissions flow down to subfolders and only add up: a subfolder may add groups, never remove
  inherited ones. What must be more restricted goes in another folder.
- **ROL-3.4.** The role sets the ceiling: a Reader with "Edit" on a folder can only view.
- **ROL-3.5.** Every author has a private personal folder; to share, they move the dashboard to a shared folder
  where they have "Edit". Moving needs "Edit" on the folder left and on the folder reached.
- **ROL-3.6.** A shared folder is never left without someone who can manage it: the administrator always can.
- **ROL-3.7.** The folder screen shows who can view, edit and manage, and where it is inherited from.

## ROL-4 What a person who opens a dashboard receives
- **ROL-4.1.** Before delivering a dashboard, Ceyx removes from the definition every reference to metrics and
  fields that are not in that person's catalog. That chart shows "Not available with your
  permissions", with no names or reasons. A figure never changes its meaning in silence, and what is
  only offered goes without a trace:
  - **A panel** with such an item in what decides its figures (places, layers, calculations, comparisons, filters,
    dates, order, limit, reference values, paths, format rules, constants, live values of a text) is
    delivered with `contract`, `contract_version`, `id`, `type`, `title`, `subtitle` and `description`
    only (a text, with `blocks` empty), and its entries in `interactions` and in the views go. The browser
    shows the sentence in it and asks nothing for it. A link to a library panel (CON-2.15) that must be so is
    delivered as an empty text with its `id` and `title`. A panel whose change in `default_view` names such an item
    is one of them: it would open with other figures.
  - **What the panel only offers or keeps aside** goes alone, and the panel stays: `reader_may`, `drill` and
    `detail_window`, each whole; and each entry of `notes` and `unplaced`.
  - **A filter** goes, with every mention of it. The panels in its scope are delivered as above when it was
    `required` or had a value on opening: without it they would show another figure under the same title (PRI-1).
  - **A choice** with such an option goes whole, because a view names an option by its position. A target
    keeps the item of its own body when that is the option in force on opening; if not, it is as above.
  - **A view, or a button,** that names a filter or a choice that went, goes whole; the button with its
    placement. A test of `visible_when` that names one is decided with the value on opening: true, the
    test goes; false, the tab or the placement goes. When no tab would be left, the first stays, empty.
  - **An entry** of `detail.receives` or of `look.member_colors` goes alone.
- **ROL-4.2.** Titles, names of tabs and texts written by the author are seen by everyone with "View". The editor reminds the
  author of it.

## ROL-5 Draft and published
- **ROL-5.1.** The author edits a draft; readers see the published version until the author publishes.
- **ROL-5.2.** Every publication stays in the history (who and when) and an earlier one can be restored.
- **ROL-5.3.** If two authors edit the same draft, the one who saves second is told, with what the other
  changed (CON-7.4), and chooses: keep theirs as a copy, take the other's, or apply theirs only
  where the other did not touch (CON-5.6). A change is never overwritten silently, and nothing
  is merged by guessing.
- **ROL-5.4.** Deleting sends to a trash bin for 30 days [Default]; it can be recovered from there.

## ROL-6 Links
- **ROL-6.1.** With sign-in: the address of the dashboard. Only someone with "View" on its folder opens it.
- **ROL-6.2.** Public: created by the administrator, with expiry, password and permission to export, all three
  optional. Its address cannot be guessed. A revoked link stops working on every server within
  5 seconds (CON-18.4).
- **ROL-6.3.** Before creating the link, the administrator sees the dashboard exactly as the public will (with
  the "public" identity, which is not a person). A chart unavailable to the public shows there.
- **ROL-6.4.** The public link pins a published version. Later changes reach the public only when the
  administrator updates the link.
- **ROL-6.5.** A dashboard with a public link carries a visible "Public" mark for authors and administrators.
- **ROL-6.6.** The administrator has a list of every public link: dashboard, creator, expiry, last use. The
  address of a link is shown once, when it is created or renewed; it cannot be read again (CON-18.1).
- **ROL-6.7.** One "public" identity per installation in 1.0.

## ROL-7 Activity log
- **ROL-7.1.** Ceyx records who did what and when: published, restored, moved, deleted, changed permissions,
  created, changed or revoked a public link; sign-in and sign-out, exports asked, imports,
  changes to library panels and what a program did. The closed list of acts is CON-15.1. The
  administrator reads it all; each person reads their own records. It holds no business data.

## ROL-8 When someone leaves
- **ROL-8.1.** Dashboards in shared folders belong to no person: they keep working.
- **ROL-8.2.** Whoever leaves their groups loses access when their token expires.
- **ROL-8.3.** Ceyx shows the administrator the personal folders unused for 90 days [Default], to reassign them.
- **ROL-8.4.** Of each person, Ceyx keeps the minimum the contract `ceyx.person` lists (CON-19): identifier,
  name, email, last sign-in, preferences, favorites and recent dashboards with the moments of
  the visits that "What changed" needs.

## ROL-9 How `may` is decided
- **ROL-9.1.** The `may` of a folder or an entry (CON-16.10, CON-17.8) holds the names of
  ROL-2.5 that the person may do on it: those their role allows, whose function exists in the
  version (RDM-4.1), and that the level they hold there allows, narrowed for a program by its
  scopes (ROL-2.3). The level a person holds on a folder is the highest level of the groups of
  their session in its `effective` (CON-17.3); an entry has the level of its folder.
- **ROL-9.2.** Which actions are of the item and which of the folder:

| Of | Actions | Level needed (ROL-3.2) |
|---|---|---|
| An entry | `view`, `interact`, `receipt`, `explore`, `what_changed`, `personal_views`, `favorites`, `export` | View |
| An entry | `edit`, `publish`, `organize`, `download_definition`; `create` (to duplicate it) | Edit |
| An entry | `delete`, `endorse` | Manage |
| A folder | `view` (to list what it holds) | View |
| A folder | `create`, `library`, `organize` (to rename and move what it holds) | Edit |
| A folder | `delete`, `folders` (to create folders in it, and to rename, move or delete the folders it holds), `grant` | Manage |

- **ROL-9.3.** Renaming, moving or deleting a folder needs `folders` on its parent; moving it
  also needs `folders` on the new parent; creating one needs `folders` on the folder it is
  created in (CON-17.10).
- **ROL-9.4.** **The top level** has no grants and no `may` of its own. Only an administrator
  creates, renames, moves or deletes a folder at the top level. A personal folder is at the top
  level and is changed only as ROL-10 says.
- **ROL-9.5.** **In the trash bin** an item has in its `may` only `delete` (to recover it, ROL-5.4),
  for whoever holds Manage on the folder it left, its owner when it left a personal folder, and
  an administrator; when that folder no longer exists, for whoever deleted it and an
  administrator. Nothing else is done to it, and a reader never sees it (CON-16.8).
- **ROL-9.6.** **The administrator** holds every action of ROL-2.5 that exists in the version on
  every shared folder and on every item in one (ROL-3.6). On the personal folder of another
  person, the administrator's `may` holds only `library_admin`: they see that it exists and when
  it was last used, and reassign it (CON-17.5); they never list or open what it holds.

## ROL-10 The personal folder
- **ROL-10.1.** Every person whose role has `personal_folder` (ROL-2.5) has one personal folder.
  It is stored by the first act that places something in it (an import, a duplicate, a recovery,
  a folder created in it), as a step of that act in the folder tree (STO-3.13); until then it is
  read as an empty folder. A person whose role loses `personal_folder` keeps it, and sees it
  only when the role has it again.
- **ROL-10.2.** It is at the top level (ROL-9.4). Its `name` is the person's name in
  `ceyx.person` when it is stored, or its `subject` when it has no name, cut to 200
  characters; its owner sees it under the text of
  the catalog for "My folder", others under that name. Names must be unique among the shared
  folders of a parent (CON-17.8); a personal folder takes part in no such comparison.
- **ROL-10.3.** It counts toward the depth (CON-17.8): it is the first level of what it holds.
  In it, its owner holds Manage, without `grant` and `endorse`: it has no grants (CON-17.5) and
  nothing in it is marked reviewed.
- **ROL-10.4.** **Last used** is `last_used_on` of the folder (CON-49.4): the day of the last act
  in it. A personal folder is **unused** when that day is older than
  `keep.unused_personal_folders` (CFG-6.10, 90 days [Default], ROL-8.3).
- **ROL-10.5.** **Reassigning** (`reassign_personal_folder`, CON-17.10) moves what the folder
  holds, as one act, into the personal folder of the new owner, as one folder named after the
  old owner (ROL-10.2), and removes the old personal folder. The new owner's personal folder is
  stored by that act if it was not (ROL-10.1). The new owner must have `personal_folder`;
  otherwise the act is refused with `CYX_LIB_NOT_ALLOWED`. A name already taken there is
  refused with `CYX_LIB_NAME_TAKEN`, and a depth over the limit with `CYX_LIB_DEPTH`.
- **ROL-10.6.** **When the owner is forgotten** (CON-19.3) and the folder was not reassigned,
  the folder and what it holds go to the trash bin as one act (CON-17.7), recorded. An
  administrator may recover it within the time of the trash bin; it returns as one folder in
  the administrator's own personal folder (CON-16.8).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An author whose group has View on folder A and Edit on its subfolder B | `may` of an entry of A: `favorites` and no `organize`; of an entry of B: also `organize` and `create`; of B: `create`, no `folders` | ROL-9.1, ROL-9.2 |
| 2 | A reader whose group has Manage on a folder | `may` of its entries holds no action above View | ROL-9.1, ROL-3.4 |
| 3 | An author with Manage on folder B, not on its parent A, renames B | Refused; with Manage on A, accepted | ROL-9.3 |
| 4 | An author with Manage everywhere creates a folder at the top level | Refused; an administrator is accepted | ROL-9.4 |
| 5 | An entry in the trash bin read by an author with Manage on the folder it left, by a reader with View there, and after the folder is deleted by whoever deleted the entry | `may` is `delete`; not found; `may` is `delete` | ROL-9.5 |
| 6 | An administrator lists the personal folder of another person | Its existence and last sign-in; `may` is `library_admin`; nothing it holds | ROL-9.6 |
| 7 | An author who has never imported lists Folders; then imports a file | An empty personal folder that is not stored; after the import, stored by the same act | ROL-10.1 |
| 8 | Two authors with the same name; a shared folder at the top level with that name | Three folders accepted | ROL-10.2 |
| 9 | An author creates 8 levels in their personal folder | The eighth level under the personal folder is refused with `CYX_LIB_DEPTH` | ROL-10.3 |
| 10 | An author who signs in every day and whose last act in the folder was 91 days ago; one whose last act there was 89 days ago | The first listed as unused, the second not | ROL-10.4 |
| 11 | Reassign to an author with a personal folder holding a folder of the old owner's name; to a reader | `CYX_LIB_NAME_TAKEN`; `CYX_LIB_NOT_ALLOWED` | ROL-10.5 |
| 12 | Reassign to an author with no stored personal folder | Its personal folder stored and holding one folder named after the old owner; the old one gone; one act recorded | ROL-10.5 |
| 13 | Forget a person whose personal folder holds 3 dashboards; the administrator recovers it | One act to the trash bin; recovered as one folder in the administrator's personal folder | ROL-10.6 |
| 14 | A dashboard delivered to a person without one metric: a card that shows it; a card with it only in its drill; a required filter by a field they lack; a choice of three metrics with it as the third, whose default is the metric of the card | The first with its title and nothing of its data; the second whole, without `drill`; no filter, and the panels of its scope as the first; no choice, and the card with its metric | ROL-4.1, ROL-4.2 |
