//! An act on the structure of folders run in the order of an act (STO-3.15): the tree read and
//! the change checked on it, then its parts and its step written (STO-3.13).

use super::change::{ChangedTree, TreeChange, apply_all, write_parts};
use super::folder::NameForm;
use super::read::read_tree;
use crate::act::{ActPlan, ActState, StepContent};
use crate::removal::CondemnedContent;
use crate::store::{ObjectStore, StoreFuture};

/// The plan of an act on the structure of folders, for [`crate::act::run_act`] on the sequence
/// `folders`. Every start reads the tree again and checks the change on it, so an act that
/// lost the step to another one is checked against the new tree when it is run again
/// (CON-17.9).
pub struct TreeAct<'a> {
    /// The changes, checked in order on one tree and written as one step (STO-3.13).
    pub changes: Vec<TreeChange>,
    /// The form of CNV-4.2 of names, the caller's.
    pub forms: &'a dyn NameForm,
    /// The condemned content the writer's index holds (STO-9.6).
    pub condemned: &'a dyn CondemnedContent,
    /// The depth of folders, a [Default] of the caller (CON-17.8, CON-50.4).
    pub levels: usize,
}

impl ActPlan for TreeAct<'_> {
    type Checked = ChangedTree;

    fn read_and_check<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
    ) -> StoreFuture<'a, ActState<ChangedTree>> {
        Box::pin(async move {
            let on = read_tree(store, self.forms).await?;
            let changed = apply_all(&on, self.changes.clone(), self.forms, self.levels)?;
            Ok(ActState::On {
                after: changed.after().cloned(),
                checked: changed,
            })
        })
    }

    fn write_content<'a>(
        &'a self,
        store: &'a dyn ObjectStore,
        checked: &'a ChangedTree,
    ) -> StoreFuture<'a, StepContent> {
        Box::pin(write_parts(store, checked, self.condemned))
    }
}
