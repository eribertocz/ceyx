//! `import`, the act that creates a draft from a dashboard file: the file checked whole first,
//! then the name claimed, the act recorded, the content written and the entry's first step
//! created, the commit point; all or nothing (EXP-7.2, EXP-7.9, CON-16.11, CON-16.13).

use ceyx_activity_log::record::{Act, ActedOn, Actor, Change, RecordedAct};
use ceyx_clock_and_randomness::new_identifier;
use ceyx_contracts::document::{Identifier, Node, SafeInteger};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordActedOnKind, ActivityRecordPersonIdentity, DashboardDocument, DashboardKind,
    EntryStateContentName, EntryStateContract, EntryStateCreated, EntryStateDocument,
    EntryStateKind, EntryStatePerson, Instant,
};
use ceyx_storage::act::{ActOutcome, ActPlan, ActState, StepContent, run_act};
use ceyx_storage::claim::{ClaimKind, ClaimName, claim_name};
use ceyx_storage::removal::save_content;
use ceyx_storage::sequence::{ContentName, StepHolding, StepPlace};
use ceyx_storage::store::{ObjectStore, StoreFuture};

use super::check::DraftImage;
use super::name::numbered;
use super::refusal::ImportFailure;
use super::search::search_of;
use crate::entry::{entry_body, entry_sequence, read_entry};
use crate::folder::{ActRecords, FolderActs, Requester};

/// The most names an import tries in its folder before it answers that the name is taken.
const MOST_NAMES: u32 = 1_000;

/// The entry an import creates, before its content is written.
pub(super) struct NewEntry<'a> {
    /// Its `id`, the `id` of the dashboard of the draft.
    pub(super) id: &'a Identifier,
    /// The dashboard of the draft, with its own `id`.
    pub(super) dashboard: &'a DashboardDocument,
    /// Its canonical bytes, the first version (CON-5.14).
    pub(super) bytes: &'a [u8],
    /// The images it names, written again.
    pub(super) images: &'a [DraftImage],
    /// The folder it goes in.
    pub(super) folder: &'a Identifier,
    /// The instant of the act.
    pub(super) now: &'a Instant,
}

/// The `id` of a new entry: `e_` and 32 lowercase hexadecimal digits of a new identifier of the
/// randomness port (ENG-4.2), as the `id` of `ceyx.entry` says.
///
/// # Errors
///
/// The failure of [`new_identifier`].
pub(super) fn new_entry_id(acts: &FolderActs<'_>) -> Result<Identifier, Failure> {
    let identifier = new_identifier(acts.writer.clock, acts.writer.randomness)?;
    Identifier::parse(&format!("e_{}", identifier.simple())).ok_or_else(Failure::internal)
}

/// The kinds of the entry of `dashboard`: a pattern or a dashboard (CON-2.25).
fn kinds_of(
    dashboard: &DashboardDocument,
) -> (EntryStateKind, ClaimKind, ActivityRecordActedOnKind) {
    if dashboard.kind == Some(DashboardKind::Pattern) {
        (
            EntryStateKind::Pattern,
            ClaimKind::Pattern,
            ActivityRecordActedOnKind::Pattern,
        )
    } else {
        (
            EntryStateKind::Dashboard,
            ClaimKind::Dashboard,
            ActivityRecordActedOnKind::Dashboard,
        )
    }
}

/// `name` as a content name of the state.
fn content_of(name: &ContentName) -> Result<EntryStateContentName, Failure> {
    Ok(EntryStateContentName {
        generation: SafeInteger::new(i64::from(name.generation())).ok_or_else(Failure::internal)?,
        sha256: super::check::hexadecimal(name.digest())?,
    })
}

/// The plan of the first step of the entry, for [`run_act`]: its sequence empty, then its
/// images and its first version written as content, then its state (STO-3.15).
struct ImportPlan<'a> {
    /// The entry.
    entry: &'a NewEntry<'a>,
    /// Its name in the folder.
    name: &'a str,
    /// Who creates it.
    by: EntryStatePerson,
    /// The claim of its name.
    claim: StepPlace,
    /// The condemned content of the server.
    condemned: &'a dyn ceyx_storage::removal::CondemnedContent,
}

impl ImportPlan<'_> {
    /// The state of the entry whose first version is `first`.
    fn state(&self, first: EntryStateContentName) -> EntryStateDocument {
        let entry = self.entry;
        EntryStateDocument {
            changed: entry.now.clone(),
            contract: EntryStateContract::CeyxEntryState,
            contract_version: crate::entry::ENTRY_STATE_VERSION.to_owned(),
            created: EntryStateCreated {
                at: entry.now.clone(),
                by: self.by.clone(),
            },
            description: None,
            draft: None,
            endorsed: None,
            first_version: first,
            folder: entry.folder.clone(),
            id: entry.id.clone(),
            kind: kinds_of(entry.dashboard).0,
            name: self.name.to_owned(),
            published: None,
            search: search_of(entry.dashboard, self.name),
            tags: None,
            trash: None,
            uses: None,
        }
    }
}

impl ActPlan for ImportPlan<'_> {
    type Checked = ();

    fn read_and_check<'a>(&'a self, store: &'a dyn ObjectStore) -> StoreFuture<'a, ActState<()>> {
        Box::pin(async move {
            match read_entry(store, self.entry.id).await? {
                None => Ok(ActState::On {
                    after: None,
                    checked: (),
                }),
                Some(_) => Err(Failure::new(ErrorCode::LIB_STATE_CHANGED)),
            }
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        (): &'a (),
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(async move {
            for image in self.entry.images {
                save_content(store, image.bytes.clone(), self.condemned).await?;
            }
            let first = save_content(store, self.entry.bytes.to_vec(), self.condemned).await?;
            Ok(StepContent {
                holding: StepHolding::State(entry_body(&self.state(content_of(&first)?))?),
                claim: Some(self.claim.clone()),
            })
        })
    }
}

/// The record of the import of `entry` named `name` by `requester` (CON-15.7, CON-15.16).
fn act_of(requester: &Requester<'_>, entry: &NewEntry<'_>, name: &str) -> Act {
    let person = requester.viewer.asker.person;
    let after = Node::Object(vec![
        (
            "folder".to_owned(),
            Node::Text(entry.folder.as_str().to_owned()),
        ),
        ("name".to_owned(), Node::Text(name.to_owned())),
    ]);
    Act {
        act: RecordedAct::Import,
        actor: Actor::Person(ActivityRecordPersonIdentity {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        }),
        door: requester.door.clone(),
        object: Some(ActedOn::Item {
            kind: kinds_of(entry.dashboard).2,
            id: entry.id.as_str().to_owned(),
            version: None,
        }),
        change: Change {
            before: None,
            after: Some(after),
        },
        request_id: requester.request_id.clone(),
    }
}

/// Claims the name of the dashboard of `entry` in its folder, or the name followed by a space
/// and the smallest number from 2 in parentheses that is free (EXP-7.9), and answers the name
/// and its claim.
///
/// # Errors
///
/// `CYX_LIB_NAME_TAKEN` when the first 1 000 names are taken; the failures of storage.
async fn claimed_name(
    acts: &FolderActs<'_>,
    entry: &NewEntry<'_>,
) -> Result<(String, StepPlace), Failure> {
    let holders = crate::entry::EntryHolders {
        store: acts.reading.store,
        forms: acts.reading.forms,
    };
    let kind = kinds_of(entry.dashboard).1;
    for number in 1..=MOST_NAMES {
        let name = numbered(&entry.dashboard.name, number);
        let claim = ClaimName::new(entry.folder, kind, &acts.reading.forms.form(&name))?;
        match claim_name(acts.writer, &holders, &claim, entry.id).await {
            Ok(place) => return Ok((name, place)),
            Err(failure) if failure.code_text() == "CYX_LIB_NAME_TAKEN" => {}
            Err(failure) => return Err(failure),
        }
    }
    Err(Failure::new(ErrorCode::LIB_NAME_TAKEN))
}

/// Creates the entry `entry` (EXP-7.2, CON-16.13): its name claimed, the act recorded, its
/// content written and its first step created, the commit point (STO-3.15).
///
/// # Errors
///
/// `CYX_LIB_NAME_TAKEN` as [`claimed_name`]; `CYX_ACT_UNAVAILABLE` when the record cannot be
/// written (CON-15.4); `CYX_STO_CONFLICT` when the step is taken; the failures of storage.
pub(super) async fn create_entry(
    acts: &FolderActs<'_>,
    requester: &Requester<'_>,
    entry: &NewEntry<'_>,
) -> Result<(), ImportFailure> {
    let (name, claim) = claimed_name(acts, entry).await?;
    let person = requester.viewer.asker.person;
    let plan = ImportPlan {
        entry,
        name: &name,
        by: EntryStatePerson {
            issuer: person.issuer.clone(),
            subject: person.subject.clone(),
        },
        claim,
        condemned: acts.condemned,
    };
    let records = ActRecords {
        witnesses: acts.witnesses,
        act: act_of(requester, entry, &name),
        made_on: None,
    };
    match run_act(acts.writer, &entry_sequence(entry.id)?, &plan, &records).await? {
        ActOutcome::Written(_) => Ok(()),
        ActOutcome::Taken(_) | ActOutcome::Gone => {
            Err(ImportFailure::from(Failure::new(ErrorCode::STO_CONFLICT)))
        }
    }
}
