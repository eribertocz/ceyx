//! The personal folder (ROL-10): its name, the folder stored by the act that first places
//! something in it, and whether it is unused (ROL-10.1, ROL-10.2, ROL-10.4).

use ceyx_clock_and_randomness::WallTime;
use ceyx_configuration::Duration;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Date;
use ceyx_storage::tree::{Folder, FolderKind, FolderOwner, HeldTree};

/// The most characters of the name of a folder (CON-17.8).
const LONGEST_NAME: usize = 200;

/// The milliseconds of a day.
const DAY_MILLISECONDS: i128 = 86_400_000;

/// The name of a personal folder when it is stored: the person's name in `ceyx.person`, or
/// their `subject` when they have none, cut to 200 characters (ROL-10.2).
#[must_use]
pub fn personal_folder_name(person_name: Option<&str>, owner: &FolderOwner) -> String {
    let name = person_name
        .filter(|name| !name.is_empty())
        .unwrap_or(&owner.subject);
    name.chars().take(LONGEST_NAME).collect()
}

/// The personal folder `id` of `owner` as the act that stores it writes it: at the top, named
/// `name`, last used on `day` (ROL-10.1, CON-49.4).
#[must_use]
pub fn new_personal_folder(id: Identifier, owner: &FolderOwner, name: String, day: Date) -> Folder {
    Folder {
        id,
        name,
        parent: None,
        kind: FolderKind::Personal {
            owner: owner.clone(),
            last_used_on: day,
        },
        trash: None,
    }
}

/// The UTC day of `now` (CON-49.4).
///
/// # Errors
///
/// [`Failure::internal`] when `now` has no RFC 3339 form or its day does not read as a date.
pub fn day_of(now: WallTime) -> Result<Date, Failure> {
    let text = now.rfc3339().ok_or_else(Failure::internal)?;
    text.get(..10)
        .and_then(Date::parse)
        .ok_or_else(Failure::internal)
}

/// The days from 1970-01-01 to the day `date`, from its year, month and day.
fn days_of(date: &Date) -> Option<i128> {
    let text = date.as_str();
    let year: i128 = text.get(0..4)?.parse().ok()?;
    let month: i128 = text.get(5..7)?.parse().ok()?;
    let day: i128 = text.get(8..10)?.parse().ok()?;
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// A personal folder that is unused (ROL-10.4): its `id`, owner and `last_used_on`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnusedPersonalFolder {
    /// Its `id`.
    pub id: Identifier,
    /// Its owner.
    pub owner: FolderOwner,
    /// The day of the last act in it (CON-49.4).
    pub last_used_on: Date,
}

/// The personal folders of `tree` that are unused on the day of `now`: those whose
/// `last_used_on` is older than `keep`, `keep.unused_personal_folders` (ROL-10.4, CFG-6.10), in
/// increasing byte order of `id`.
///
/// # Errors
///
/// [`Failure::internal`] when a day does not read, which the tree excludes.
pub fn unused_personal_folders(
    tree: &HeldTree,
    now: WallTime,
    keep: &Duration,
) -> Result<Vec<UnusedPersonalFolder>, Failure> {
    let today = days_of(&day_of(now)?).ok_or_else(Failure::internal)?;
    let mut unused = Vec::new();
    for folder in tree.folders() {
        let FolderKind::Personal {
            owner,
            last_used_on,
        } = &folder.kind
        else {
            continue;
        };
        let last = days_of(last_used_on).ok_or_else(Failure::internal)?;
        if (today - last) * DAY_MILLISECONDS > i128::from(keep.as_milliseconds()) {
            unused.push(UnusedPersonalFolder {
                id: folder.id.clone(),
                owner: owner.clone(),
                last_used_on: last_used_on.clone(),
            });
        }
    }
    Ok(unused)
}
