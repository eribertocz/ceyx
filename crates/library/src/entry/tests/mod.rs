//! The tests of the entries (CON-16, CON-48), over the world of the folder tests.

mod acts;
mod lists;
mod model_names;
mod state;
mod trash;
mod unavailable;

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryDocument, EntryStateContentName, EntryStateContract, EntryStateCreated,
    EntryStateDocument, EntryStateKind, EntryStatePerson, Identity, Instant,
};
use ceyx_index::library::{Freshness, LibraryIndex};
use ceyx_roles::Level;
use ceyx_storage::claim::claim_name;
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome};

use super::claim::EntryHolders;
use super::{
    EntryChange, EntryOutcome, EntryRequest, PanelUses, entry_body, entry_sequence, read_entry_for,
    run_entry_act,
};
use crate::folder::tests::{Lowercase, Someone, World};

/// No library panel is used.
pub(crate) struct NoUses;

impl PanelUses for NoUses {
    fn used_in(&self, _: &Identifier) -> Result<Vec<Identifier>, Failure> {
        Ok(Vec::new())
    }
}

/// An index that is never behind and settles every announcement.
pub(crate) struct Fresh;

impl Freshness for Fresh {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// The identifier `text`.
pub(crate) fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// The state of a dashboard `entry` named `name` in `folder`, created by `who`.
pub(crate) fn dashboard(
    entry: &str,
    name: &str,
    folder: &Identifier,
    who: &Someone,
) -> EntryStateDocument {
    let at = Instant::parse("2026-12-18T09:00:00.000Z").unwrap();
    EntryStateDocument {
        changed: at.clone(),
        contract: EntryStateContract::CeyxEntryState,
        contract_version: "1.0.0".to_owned(),
        created: EntryStateCreated {
            at,
            by: EntryStatePerson {
                issuer: who.person.issuer.clone(),
                subject: who.person.subject.clone(),
            },
        },
        description: None,
        draft: None,
        endorsed: None,
        first_version: EntryStateContentName {
            generation: SafeInteger::new(0).unwrap(),
            sha256: "ab".repeat(32),
        },
        folder: folder.clone(),
        id: id(entry),
        kind: EntryStateKind::Dashboard,
        name: name.to_owned(),
        published: None,
        search: None,
        tags: None,
        trash: None,
        uses: None,
    }
}

/// Stores `state` as the first step of its entry, its name claimed first (CON-16.14).
pub(crate) async fn seed(world: &World, state: &EntryStateDocument) {
    let holders = EntryHolders {
        store: world.store,
        forms: &Lowercase,
    };
    let claim = ceyx_storage::claim::ClaimName::new(
        &state.folder,
        super::claim::kind_of(state.kind.as_str()).unwrap(),
        &ceyx_storage::tree::NameForm::form(&Lowercase, &state.name),
    )
    .unwrap();
    let place = claim_name(world.writer, &holders, &claim, &state.id)
        .await
        .unwrap();
    let step = NewStep {
        holding: StepHolding::State(entry_body(state).unwrap()),
        record_id: None,
        claim: Some(place),
    };
    let written = world
        .writer
        .write(&entry_sequence(&state.id).unwrap(), None, step)
        .await
        .unwrap();
    assert!(matches!(written, WriteOutcome::Written(_)));
}

/// The entry `entry` as `who` reads it.
pub(crate) async fn read(
    world: &World,
    who: &Someone,
    entry: &Identifier,
) -> Result<EntryDocument, Failure> {
    read_entry_for(world.reading(), &who.viewer(), entry, &NoUses).await
}

/// The state of the entry `entry`, as an administrator reads it.
pub(crate) async fn on(world: &World, entry: &Identifier) -> Identity {
    read(world, &Someone::administrator(), entry)
        .await
        .unwrap()
        .identity
}

/// `change` of `entry` by `who`, on its current state.
pub(crate) async fn act(
    world: &World,
    who: &Someone,
    entry: &Identifier,
    change: EntryChange,
) -> Result<EntryDocument, Failure> {
    let on = match read(world, who, entry).await {
        Ok(read) => read.identity,
        Err(_) => on(world, entry).await,
    };
    let request = EntryRequest {
        entry: entry.clone(),
        on,
        change,
    };
    match run_entry_act(world.acts(), &who.requester(), &request, &NoUses).await? {
        EntryOutcome::Done(document) => Ok(*document),
        EntryOutcome::PanelInUse(_) => panic!("no library panel is in use"),
    }
}

/// A shared folder `name` at the top, with `grants`, created by the administrator.
pub(crate) async fn folder(world: &World, name: &str, grants: &[(&str, Level)]) -> Identifier {
    let created = world.create(&Someone::administrator(), None, name).await;
    if !grants.is_empty() {
        crate::folder::tests::grants::grant(world, &created, grants).await;
    }
    created
}

/// The index of the store of `world`, built from storage.
pub(crate) async fn index(world: &World) -> LibraryIndex {
    let index = LibraryIndex::new();
    index.rebuild(world.store, &Lowercase).await.unwrap();
    index
}
