//! The trash bin: how long it keeps an item, and where an entry is in it (CON-16.8, CON-66,
//! ROL-5.4).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryStateTrash, Instant};
use ceyx_roles::Person;
use ceyx_storage::tree::{Folder, FolderOwner, TrashTime};

/// The instant `now` as Ceyx writes it (CON-1.12).
///
/// # Errors
///
/// [`Failure::internal`] outside the years Ceyx writes.
pub fn instant_of(now: WallTime) -> Result<Instant, Failure> {
    now.rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}

/// When an item sent to the trash bin by `by` at `now` goes there and is removed: `now`, and
/// `now` plus `keep`, `keep.trash` (CFG-6.2, CON-16.8, ROL-9.5).
///
/// # Errors
///
/// [`Failure::internal`] when an instant is outside the years Ceyx writes.
pub fn trash_time(now: WallTime, keep: Duration, by: FolderOwner) -> Result<TrashTime, Failure> {
    let kept = i128::try_from(keep.as_nanos()).map_err(|_| Failure::internal())?;
    let until = now
        .unix_nanoseconds()
        .checked_add(kept)
        .ok_or_else(Failure::internal)?;
    Ok(TrashTime {
        since: instant_of(now)?,
        until: instant_of(WallTime::from_unix_nanoseconds(until))?,
        by,
    })
}

/// Where an entry is in the trash bin, as it is delivered (CON-16.10, CON-66.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryTrash {
    /// When it was sent there.
    pub since: Instant,
    /// When it is removed.
    pub until: Instant,
    /// The folder it came from.
    pub from: Identifier,
    /// The folder whose deletion sent it there, when it went with its folder.
    pub with: Option<Identifier>,
    /// Who deleted it, or the folder it went with (ROL-9.5): stored only, never delivered.
    pub by: Person,
}

/// Where an entry is in the trash bin, from its own `trash` and its folder `folder`, whose
/// place in the folder tree `folder_of` gives: its own `trash` when it was deleted alone;
/// otherwise, when its folder is in the trash bin, it went there with that folder (STO-3.14,
/// CON-66.1): the same `since` and `until`, `from` its folder and `with` the folder deleted.
/// `None` out of the trash bin.
#[must_use]
pub fn trash_of<'a>(
    own: Option<&EntryStateTrash>,
    folder: &Identifier,
    folder_of: impl Fn(&Identifier) -> Option<&'a Folder>,
) -> Option<EntryTrash> {
    if let Some(trash) = own {
        return Some(EntryTrash {
            since: trash.since.clone(),
            until: trash.until.clone(),
            from: trash.from.clone(),
            with: trash.with.clone(),
            by: Person {
                issuer: trash.by.issuer.clone(),
                subject: trash.by.subject.clone(),
            },
        });
    }
    let held = folder_of(folder)?;
    let trash = held.trash.as_ref()?;
    Some(EntryTrash {
        since: trash.since.clone(),
        until: trash.until.clone(),
        from: folder.clone(),
        with: Some(trash.with.clone().unwrap_or_else(|| held.id.clone())),
        by: Person {
            issuer: trash.by.issuer.clone(),
            subject: trash.by.subject.clone(),
        },
    })
}
