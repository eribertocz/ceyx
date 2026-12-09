# 2. People, roles and permissions (approved 2026-12-06)

## 2.1 Where roles come from
- Ceyx has no accounts of its own. At sign-in it reads the person's groups sent by the identity
  provider.
- The Ceyx configuration states which group grants which role (for example "bi-authors" → Author).
- Whoever is in no configured group does not get in: closed by default.
- If a person has several roles, the highest one applies.
- The administrator declares in the configuration the groups dashboards can be shared with, each
  with a display name. Ceyx does not query the company directory.
- A Ceyx role grants no data: seeing data also requires the person's permissions in Accipiter and
  Menura.
- A change of group or role applies from the next sign-in or session renewal; the longest wait is
  the lifetime of the token (set in the identity chapter).

## 2.2 What each role does
| Action | Public | Reader | Author | Administrator |
|---|---|---|---|---|
| View dashboards | Public link only | As permitted | As permitted | As permitted |
| Filter and see the receipt | Yes | Yes | Yes | Yes |
| Explore a chart without saving | No | Yes | Yes | Yes |
| Save personal views and share their link | No | Yes | Yes | Yes |
| Export CSV, Excel, Parquet | If the link allows it | Yes | Yes | Yes |
| Create and edit dashboards | No | No | Yes | Yes |
| Personal folder | No | No | Yes | Yes |
| Grant permissions on folders | No | No | With "Manage" | Yes |
| Create and revoke public links | No | No | No | Yes |
| See every definition, reassign, activity log | No | No | No | Yes |

- No role, the administrator included, sees data beyond their own permissions.
- A personal view is private. Its link works only for someone who can already view the dashboard,
  and that person sees the data with their own permissions.

## 2.3 Folder permissions
- Dashboards live in folders, which may have subfolders. Permissions are granted only to groups
  and only on folders (1.0 decision: no individual people, no per-dashboard permissions).
- Three levels: View, Edit (create and change dashboards) and Manage (also permissions, move and
  delete).
- Permissions flow down to subfolders and only add up: a subfolder may add groups, never remove
  inherited ones. What must be more restricted goes in another folder.
- The role sets the ceiling: a Reader with "Edit" on a folder can only view.
- Every author has a private personal folder; to share, they move the dashboard to a shared folder
  where they have "Edit".
- A shared folder is never left without someone who can manage it: the administrator always can.
- The folder screen shows who can view, edit and manage, and where it is inherited from.

## 2.4 What a person who opens a dashboard receives
- Before delivering a dashboard, Ceyx removes from the definition every reference to metrics and
  fields that are not in that person's catalog. That chart shows "Not available with your
  permissions", with no names or reasons.
- Titles and texts written by the author are seen by everyone with "View". The editor reminds the
  author of it.

## 2.5 Draft and published
- The author edits a draft; readers see the published version until the author publishes.
- Every publication stays in the history (who and when) and an earlier one can be restored.
- If two authors edit the same dashboard, whoever saves second receives a notice. A change is
  never overwritten silently.
- Deleting sends to a trash bin for 30 days [Default]; it can be recovered from there.

## 2.6 Links
- With sign-in: the address of the dashboard. Only someone with "View" on its folder opens it.
- Public: created by the administrator, with expiry, password and permission to export, all three
  optional. Its address cannot be guessed. It is revoked at once.
- Before creating the link, the administrator sees the dashboard exactly as the public will (with
  the "public" identity, which is not a person). A chart unavailable to the public shows there.
- The public link pins a published version. Later changes reach the public only when the
  administrator updates the link.
- A dashboard with a public link carries a visible "Public" mark for authors and administrators.
- The administrator has a list of every public link: dashboard, creator, expiry, last use. The
  address of a link is shown once, when it is created or renewed; it cannot be read again (CON-18.1).
- One "public" identity per installation in 1.0.

## 2.7 Activity log
- Ceyx records who did what and when: published, restored, moved, deleted, changed permissions,
  created, changed or revoked a public link; and, since D-24, sign-in and sign-out, exports
  asked, imports, changes to library panels and what a program did (CON-15). The administrator
  reads it; each person reads their own records. It holds no business data.

## 2.8 When someone leaves
- Dashboards in shared folders belong to no person: they keep working.
- Whoever leaves their groups loses access when their token expires.
- Ceyx shows the administrator the personal folders unused for 90 days [Default], to reassign them.
- Of each person, Ceyx keeps the minimum: identifier, name, email and last sign-in.
