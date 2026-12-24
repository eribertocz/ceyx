//! What a server keeps of the folder tree between its acts (STO-3.13): the parts it verified,
//! which never change, so that an act reads the last step and the parts that changed since; and
//! the turn of the acts of this server, which go one after another on the one sequence of the
//! tree (CON-17.9).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use ceyx_contracts::error::Failure;

use super::body::parts_of;
use super::folder::{Folder, NameForm};
use super::held::HeldTree;
use super::read::{fault_of, folders_sequence, read_part};
use super::several::{ReadFuture, Several};
use crate::sequence::{
    ContentName, SequenceName, Step, StepNumber, StepRead, end_after, end_of, read_step, state_of,
};
use crate::store::{ObjectStore, corrupt};

/// The most bytes of the parts a server keeps, as [`Folder::memory_bytes`] counts them: 128 MiB,
/// room for the 10 000 folders of STO-5.7 with every one of the largest size (CON-49.3). What
/// does not fit is read at each act.
pub const MOST_KEPT_BYTES: usize = 128 * 1_024 * 1_024;

/// The folders of a part, verified against its name and checked (CON-50.4).
pub(super) type PartFolders = Arc<[Arc<Folder>]>;

/// A part kept.
#[derive(Clone)]
struct KeptPart {
    /// Its content name.
    name: ContentName,
    /// Its folders.
    folders: PartFolders,
}

/// What is kept, behind its lock.
#[derive(Default)]
struct Kept {
    /// The last step of `folders` read.
    last: Option<Step>,
    /// The tree of that step, when every one of its parts is kept.
    tree: Option<Arc<HeldTree>>,
    /// The parts, one of each bucket at most.
    parts: BTreeMap<u8, KeptPart>,
}

/// What a server keeps of the folder tree. It holds only parts verified against their names, one
/// of each bucket and [`MOST_KEPT_BYTES`] in all at most; the last step is read from storage
/// each time (STO-5.4).
pub struct KeptTree {
    /// What is kept.
    kept: Mutex<Kept>,
    /// The most bytes of the parts.
    most_bytes: usize,
    /// Held by the act of this server that writes the next step of the tree.
    turn: tokio::sync::Mutex<()>,
}

impl Default for KeptTree {
    fn default() -> Self {
        Self::within(MOST_KEPT_BYTES)
    }
}

/// The end of `folders` read from storage.
struct End {
    /// Its last step.
    last: Option<Step>,
    /// Whether the last step kept is no longer in storage, as after a restore under the server.
    is_another: bool,
}

impl KeptTree {
    /// Nothing kept yet, and at most `most_bytes` bytes of parts later.
    #[must_use]
    pub fn within(most_bytes: usize) -> Self {
        Self {
            kept: Mutex::new(Kept::default()),
            most_bytes,
            turn: tokio::sync::Mutex::new(()),
        }
    }

    /// The turn of an act that writes the next step of the tree: the acts of this server wait for
    /// one another here, in the order they came, instead of losing the step to each other. Which
    /// act comes first is decided by the step alone (STO-3.3).
    pub async fn turn(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.turn.lock().await
    }

    /// Reads the folder tree (STO-3.13, CON-50.4): the last step of `folders`, always from
    /// storage (STO-5.4), then the parts its state names that are not kept, each verified, and
    /// checks the tree whole. Names are compared in the form `forms` gives. It writes nothing.
    ///
    /// # Errors
    ///
    /// As [`super::read_tree`]; [`Failure::internal`] when the lock is broken.
    pub async fn read(
        &self,
        store: &dyn ObjectStore,
        forms: &dyn NameForm,
    ) -> Result<Arc<HeldTree>, Failure> {
        let end = self.end(store).await?;
        let state = state_of(store, end.last.clone()).await?;
        if let Some(tree) = self.tree_of(state.as_ref())? {
            return Ok(if tree.last == end.last {
                tree
            } else {
                Arc::new(HeldTree {
                    last: end.last,
                    ..HeldTree::clone(&tree)
                })
            });
        }
        let named = state.as_ref().map(parts_of).transpose()?;
        let named = named.unwrap_or_default();
        let parts = self.parts_of(store, &named).await?;
        let mut folders = BTreeMap::new();
        for folder in parts.values().flat_map(|folders| folders.iter()) {
            let id = folder.id.as_str().to_owned();
            if folders.insert(id, Arc::clone(folder)).is_some() {
                return Err(corrupt());
            }
        }
        if fault_of(&folders, forms).is_some() {
            return Err(corrupt());
        }
        let tree = Arc::new(HeldTree {
            last: end.last,
            state,
            folders,
            parts: named,
        });
        self.keep(&tree, parts, end.is_another)?;
        Ok(tree)
    }

    /// The bytes of the lists of the parts kept, besides the folders themselves, which the trees
    /// read share.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock is broken.
    pub fn list_bytes(&self) -> Result<usize, Failure> {
        let kept = self.lock()?;
        let folders: usize = kept.parts.values().map(|part| part.folders.len()).sum();
        Ok(folders * size_of::<Arc<Folder>>() + kept.parts.len() * size_of::<(u8, KeptPart)>())
    }

    /// The bytes of the parts kept, as the bound counts them.
    #[cfg(test)]
    pub(super) fn bytes(&self) -> usize {
        let kept = self.kept.lock().unwrap();
        let folders = kept.parts.values().flat_map(|part| part.folders.iter());
        folders.map(|folder| folder.memory_bytes()).sum()
    }

    /// The end of `folders`. A server that knows a step reads it again with the one after it, both
    /// at once, and goes on from there (STO-3.5); one that knows none, or whose step is no longer
    /// the one storage holds, lists the sequence.
    async fn end(&self, store: &dyn ObjectStore) -> Result<End, Failure> {
        let sequence = folders_sequence()?;
        let known = self.lock()?.last.clone();
        let Some(known) = known else {
            let last = end_of(store, &sequence).await?;
            return Ok(End {
                last,
                is_another: false,
            });
        };
        let number = known.number();
        let numbers = std::iter::once(number).chain(number.next());
        let reads = numbers
            .map(|number| -> ReadFuture<'_, _> { Box::pin(step_of(store, &sequence, number)) });
        let mut reads = Several::new(reads);
        let held = reads.next().await.transpose()?.flatten();
        let next = reads.next().await.transpose()?.flatten();
        if held.as_ref() != Some(&known) {
            let last = end_of(store, &sequence).await?;
            return Ok(End {
                last,
                is_another: true,
            });
        }
        let last = match next {
            Some(next) => end_after(store, next).await?,
            None => known,
        };
        Ok(End {
            last: Some(last),
            is_another: false,
        })
    }

    /// The tree kept whose state is `state`.
    fn tree_of(&self, state: Option<&Step>) -> Result<Option<Arc<HeldTree>>, Failure> {
        let kept = self.lock()?;
        Ok(kept
            .tree
            .as_ref()
            .filter(|tree| state.is_some() && tree.state.as_ref() == state)
            .cloned())
    }

    /// The folders of each part of `named`: those kept under the same name as they are, and the
    /// others read, several at once.
    async fn parts_of(
        &self,
        store: &dyn ObjectStore,
        named: &BTreeMap<u8, ContentName>,
    ) -> Result<BTreeMap<u8, PartFolders>, Failure> {
        let mut parts: BTreeMap<u8, PartFolders> = {
            let kept = self.lock()?;
            let held = kept.parts.iter();
            held.filter(|(bucket, part)| named.get(bucket) == Some(&part.name))
                .map(|(bucket, part)| (*bucket, Arc::clone(&part.folders)))
                .collect()
        };
        let missing: Vec<(u8, ContentName)> = named
            .iter()
            .filter(|(bucket, _)| !parts.contains_key(bucket))
            .map(|(bucket, name)| (*bucket, *name))
            .collect();
        let reads = missing.iter().map(|(bucket, name)| -> ReadFuture<'_, _> {
            Box::pin(async move { Ok((*bucket, read_part(store, *bucket, name).await?)) })
        });
        let mut reads = Several::new(reads);
        while let Some(read) = reads.next().await {
            let (bucket, folders) = read?;
            parts.insert(bucket, folders);
        }
        Ok(parts)
    }

    /// Keeps `parts`, those of `tree`, in the order of their buckets while they fit, unless a
    /// later step is known; whatever is known when `is_another`.
    fn keep(
        &self,
        tree: &Arc<HeldTree>,
        parts: BTreeMap<u8, PartFolders>,
        is_another: bool,
    ) -> Result<(), Failure> {
        let number = |last: &Option<Step>| last.as_ref().map(Step::number);
        let mut kept = self.lock()?;
        if !is_another && number(&kept.last) > number(&tree.last) {
            return Ok(());
        }
        let mut held = BTreeMap::new();
        let mut total = 0;
        for (bucket, folders) in parts {
            let bytes: usize = folders.iter().map(|folder| folder.memory_bytes()).sum();
            let Some(name) = tree.parts.get(&bucket).copied() else {
                continue;
            };
            if total + bytes <= self.most_bytes {
                total += bytes;
                held.insert(bucket, KeptPart { name, folders });
            }
        }
        *kept = Kept {
            last: tree.last.clone(),
            tree: (held.len() == tree.parts.len()).then(|| Arc::clone(tree)),
            parts: held,
        };
        Ok(())
    }

    /// What is kept, locked.
    fn lock(&self) -> Result<MutexGuard<'_, Kept>, Failure> {
        self.kept.lock().map_err(|_| Failure::internal())
    }
}

/// Step `number` of `sequence`, `None` when it is absent.
async fn step_of(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<Option<Step>, Failure> {
    Ok(match read_step(store, sequence, number).await? {
        StepRead::Found(step) => Some(step),
        StepRead::Absent => None,
    })
}
