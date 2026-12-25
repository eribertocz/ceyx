//! The tests of the folder tree (STO-3.13, CON-49, CON-50), with the fake store of the
//! sequences.

mod act;
mod kept;
mod read;
mod several;
mod trash;

use std::collections::BTreeMap;
use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::Date;

use super::body::{part_bytes, tree_body};
use super::change::{ChangedTree, TreeChange, apply, apply_all, write_parts};
use super::folder::{Folder, FolderKind, FolderOwner, NameForm, bucket_of};
use super::held::HeldTree;
use super::read::{folders_sequence, read_tree};
use crate::claim::FoldedName;
use crate::removal::tests::Condemned;
use crate::removal::tests::ports::{Ports, put};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{StepHolding, WriteOutcome, write_content};
use crate::store::ObjectStore;

/// The levels of folders of the tests (CON-17.8).
const LEVELS: usize = 8;

/// A form of names for the tests: lowercase.
struct Lowercase;

impl NameForm for Lowercase {
    fn form(&self, name: &str) -> FoldedName {
        FoldedName::new(&name.to_lowercase()).unwrap()
    }
}

/// The identifier `text`.
fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// A shared folder `name` of `id` under `parent`.
fn shared(folder: &str, name: &str, parent: Option<&str>) -> Folder {
    Folder {
        id: id(folder),
        name: name.to_owned(),
        parent: parent.map(id),
        kind: FolderKind::Shared,
        trash: None,
    }
}

/// A personal folder of `id`, last used on `day`, of an owner whose issuer has `issuer`
/// characters.
fn personal(folder: &str, day: &str, issuer: usize) -> Folder {
    Folder {
        id: id(folder),
        name: format!("Personal {folder}"),
        parent: None,
        kind: FolderKind::Personal {
            owner: FolderOwner {
                issuer: "i".repeat(issuer),
                subject: "subject".to_owned(),
            },
            last_used_on: Date::parse(day).unwrap(),
        },
        trash: None,
    }
}

/// Writes `folders` as the first step of `folders`, every part new, and reads the tree back.
async fn seed(store: &dyn ObjectStore, folders: Vec<Folder>) -> HeldTree {
    let folders: BTreeMap<String, Arc<Folder>> = folders
        .into_iter()
        .map(|folder| (folder.id.as_str().to_owned(), Arc::new(folder)))
        .collect();
    let mut buckets: BTreeMap<u8, Vec<&Folder>> = BTreeMap::new();
    for folder in folders.values() {
        buckets
            .entry(bucket_of(&folder.id))
            .or_default()
            .push(folder);
    }
    let written = buckets
        .iter()
        .map(|(bucket, in_bucket)| {
            (
                *bucket,
                Some(part_bytes(*bucket, in_bucket.iter().copied()).unwrap()),
            )
        })
        .collect();
    let changed = ChangedTree {
        after: None,
        folders: folders.clone(),
        kept: BTreeMap::new(),
        written,
    };
    let content = write_parts(store, &changed, &Condemned::default())
        .await
        .unwrap();
    put(store, &folders_sequence().unwrap(), None, content.holding).await;
    read_tree(store, &Lowercase).await.unwrap()
}

/// Applies `change` to `on` and writes it as the next step by server `seed`.
async fn change(store: &dyn ObjectStore, on: &HeldTree, change: TreeChange) -> HeldTree {
    let changed = apply(on, change, &Lowercase, LEVELS).unwrap();
    let content = write_parts(store, &changed, &Condemned::default())
        .await
        .unwrap();
    let step = crate::sequence::NewStep {
        holding: content.holding,
        record_id: None,
        claim: None,
    };
    let ports = Ports::new(7);
    let written = ports
        .writer(store)
        .write(&folders_sequence().unwrap(), changed.after(), step)
        .await
        .unwrap();
    assert!(matches!(written, WriteOutcome::Written(_)));
    read_tree(store, &Lowercase).await.unwrap()
}

/// Writes the part bytes `parts` as given and a step naming them, without any check.
async fn raw_tree(store: &dyn ObjectStore, parts: Vec<(u8, Vec<u8>)>) {
    let mut named = BTreeMap::new();
    for (bucket, bytes) in parts {
        named.insert(bucket, write_content(store, bytes, 0).await.unwrap());
    }
    let body = tree_body(&named).unwrap();
    put(
        store,
        &folders_sequence().unwrap(),
        None,
        StepHolding::State(body),
    )
    .await;
}

#[tokio::test]
async fn con_49_1_a_folder_renamed_in_a_tree_of_300_writes_one_part_again() {
    let store = FakeStore::default();
    let folders =
        (0..300).map(|index| shared(&format!("f_{index}"), &format!("Folder {index}"), None));
    let tree = seed(&store, folders.collect()).await;
    let renamed = change(
        &store,
        &tree,
        TreeChange::Update(shared("f_7", "Seven", None)),
    )
    .await;
    let bucket = bucket_of(&id("f_7"));
    let differing: Vec<u8> = (0..=255_u8)
        .filter(|bucket| tree.part(*bucket) != renamed.part(*bucket))
        .collect();
    assert_eq!(differing, vec![bucket]);
    assert_eq!(renamed.folder(&id("f_7")).unwrap().name, "Seven");
    assert_eq!(renamed.folders().count(), 300);
}

#[tokio::test]
async fn con_49_3_con_49_5_con_50_4_10000_folders_give_tree_steps_under_64_kb_and_parts_under_1_mb()
{
    let store = FakeStore::default();
    let folders = (0..9_999).map(|index| personal(&format!("f_{index}"), "2026-12-18", 2_000));
    let tree = seed(&store, folders.collect()).await;
    let tree = change(
        &store,
        &tree,
        TreeChange::Create(personal("f_last", "2026-12-18", 2_000)),
    )
    .await;
    assert_eq!(tree.folders().count(), 10_000);
    for name in store.names() {
        let size = store
            .read(&crate::store::ObjectName::new(&name).unwrap(), u64::MAX)
            .await
            .unwrap();
        let crate::store::ReadOutcome::Found(bytes) = size else {
            panic!("{name} is absent");
        };
        let limit = if name.starts_with("folders/") {
            64_000
        } else {
            1_000_000
        };
        assert!(bytes.len() < limit, "{name}: {}", bytes.len());
    }
}

#[test]
fn con_50_4_a_folder_whose_part_would_pass_64_mb_is_refused_with_too_many() {
    let bucket = bucket_of(&id("f_0"));
    let large = |folder: String| Folder {
        id: Identifier::parse(&folder).unwrap(),
        name: "𝔸".repeat(200),
        parent: None,
        kind: FolderKind::Personal {
            owner: FolderOwner {
                issuer: "𝔸".repeat(2_000),
                subject: "𝔸".repeat(255),
            },
            last_used_on: Date::parse("2026-12-18").unwrap(),
        },
        trash: None,
    };
    let mut ids = (0_u64..)
        .map(|index| format!("f_{index}"))
        .filter(|folder| bucket_of(&id(folder)) == bucket);
    let renamed = |folder: String, index: usize| Folder {
        name: format!("{index:05}{}", "𝔸".repeat(190)),
        ..large(folder)
    };
    let overhead = part_bytes(bucket, std::iter::empty()).unwrap().len();
    let each = part_bytes(bucket, [renamed("f_0".to_owned(), 0)].iter())
        .unwrap()
        .len()
        - overhead;
    let count = (64_000_000 - overhead) / (each + 1);
    let mut folders = BTreeMap::new();
    for (index, folder) in ids.by_ref().take(count).enumerate() {
        let folder = renamed(folder, index);
        folders.insert(folder.id.as_str().to_owned(), Arc::new(folder));
    }
    let written = part_bytes(bucket, folders.values().map(Arc::as_ref));
    let size = written.unwrap().len();
    for _ in 0..size.saturating_sub(64_000_000).div_ceil(each) {
        folders.pop_last();
    }
    let on = HeldTree {
        last: None,
        state: None,
        folders,
        parts: BTreeMap::new(),
    };
    let size = part_bytes(bucket, on.folders()).unwrap().len();
    assert!(size > 63_990_000 && size <= 64_000_000, "{size}");
    let last = large(ids.next().unwrap());
    match apply(&on, TreeChange::Create(last), &Lowercase, LEVELS) {
        Ok(_) => panic!("the part passed 64 MB"),
        Err(failure) => assert_eq!(failure.code_text(), "CYX_LIB_TOO_MANY"),
    }
}

#[tokio::test]
async fn con_49_4_two_acts_in_a_personal_folder_on_one_day_and_an_edit_the_next_give_two_steps() {
    let store = FakeStore::default();
    let tree = seed(&store, vec![personal("f_mine", "2026-12-17", 10)]).await;
    let first =
        super::last_used(&tree, &id("f_mine"), &Date::parse("2026-12-18").unwrap()).unwrap();
    let tree = change(&store, &tree, first).await;
    assert!(super::last_used(&tree, &id("f_mine"), &Date::parse("2026-12-18").unwrap()).is_none());
    assert!(super::last_used(&tree, &id("f_mine"), &Date::parse("2026-12-17").unwrap()).is_none());
    let next = super::last_used(&tree, &id("f_mine"), &Date::parse("2026-12-19").unwrap()).unwrap();
    change(&store, &tree, next).await;
    let steps = crate::removal::tests::ports::steps_of(&store, &folders_sequence().unwrap()).await;
    assert_eq!(steps.len(), 3);
    assert!(super::last_used(&tree, &id("f_other"), &Date::parse("2026-12-19").unwrap()).is_none());
}

/// The tree of `f_top`, `f_sales` in it and `f_child` in `f_sales`, held in memory.
fn three_levels() -> HeldTree {
    let folders = [
        shared("f_top", "Top", None),
        shared("f_sales", "Sales", Some("f_top")),
        shared("f_child", "Child", Some("f_sales")),
    ];
    HeldTree {
        last: None,
        state: None,
        folders: folders
            .into_iter()
            .map(|folder| (folder.id.as_str().to_owned(), Arc::new(folder)))
            .collect(),
        parts: BTreeMap::new(),
    }
}

/// The code `change` is refused with on [`three_levels`], with `levels` levels.
fn refused(change: TreeChange, levels: usize) -> String {
    apply(&three_levels(), change, &Lowercase, levels)
        .unwrap_err()
        .code_text()
        .to_owned()
}

/// A shared folder `folder` named `name` under `parent`, created.
fn create(folder: &str, name: &str, parent: Option<&str>) -> TreeChange {
    TreeChange::Create(shared(folder, name, parent))
}

/// The shared folder `folder` named `name` under `parent`, changed.
fn update(folder: &str, name: &str, parent: Option<&str>) -> TreeChange {
    TreeChange::Update(shared(folder, name, parent))
}

#[test]
fn sto_3_13_two_folders_of_one_parent_with_the_same_name_are_refused() {
    let taken = "CYX_LIB_NAME_TAKEN";
    assert_eq!(
        refused(create("f_new", "sales", Some("f_top")), LEVELS),
        taken
    );
    assert_eq!(
        refused(update("f_child", "SALES", Some("f_top")), LEVELS),
        taken
    );
    let on = three_levels();
    assert!(apply(&on, create("f_new", "Sales", None), &Lowercase, LEVELS).is_ok());
    assert!(
        apply(
            &on,
            update("f_sales", "Sales", Some("f_top")),
            &Lowercase,
            LEVELS
        )
        .is_ok()
    );
}

#[test]
fn sto_3_13_a_cycle_is_refused() {
    let cycle = "CYX_LIB_FOLDER_CYCLE";
    assert_eq!(
        refused(update("f_top", "Top", Some("f_child")), LEVELS),
        cycle
    );
    assert_eq!(
        refused(update("f_top", "Top", Some("f_top")), LEVELS),
        cycle
    );
    assert_eq!(
        refused(update("f_sales", "Sales", Some("f_child")), LEVELS),
        cycle
    );
}

#[test]
fn sto_3_13_the_depth_and_a_missing_folder_are_refused() {
    assert_eq!(
        refused(create("f_deep", "Deep", Some("f_child")), 3),
        "CYX_LIB_DEPTH"
    );
    let on = three_levels();
    assert!(
        apply(
            &on,
            create("f_deep", "Deep", Some("f_child")),
            &Lowercase,
            4
        )
        .is_ok()
    );
    let missing = "CYX_LIB_NOT_FOUND";
    assert_eq!(
        refused(update("f_sales", "Sales", Some("f_other")), LEVELS),
        missing
    );
    assert_eq!(refused(update("f_none", "None", None), LEVELS), missing);
    assert_eq!(refused(TreeChange::Delete(id("f_none")), LEVELS), missing);
    assert!(apply(&on, TreeChange::Delete(id("f_child")), &Lowercase, LEVELS).is_ok());
    assert!(apply(&on, TreeChange::Delete(id("f_sales")), &Lowercase, LEVELS).is_err());
    assert!(apply(&on, create("f_top", "Again", None), &Lowercase, LEVELS).is_err());
}

#[tokio::test]
async fn sto_3_13_moving_a_folder_checks_the_depth_of_what_it_holds() {
    let store = FakeStore::default();
    let tree = seed(
        &store,
        vec![
            shared("f_a", "A", None),
            shared("f_b", "B", Some("f_a")),
            shared("f_c", "C", None),
        ],
    )
    .await;
    let moved = apply(
        &tree,
        TreeChange::Update(shared("f_a", "A", Some("f_c"))),
        &Lowercase,
        2,
    );
    assert_eq!(moved.unwrap_err().code_text(), "CYX_LIB_DEPTH");
    let moved = change(
        &store,
        &tree,
        TreeChange::Update(shared("f_a", "A", Some("f_c"))),
    )
    .await;
    assert_eq!(moved.folder(&id("f_a")).unwrap().parent, Some(id("f_c")));
    let deleted = change(&store, &moved, TreeChange::Delete(id("f_b"))).await;
    assert!(deleted.folder(&id("f_b")).is_none());
    assert_eq!(
        deleted.part(bucket_of(&id("f_b"))).is_some(),
        deleted
            .folders()
            .any(|folder| bucket_of(&folder.id) == bucket_of(&id("f_b")))
    );
}

/// The personal folder `folder` named `name`, at the top.
fn personal_named(folder: &str, name: &str) -> Folder {
    Folder {
        name: name.to_owned(),
        ..personal(folder, "2026-12-18", 20)
    }
}

#[tokio::test]
async fn con_50_3_con_50_4_personal_folders_take_part_in_no_name_comparison() {
    let on = three_levels();
    let ana = TreeChange::Create(personal_named("p_ana", "Top"));
    let other_ana = TreeChange::Create(personal_named("p_other", "top"));
    let changed = apply_all(&on, vec![ana, other_ana], &Lowercase, LEVELS).unwrap();
    assert_eq!(changed.folders.len(), 5);
    let store = FakeStore::default();
    let tree = seed(
        &store,
        vec![
            shared("f_ana", "Ana", None),
            personal_named("p_ana", "Ana"),
            personal_named("p_eva", "ana"),
        ],
    )
    .await;
    assert_eq!(tree.folders().count(), 3);
    let taken = apply(&tree, create("f_new", "ANA", None), &Lowercase, LEVELS);
    assert_eq!(taken.unwrap_err().code_text(), "CYX_LIB_NAME_TAKEN");
    let personal = TreeChange::Create(personal_named("p_new", "ANA"));
    assert!(apply(&tree, personal, &Lowercase, LEVELS).is_ok());
}

#[tokio::test]
async fn sto_3_13_several_changes_are_checked_in_order_and_written_as_one_step() {
    let store = FakeStore::default();
    let tree = seed(&store, vec![shared("f_top", "Top", None)]).await;
    let both = vec![
        TreeChange::Create(personal_named("p_ana", "Ana")),
        create("f_inside", "Inside", Some("p_ana")),
    ];
    let changed = apply_all(&tree, both, &Lowercase, LEVELS).unwrap();
    let mut touched: Vec<u8> = vec![bucket_of(&id("p_ana")), bucket_of(&id("f_inside"))];
    touched.dedup();
    touched.sort_unstable();
    assert_eq!(
        changed.written.keys().copied().collect::<Vec<u8>>(),
        touched
    );
    let inside_first = vec![
        create("f_inside", "Inside", Some("p_ana")),
        TreeChange::Create(personal_named("p_ana", "Ana")),
    ];
    let refused = apply_all(&tree, inside_first, &Lowercase, LEVELS);
    assert_eq!(refused.unwrap_err().code_text(), "CYX_LIB_NOT_FOUND");
    assert!(apply_all(&tree, Vec::new(), &Lowercase, LEVELS).is_err());
    let one_wrong = vec![create("f_new", "New", None), create("f_other", "new", None)];
    let taken = apply_all(&tree, one_wrong, &Lowercase, LEVELS);
    assert_eq!(taken.unwrap_err().code_text(), "CYX_LIB_NAME_TAKEN");
}
