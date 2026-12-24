//! A snapshot of a large index leaves the server to its rounds and to whoever asks (STO-5.5,
//! STO-5.10, storage test case 45), and holds few parts in memory.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use ceyx_contracts::document::{ContractName, Node};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::super::write::NAMES_AT_ONCE;
use super::super::{
    IndexToSnapshot, PARTS_AT_ONCE, Positions, SnapshotSequence, SnapshotSource, SnapshotTaken,
    read_snapshot_content, take_snapshot,
};
use super::{content_of, indexed, names_of, positions, sessions};
use crate::library::StoredBody;
use crate::library::tests::{MemoryStore, NoneCondemned, name};

/// The items of the largest installation Ceyx is designed for (STO-5.7).
const ITEMS: usize = 100_000;

/// The most sequences of a part (CON-55.4).
const MOST_OF_A_PART: usize = 1_000;

/// What a server does beside a snapshot: how many times its rounds had their turn, and the most
/// work of the snapshot between two of them.
#[derive(Default)]
struct Beside {
    /// The turns so far.
    turns: AtomicU64,
    /// The names and the sequences read out since the last turn.
    read_out: AtomicUsize,
    /// The most of them between two turns.
    most_read_out: AtomicUsize,
}

impl Beside {
    /// Counts `count` names or sequences read out.
    fn read(&self, count: usize) {
        let now = self.read_out.fetch_add(count, Ordering::SeqCst) + count;
        self.most_read_out.fetch_max(now, Ordering::SeqCst);
    }

    /// The rounds have their turn until `ended`.
    async fn rounds(&self, ended: &AtomicBool) {
        while !ended.load(Ordering::SeqCst) {
            self.turns.fetch_add(1, Ordering::SeqCst);
            self.read_out.store(0, Ordering::SeqCst);
            tokio::task::yield_now().await;
        }
    }
}

/// An index of [`ITEMS`] sequences, each with a small body.
struct Large<'a> {
    /// Its positions.
    positions: Positions,
    /// The names, in increasing byte order.
    names: Vec<SequenceName>,
    /// The body of each.
    body: StoredBody,
    /// What the server does beside.
    beside: &'a Beside,
}

impl<'a> Large<'a> {
    /// The index, read out beside `beside`.
    fn new(beside: &'a Beside) -> Self {
        let contract = ContractName::Grants.as_str();
        let text = |text: &str| Node::Text(text.to_owned());
        Self {
            positions: positions(),
            names: (0..ITEMS)
                .map(|item| name(&format!("grants/f_{item:06}")))
                .collect(),
            body: StoredBody::other(StepBody {
                contract: contract.to_owned(),
                contract_version: "1.0.0".to_owned(),
                as_read: Node::Object(vec![
                    ("contract".to_owned(), text(contract)),
                    ("contract_version".to_owned(), text("1.0.0")),
                    ("grants".to_owned(), Node::List(Vec::new())),
                ]),
            }),
            beside,
        }
    }
}

impl SnapshotSource for Large<'_> {
    fn positions(&self) -> &Positions {
        &self.positions
    }

    fn names_after(
        &self,
        after: Option<&SequenceName>,
        most: usize,
    ) -> Result<Vec<SequenceName>, Failure> {
        let first = after.map_or(0, |after| self.names.partition_point(|name| name <= after));
        let names: Vec<SequenceName> = self.names.iter().skip(first).take(most).cloned().collect();
        self.beside.read(names.len());
        Ok(names)
    }

    fn sequence(&self, name: &SequenceName) -> Result<Option<SnapshotSequence>, Failure> {
        self.beside.read(1);
        Ok(Some(SnapshotSequence {
            sequence: name.clone(),
            number: StepNumber::FIRST,
            body: Some(self.body.clone()),
        }))
    }
}

/// A store that counts the parts being written at once, and in which turns of the rounds they were.
struct Counted<'a> {
    /// The store.
    inner: MemoryStore,
    /// What the server does beside.
    beside: &'a Beside,
    /// The objects being written.
    now: AtomicUsize,
    /// The most at once.
    most: AtomicUsize,
    /// The turn of the rounds each was asked in.
    asked: Mutex<Vec<u64>>,
}

impl ObjectStore for Counted<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let now = self.now.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(now, Ordering::SeqCst);
            let turn = self.beside.turns.load(Ordering::SeqCst);
            self.asked.lock().unwrap().push(turn);
            // The answer takes a few turns, as one of a store does.
            for _ in 0..5 {
                tokio::task::yield_now().await;
            }
            self.now.fetch_sub(1, Ordering::SeqCst);
            self.inner.create(name, body).await
        })
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.inner.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

#[tokio::test]
async fn sto_5_5_sto_5_10_test_case_45_the_rounds_go_on_while_a_snapshot_of_100_000_items_is_taken()
{
    assert_eq!((PARTS_AT_ONCE, NAMES_AT_ONCE), (8, 1_000));
    let (beside, ended) = (Beside::default(), AtomicBool::new(false));
    let source = Large::new(&beside);
    let store = Counted {
        inner: MemoryStore::default(),
        beside: &beside,
        now: AtomicUsize::new(0),
        most: AtomicUsize::new(0),
        asked: Mutex::default(),
    };
    // One worker serves everything, so that whatever holds it holds the rounds too.
    let snapshot = async {
        let taken = take_snapshot(&store, &NoneCondemned, &source).await;
        ended.store(true, Ordering::SeqCst);
        taken.unwrap()
    };
    let (taken, ()) = tokio::join!(biased; snapshot, beside.rounds(&ended));

    let SnapshotTaken::Written(written) = taken else {
        panic!("the snapshot is taken");
    };
    let most = beside.most_read_out.load(Ordering::SeqCst);
    assert!(
        most <= NAMES_AT_ONCE.max(MOST_OF_A_PART),
        "{most} read out at once"
    );
    let asked = store.asked.into_inner().unwrap();
    assert!(asked.len() > 4_000, "{} objects", asked.len());
    let one_turn = |objects: &[u64]| objects.first() == objects.last();
    let together = asked
        .windows(PARTS_AT_ONCE + 1)
        .filter(|asked| one_turn(asked));
    assert_eq!(together.count(), 0, "the rounds had a turn between them");
    assert!(store.most.load(Ordering::SeqCst) <= PARTS_AT_ONCE);
    let read = read_snapshot_content(&store.inner, &written).await.unwrap();
    assert_eq!(names_of(&read), source.names);
}

/// A source that loses a sequence between its name and itself, as when its entry is removed.
struct Losing<'a> {
    /// The index.
    index: IndexToSnapshot<'a>,
    /// The sequence lost.
    lost: SequenceName,
}

impl SnapshotSource for Losing<'_> {
    fn positions(&self) -> &Positions {
        self.index.positions()
    }

    fn names_after(
        &self,
        after: Option<&SequenceName>,
        most: usize,
    ) -> Result<Vec<SequenceName>, Failure> {
        self.index.names_after(after, most)
    }

    fn sequence(&self, name: &SequenceName) -> Result<Option<SnapshotSequence>, Failure> {
        if *name == self.lost {
            return Ok(None);
        }
        self.index.sequence(name)
    }
}

#[tokio::test]
async fn sto_5_5_an_item_removed_while_the_index_is_read_out_has_no_part() {
    let (store, index) = indexed().await;
    let source = Losing {
        index: IndexToSnapshot::new(&index, sessions(), positions()),
        lost: name("entries/d_a"),
    };
    let taken = take_snapshot(&store, &NoneCondemned, &source)
        .await
        .unwrap();
    let SnapshotTaken::Written(written) = taken else {
        panic!("the snapshot is taken");
    };
    let read = read_snapshot_content(&store, &written).await.unwrap();
    let mut left = names_of(&content_of(&index, positions()));
    left.retain(|name| *name != source.lost);
    assert_eq!(names_of(&read), left);
}
