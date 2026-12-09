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
| Action | Public | Reader | Author | Administrator |
|---|---|---|---|---|
| View dashboards | Public link only | As permitted | As permitted | As permitted |
| Filter and see the receipt | Yes | Yes | Yes | Yes |
| Explore a chart without saving | No | Yes | Yes | Yes |
| Save personal views and share their link | No | Yes | Yes | Yes |
| Export CSV, Excel, Parquet | If the link allows it | Yes | Yes | Yes |
| Browse the model explorer (10.10) | No | Yes | Yes | Yes |
| Create and edit dashboards | No | No | Yes | Yes |
| Personal folder | No | No | Yes | Yes |
| Grant permissions on folders | No | No | With "Manage" | Yes |
| Create and revoke public links | No | No | No | Yes |
| See every definition, reassign, activity log | No | No | No | Yes |

- **ROL-2.1.** No role, the administrator included, sees data beyond their own permissions.
- **ROL-2.2.** A personal view is private. Its link works only for someone who can already view the dashboard,
  and that person sees the data with their own permissions.

- **ROL-2.3.** A program acts for a person and can do at most what that person's role allows, narrowed
  by its scope (SGN-8.3). It never publishes, shares, changes permissions or creates links.
- **ROL-2.4.** A module's own permissions (CON-21) are given to groups in the Ceyx configuration, like
  roles; a piece exists for a person only when the person holds the permission it declares.

## ROL-3 Folder permissions
- **ROL-3.1.** Dashboards live in folders, which may have subfolders. Permissions are granted only to groups
  and only on folders (1.0 decision: no individual people, no per-dashboard permissions).
- **ROL-3.2.** Three levels: View, Edit (create and change dashboards) and Manage (also permissions, move and
  delete).
- **ROL-3.3.** Permissions flow down to subfolders and only add up: a subfolder may add groups, never remove
  inherited ones. What must be more restricted goes in another folder.
- **ROL-3.4.** The role sets the ceiling: a Reader with "Edit" on a folder can only view.
- **ROL-3.5.** Every author has a private personal folder; to share, they move the dashboard to a shared folder
  where they have "Edit".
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
- **ROL-5.3.** If two authors edit the same dashboard, changes to different items are both kept; a change to
  an item someone else changed first is refused with a notice that shows both (CON-5.6). A change
  is never overwritten silently.
- **ROL-5.4.** Deleting sends to a trash bin for 30 days [Default]; it can be recovered from there.

## ROL-6 Links
- **ROL-6.1.** With sign-in: the address of the dashboard. Only someone with "View" on its folder opens it.
- **ROL-6.2.** Public: created by the administrator, with expiry, password and permission to export, all three
  optional. Its address cannot be guessed. It is revoked at once.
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
  created, changed or revoked a public link; and, since D-24, sign-in and sign-out, exports
  asked, imports, changes to library panels and what a program did (CON-15). The administrator
  reads it; each person reads their own records. It holds no business data.

## ROL-8 When someone leaves
- **ROL-8.1.** Dashboards in shared folders belong to no person: they keep working.
- **ROL-8.2.** Whoever leaves their groups loses access when their token expires.
- **ROL-8.3.** Ceyx shows the administrator the personal folders unused for 90 days [Default], to reassign them.
- **ROL-8.4.** Of each person, Ceyx keeps the minimum: identifier, name, email and last sign-in.
