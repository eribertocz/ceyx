//! What an act on a folder asks of the store, whatever the size of the tree (STO-3.13, storage test
//! case 44).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;

use ceyx_contracts::document::{Identifier, Node, SafeInteger, canonical_bytes};
use ceyx_contracts::generated::StepBody;
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome, write_content};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};
use ceyx_storage::tree::bucket_of;

use super::at_once::through;
use super::{Someone, World, kept};
use crate::folder::{TreeRequest, run_tree_act};

/// An integer node.
fn integer(value: impl Into<i64>) -> Node {
    Node::Integer(SafeInteger::new(value.into()).unwrap())
}

/// An object node of `members`.
fn object(members: Vec<(&str, Node)>) -> Node {
    let members = members.into_iter();
    Node::Object(
        members
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// A text node.
fn text(value: &str) -> Node {
    Node::Text(value.to_owned())
}

/// A document of `contract` with `members`.
fn document(contract: &str, members: Vec<(&str, Node)>) -> Node {
    let mut every = vec![
        ("contract", text(contract)),
        ("contract_version", text("1.0.0")),
    ];
    every.extend(members);
    object(every)
}

/// The name of the folder `index` of [`seed`].
fn named(index: usize) -> String {
    format!("f_{index:05}")
}

/// Writes in one step a tree of `count` shared folders in `world`, ten at the top and ten in each of
/// the others, breadth first (STO-12.21).
async fn seed(world: &World, count: usize) {
    let mut buckets: BTreeMap<u8, Vec<Node>> = BTreeMap::new();
    for index in 0..count {
        let mut folder = vec![
            ("id", text(&named(index))),
            ("kind", text("shared")),
            ("name", text(&format!("Folder {index}"))),
        ];
        if index >= 10 {
            folder.push(("parent", text(&named(index / 10 - 1))));
        }
        let bucket = bucket_of(&Identifier::parse(&named(index)).unwrap());
        buckets.entry(bucket).or_default().push(object(folder));
    }
    let mut parts = Vec::new();
    for (bucket, folders) in buckets {
        let members = vec![
            ("bucket", integer(bucket)),
            ("folders", Node::List(folders)),
        ];
        let bytes = canonical_bytes(&document("ceyx.folder_tree_part", members));
        let name = write_content(world.store, bytes, 0).await.unwrap();
        let digest = name.digest().iter().fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        });
        let content = object(vec![
            ("generation", integer(0_u8)),
            ("sha256", text(&digest)),
        ]);
        parts.push(object(vec![
            ("bucket", integer(bucket)),
            ("content", content),
        ]));
    }
    let step = NewStep {
        holding: StepHolding::State(StepBody {
            contract: "ceyx.folder_tree".to_owned(),
            contract_version: "1.0.0".to_owned(),
            as_read: document("ceyx.folder_tree", vec![("parts", Node::List(parts))]),
        }),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new("folders").unwrap();
    let written = world.writer.write(&sequence, None, step).await.unwrap();
    assert!(matches!(written, WriteOutcome::Written(_)));
}

/// A store that notes what it is asked.
struct Noted {
    /// The world whose store it is.
    world: &'static World,
    /// The requests, each its kind and what it is of: the part of the name before its first `/`.
    asked: Mutex<Vec<String>>,
}

impl Noted {
    /// Notes a request of `kind` on `name`.
    fn note(&self, kind: &str, name: &str) {
        let of = name.split('/').next().unwrap_or_default();
        self.asked.lock().unwrap().push(format!("{kind} {of}"));
    }
}

impl ObjectStore for Noted {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.note("create", name.as_str());
        self.world.store.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.note("read", name.as_str());
        self.world.store.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.note("list", prefix);
        self.world.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.world.store.delete(name)
    }
}

/// What the rename of the folder `f_00015`, of the second level, asks of the store in a tree of
/// `count` folders that the server holds.
async fn asked_by_a_rename(count: usize) -> Vec<String> {
    let world = kept(World::new().await);
    seed(world, count).await;
    let store = kept(Noted {
        world,
        asked: Mutex::default(),
    });
    let folder = Identifier::parse(&named(15)).unwrap();
    // The server holds the tree once it read it.
    let on = world.on(&folder).await;
    let who = Someone::administrator();
    let request = TreeRequest::Rename {
        folder: folder.clone(),
        on,
        name: "Revenue".to_owned(),
    };
    let acts = through(world, world.acts(), store);
    run_tree_act(acts, &who.requester(), &request)
        .await
        .unwrap();
    let asked = std::mem::take(&mut *store.asked.lock().unwrap());
    let renamed = world.read(&who, &folder).await.unwrap();
    assert_eq!(renamed.name, "Revenue");
    asked
}

#[tokio::test]
async fn sto_3_13_test_case_44_a_rename_asks_the_same_of_the_store_in_1_000_and_10_000_folders() {
    let small = asked_by_a_rename(1_000).await;
    let large = asked_by_a_rename(10_000).await;
    assert_eq!(large, small);
    let count = |request: &str| large.iter().filter(|asked| *asked == request).count();
    assert_eq!(count("read content"), 0, "no part it holds");
    assert_eq!(count("create content"), 1, "one part");
    assert_eq!(count("create folders"), 1, "one step");
    assert_eq!(count("list folders"), 0, "it knows the last step");
}
