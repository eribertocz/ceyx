//! The data of the measurement (STO-12.21): the personal folders and their entries, the shared
//! folders and their grants, written through the acts of the library; then the entries of the
//! shared folders, each the first step of its sequence.

use ceyx_clock_and_randomness::{WallTime, new_identifier};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryStatePerson, Instant};
use ceyx_library::entry::{
    EntryChange, EntryRequest, entry_body, entry_sequence, read_entry, run_entry_act,
};
use ceyx_library::folder::{GrantsRequest, TreeRequest, read_folder, run_tree_act, set_grants};
use ceyx_library::import::{ImportRequest, ImportSlots, run_import};
use ceyx_roles::{Grant, Level};
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome, write_content};

use crate::items::{ItemSize, ItemTexts, file_of, state_of};
use crate::library::{LibraryServer, NoUses};
use crate::people::{Someone, team};
use crate::texts::Words;

/// The instant of the data: 2026-12-01T09:00:00Z, in nanoseconds since 1970.
pub(crate) const DATA_NANOSECONDS: i128 = 1_796_115_600_000_000_000;

/// The folders of each folder above the last level (STO-12.21).
const BRANCHES: usize = 10;

/// The grants of a top folder (STO-12.21).
const TOP_GRANTS: usize = 3;

/// One folder in this many of the second level adds a grant (STO-12.21).
const SECOND_LEVEL_GRANTS: usize = 10;

/// How much data a run writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DataSize {
    /// The personal folders, one per invented person.
    pub(crate) people: usize,
    /// The shared folders.
    pub(crate) shared: usize,
    /// The entries of every folder.
    pub(crate) in_each: usize,
}

impl DataSize {
    /// The size of STO-12.21: 10 000 folders and 100 000 entries.
    pub(crate) const MEASURED: Self = Self {
        people: 100,
        shared: 9_900,
        in_each: 10,
    };
}

/// The folders written, which the entries go in.
pub(crate) struct Folders {
    /// The shared folders, breadth first.
    pub(crate) shared: Vec<Identifier>,
}

/// What the entries written with the step writer share.
struct Origin {
    /// Who created them.
    by: EntryStatePerson,
    /// When.
    at: Instant,
    /// The content of their draft.
    draft: String,
    /// The content they are published as.
    published: String,
}

/// The digits of `digest`.
pub(crate) fn hexadecimal(digest: [u8; 32]) -> String {
    use std::fmt::Write as _;
    digest.iter().fold(String::new(), |mut text, byte| {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// Writes the shared folders of `size` through `create_folder`, breadth first, ten under each,
/// then the grants of the top and of the second level through `set_grants` (CON-17.10).
///
/// # Errors
///
/// The failure of an act.
pub(crate) async fn write_folders(
    server: &LibraryServer,
    words: &Words,
    size: DataSize,
) -> Result<Folders, Failure> {
    let admin = Someone::administrator();
    let mut shared: Vec<Identifier> = Vec::with_capacity(size.shared);
    for number in 0..size.shared {
        let parent = number
            .checked_sub(BRANCHES)
            .and_then(|under| shared.get(under / BRANCHES))
            .cloned();
        let name = words.text(server.writer.randomness, 24)?;
        let request = TreeRequest::Create {
            parent,
            name: format!("{name} {number:04}"),
        };
        let id = run_tree_act(server.acts(), &admin.requester(server)?, &request).await?;
        shared.push(id);
    }
    for (number, folder) in shared.iter().enumerate().take(BRANCHES) {
        let teams = (0..TOP_GRANTS).map(|grant| number * TOP_GRANTS + grant);
        grant(server, &admin, folder, teams).await?;
    }
    let second = shared.iter().skip(BRANCHES).take(BRANCHES * BRANCHES);
    for (number, folder) in second.step_by(SECOND_LEVEL_GRANTS).enumerate() {
        let team = BRANCHES * TOP_GRANTS + number;
        grant(server, &admin, folder, std::iter::once(team)).await?;
    }
    Ok(Folders { shared })
}

/// Gives `folder` a grant for each of `teams`: `view` for the even, `edit` for the odd.
pub(crate) async fn grant(
    server: &LibraryServer,
    admin: &Someone,
    folder: &Identifier,
    teams: impl Iterator<Item = usize>,
) -> Result<(), Failure> {
    let requester = admin.requester(server)?;
    let held = read_folder(server.acts().reading, &requester.viewer, folder).await?;
    let request = GrantsRequest {
        folder: folder.clone(),
        on: held.identity,
        grants: teams
            .map(|number| Grant {
                group: team(number),
                level: if number % 2 == 0 {
                    Level::View
                } else {
                    Level::Edit
                },
            })
            .collect(),
    };
    set_grants(server.acts(), &requester, &server.declared, &request).await
}

/// Writes the entries of the personal folders of `size` through the acts: each imported by its
/// owner, whose personal folder the first one stores (ROL-10.1), then described and tagged.
///
/// # Errors
///
/// The failure of an act.
pub(crate) async fn write_personal_entries(
    server: &LibraryServer,
    words: &Words,
    size: DataSize,
    item: ItemSize,
) -> Result<(), Failure> {
    let slots = ImportSlots::new(1);
    for person in 0..size.people {
        let author = Someone::author(person);
        for _ in 0..size.in_each {
            let texts = ItemTexts::new(words, server.writer.randomness, item)?;
            let file = file_of(&texts)?;
            let import = ImportRequest {
                file: &file,
                folder: None,
            };
            let requester = author.requester(server)?;
            let made = run_import(server.acts(), &requester, &slots, import, &NoUses)
                .await
                .map_err(|refused| refused.failure)?;
            for change in [
                EntryChange::Rename {
                    name: texts.name,
                    description: Some(texts.description),
                },
                EntryChange::SetTags { tags: texts.tags },
            ] {
                change_entry(server, &author, &made.id, change).await?;
            }
        }
    }
    Ok(())
}

/// Runs `change` on the entry `id` by `who`, on its state now.
///
/// # Errors
///
/// The failure of the act.
pub(crate) async fn change_entry(
    server: &LibraryServer,
    who: &Someone,
    id: &Identifier,
    change: EntryChange,
) -> Result<(), Failure> {
    let stored = read_entry(server.store, id)
        .await?
        .ok_or_else(Failure::internal)?;
    let request = EntryRequest {
        entry: id.clone(),
        on: stored.identity,
        change,
    };
    run_entry_act(server.acts(), &who.requester(server)?, &request, &NoUses)
        .await
        .map(|_| ())
}

/// Writes the entries of the shared folders of `size`, each the first step of its sequence with
/// the state the acts give and with `published` (STO-12.21). Answers their `id`s.
///
/// # Errors
///
/// The failure of the store or of the randomness.
pub(crate) async fn write_shared_entries(
    server: &LibraryServer,
    words: &Words,
    folders: &Folders,
    size: DataSize,
    item: ItemSize,
) -> Result<Vec<Identifier>, Failure> {
    let origin = origin(server).await?;
    let mut ids = Vec::with_capacity(folders.shared.len() * size.in_each);
    for folder in &folders.shared {
        for _ in 0..size.in_each {
            let id = new_identifier(server.writer.clock, server.writer.randomness)?;
            let id =
                Identifier::parse(&format!("e_{}", id.simple())).ok_or_else(Failure::internal)?;
            let texts = ItemTexts::new(words, server.writer.randomness, item)?;
            let state = state_of(
                id.clone(),
                folder,
                texts,
                (&origin.by, &origin.at),
                (&origin.draft, &origin.published),
            )?;
            let step = NewStep {
                holding: StepHolding::State(entry_body(&state)?),
                record_id: None,
                claim: None,
            };
            match server
                .writer
                .write(&entry_sequence(&id)?, None, step)
                .await?
            {
                WriteOutcome::Written(_) => ids.push(id),
                WriteOutcome::Taken(_) => return Err(Failure::internal()),
            }
        }
    }
    Ok(ids)
}

/// The origin of the entries: an administrator, the instant of the data and two contents, a
/// draft and a published version, that every entry names.
async fn origin(server: &LibraryServer) -> Result<Origin, Failure> {
    let admin = Someone::administrator();
    let at = WallTime::from_unix_nanoseconds(DATA_NANOSECONDS)
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)?;
    let mut contents = Vec::with_capacity(2);
    for bytes in [&b"{\"draft\":1}"[..], &b"{\"published\":1}"[..]] {
        let name = write_content(server.store, bytes.to_vec(), 0).await?;
        contents.push(hexadecimal(name.digest()));
    }
    let published = contents.pop().ok_or_else(Failure::internal)?;
    let draft = contents.pop().ok_or_else(Failure::internal)?;
    Ok(Origin {
        by: EntryStatePerson {
            issuer: admin.person().issuer.clone(),
            subject: admin.person().subject.clone(),
        },
        at,
        draft,
        published,
    })
}
