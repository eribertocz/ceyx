//! Cleaning in its two phases, 24 hours apart [Default] (STO-9.3): a `condemn` turn lists what
//! is removable, writes the names as one `ceyx.condemned` (CON-56) and names it by a step of
//! `work/cleaning` and its notice (STO-9.5); a later `delete` turn takes its step first, reads
//! the sequences again, deletes what was condemned and is still removable, and spares the rest
//! (STO-9.7). It never deletes a name that was not condemned, but the objects of a forgotten
//! person, which go at the next turn without the wait (STO-9.4). Cleaning is one-at-a-time
//! work, once a day [Default]; with `storage.cleaning = "command"` no server takes it (STO-9.9).
//! A turn writes in its log what it removed, by kind and count.

mod bundles;
pub mod condemned;
mod ending;
mod folders;
mod forgotten;
mod kinds;
mod others;
mod trash;

use std::collections::BTreeSet;

use ceyx_contracts::error::Failure;
use ceyx_storage::bundle::Version;
use ceyx_storage::session::SealedSteps;
use ceyx_storage::store::ObjectName;
use ceyx_storage::tree::{NameForm, read_tree};
use ceyx_storage::work::{
    CleaningDue, CleaningPhase, Work, WorkStep, cleaning_due, read_work, take_work,
};

use crate::settings::CleaningBy;
use crate::turn::Turns;
use condemned::{first_condemned, read_list, write_list};
use ending::Ending;
use folders::TreeRemoval;
use trash::{TrashFound, end_entries, stayed, trash_found};

/// The prefix of the names of the content objects (STO-3.1).
const CONTENT_PREFIX: &str = "content/";

/// What a cleaning turn reads besides the store.
#[derive(Clone, Copy)]
pub struct CleaningInputs<'a> {
    /// The versions of the servers alive (STO-7.5).
    pub alive: &'a [Version],
    /// The sealed steps of the server, to read the sessions and the sign-in attempts.
    pub sealed: &'a SealedSteps<'a>,
    /// The form of CNV-4.2 of names.
    pub forms: &'a dyn NameForm,
    /// The depth of folders (CON-17.8).
    pub levels: usize,
}

/// How a cleaning turn ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cleaned {
    /// The operator cleans with `ceyx storage clean`: no server takes the turn (STO-9.9).
    ByCommand,
    /// No step was due.
    NotDue,
    /// Another server took the turn.
    Taken,
    /// This server condemned this many names.
    Condemned(usize),
    /// This server deleted this many objects.
    Deleted(usize),
}

/// What is removable now, and what the delete turn does first.
pub(crate) struct Removable {
    /// The names.
    pub(crate) names: BTreeSet<ObjectName>,
    /// What of the trash bin is past its time.
    trash: TrashFound,
}

/// `names`, in byte order, with the steps before the contents: a turn that stops halfway leaves
/// no step that names a missing content, and, the steps of a sequence being in the order of their
/// numbers, no gap (STO-9.10, STO-11.13).
fn in_order<'a>(names: impl Iterator<Item = &'a ObjectName>) -> Vec<&'a ObjectName> {
    let (contents, mut steps): (Vec<_>, Vec<_>) =
        names.partition(|name| name.as_str().starts_with(CONTENT_PREFIX));
    steps.extend(contents);
    steps
}

impl Turns<'_, '_> {
    /// The cleaning turn, when this server cleans and a step is due (CON-53.4).
    ///
    /// # Errors
    ///
    /// The failures of storage and of the feed.
    pub async fn cleaning_turn(&self, inputs: CleaningInputs<'_>) -> Result<Cleaned, Failure> {
        if self.settings.cleaning == CleaningBy::Command {
            return Ok(Cleaned::ByCommand);
        }
        self.clean_once(inputs).await
    }

    /// One turn of cleaning, whoever runs it: the server, or `ceyx storage clean` (STO-9.9).
    ///
    /// # Errors
    ///
    /// The failures of storage and of the feed.
    pub async fn clean_once(&self, inputs: CleaningInputs<'_>) -> Result<Cleaned, Failure> {
        let store = self.writer.store;
        let held = read_work(store, Work::Cleaning).await?;
        let due = cleaning_due(
            store,
            self.writer.clock,
            &held,
            self.settings.removal_wait,
            self.settings.cleaning_every,
        )
        .await?;
        match due {
            CleaningDue::NotYet => Ok(Cleaned::NotDue),
            CleaningDue::Condemn => self.condemn(inputs, &held).await,
            CleaningDue::Delete(list) => self.delete(inputs, &held, list).await,
        }
    }

    /// The `condemn` turn (STO-9.5).
    async fn condemn(
        &self,
        inputs: CleaningInputs<'_>,
        held: &ceyx_storage::work::HeldWork,
    ) -> Result<Cleaned, Failure> {
        let now = self.writer.clock.wall_time();
        let forgotten = forgotten::delete_forgotten(self.writer.store).await?;
        bundles::update_bundles(self.writer, inputs.alive, now, self.settings.keep_bundles).await?;
        let removable = self.removable(inputs).await?;
        let names = first_condemned(&removable.names);
        let list = write_list(self.writer.store, &names, self.condemned).await?;
        let step = WorkStep::Cleaning {
            phase: CleaningPhase::Condemn,
            condemned: list,
        };
        let Some(taken) = take_work(self.writer, held, &step).await? else {
            return Ok(Cleaned::Taken);
        };
        self.notice(&taken).await?;
        tracing::info!(
            event = "cleaning_condemned",
            condemned = names.len(),
            forgotten_removed = forgotten
        );
        Ok(Cleaned::Condemned(names.len()))
    }

    /// The `delete` turn of the list `list` (STO-9.7): its step first, then the work.
    async fn delete(
        &self,
        inputs: CleaningInputs<'_>,
        held: &ceyx_storage::work::HeldWork,
        list: ceyx_storage::sequence::ContentName,
    ) -> Result<Cleaned, Failure> {
        let step = WorkStep::Cleaning {
            phase: CleaningPhase::Delete,
            condemned: list,
        };
        let Some(taken) = take_work(self.writer, held, &step).await? else {
            return Ok(Cleaned::Taken);
        };
        self.notice(&taken).await?;
        let condemned = read_list(self.writer.store, &list)
            .await?
            .into_iter()
            .collect();
        let removable = self.removable(inputs).await?;
        self.delete_found(inputs, &condemned, &removable).await
    }

    /// Deletes what of `condemned` is in `removable`, once the entries and the folders past
    /// their time ended; what of them was recovered since `removable` was read is spared whole
    /// (STO-9.7, CON-66.3).
    ///
    /// # Errors
    ///
    /// The failures of storage and of the feed.
    pub(crate) async fn delete_found(
        &self,
        inputs: CleaningInputs<'_>,
        condemned: &BTreeSet<ObjectName>,
        removable: &Removable,
    ) -> Result<Cleaned, Failure> {
        let now = self.writer.clock.wall_time();
        let ending = Ending {
            writer: self.writer,
            feed: self.feed,
        };
        let ended = end_entries(ending, inputs.forms, &removable.trash.ending, now).await?;
        let removal = TreeRemoval {
            ending,
            forms: inputs.forms,
            condemned: self.condemned,
            levels: inputs.levels,
        };
        let folders = removal.remove(&removable.trash.folders, now).await?;
        let stayed = stayed(self.writer.store, inputs.forms, &removable.trash).await?;
        let mut deleted = 0;
        for name in in_order(condemned.intersection(&removable.names)) {
            if stayed.contains(name) {
                continue;
            }
            self.writer.store.delete(name).await?;
            deleted += 1;
        }
        tracing::info!(
            event = "cleaning_deleted",
            deleted,
            spared = condemned.len() - deleted,
            entries_removed = ended,
            folders_removed = folders
        );
        Ok(Cleaned::Deleted(deleted))
    }

    /// Everything removable now (STO-9.10).
    ///
    /// # Errors
    ///
    /// The failures of storage.
    pub(crate) async fn removable(&self, inputs: CleaningInputs<'_>) -> Result<Removable, Failure> {
        let store = self.writer.store;
        let clock = self.writer.clock;
        let now = clock.wall_time();
        let tree = read_tree(store, inputs.forms).await?;
        let trash = trash_found(store, &tree, now).await?;
        let mut names = trash.objects.clone();
        names.extend(
            others::expired_activity(store, clock, self.settings.keep_activity_days).await?,
        );
        names.extend(others::sealed_past(inputs.sealed, now).await?);
        names.extend(others::own_work(store, now).await?);
        names.extend(others::covered_by_snapshots(store, now, self.settings.keep_feeds).await?);
        names.extend(bundles::left_out(store).await?);
        Ok(Removable { names, trash })
    }
}
