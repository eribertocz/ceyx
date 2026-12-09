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
  permissions", with no names or reasons.
- **ROL-4.2.** Titles and texts written by the author are seen by everyone with "View". The editor reminds the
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
