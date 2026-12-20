//! `move` of an entry in `try` mode: checked as the act would be, answering who would gain and
//! lose access to it, and changing nothing (CON-17.4, CON-62.3, CON-63.1).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::AccessPreviewDocument;
use ceyx_roles::{Action, Item};
use ceyx_storage::tree::{HeldTree, read_tree};

use super::check::{EntryInput, check_act, refused};
use super::request::{EntryChange, EntryRequest};
use super::state::read_entry;
use crate::folder::{FolderActs, FolderPlace, Requester, entry_access_preview, read_place};
use crate::trash::{instant_of, trash_time};

/// The place of the folder `id` of `tree`, and whether its changes may be listed to the
/// session: with `grant` on a shared folder; always under a personal folder, which has no
/// grants to keep from anyone (CON-17.5, CON-17.6). An unstored personal folder gives no group
/// access.
async fn place_of(
    input: &EntryInput<'_>,
    tree: &HeldTree,
    id: &ceyx_contracts::document::Identifier,
) -> Result<(Option<FolderPlace>, bool), Failure> {
    if tree.folder(id).is_none() {
        return Ok((None, true));
    }
    let place = read_place(input.reading.store, tree, id).await?;
    let listed = !matches!(place, FolderPlace::Shared(_))
        || place
            .may(&input.viewer.asker, Item::Folder, input.reading.roles)
            .contains(Action::Grant);
    Ok((Some(place), listed))
}

/// `move` of `request` tried (CON-62.3): checked on storage as the act would be, then which
/// groups would gain and lose access to the entry, listed only where the person has `grant` on
/// both folders (CON-63.1). Nothing is claimed, written or recorded.
///
/// # Errors
///
/// As [`super::run_entry_act`] before it writes; [`Failure::internal`] for another act than
/// `move`.
pub async fn try_move_entry(
    acts: FolderActs<'_>,
    requester: &Requester<'_>,
    request: &EntryRequest,
) -> Result<AccessPreviewDocument, Failure> {
    let EntryChange::Move { folder } = &request.change else {
        return Err(Failure::internal());
    };
    let wall = acts.writer.clock.wall_time();
    let (now, time, day) = (
        instant_of(wall)?,
        trash_time(wall, acts.keep_trash, requester.viewer.owner())?,
        crate::folder::day_of(wall)?,
    );
    let input = EntryInput {
        reading: acts.reading,
        viewer: &requester.viewer,
        now: &now,
        time: &time,
        day: &day,
    };
    let store = acts.reading.store;
    let tree = read_tree(store, acts.reading.forms).await?;
    let stored = read_entry(store, &request.entry)
        .await?
        .ok_or_else(|| refused(ErrorCode::LIB_NOT_FOUND))?;
    check_act(&input, &tree, Some(&stored), request).await?;
    let roles = acts.reading.roles;
    let (from, from_grant) = place_of(&input, &tree, &stored.state.folder).await?;
    let (to, to_grant) = place_of(&input, &tree, folder).await?;
    let effective = |place: Option<FolderPlace>| {
        place
            .and_then(|place| place.effective(roles))
            .unwrap_or_default()
    };
    entry_access_preview(
        &request.entry,
        &effective(from),
        &effective(to),
        from_grant && to_grant,
    )
}
