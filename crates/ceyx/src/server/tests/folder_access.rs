//! The folders whose access an act can change (CON-14.13): with 10 000 folders, the size of
//! STO-5.7, an act works out the access of those alone.

use std::collections::BTreeMap;

use ceyx_contracts::document::{
    DocumentLimits, Identifier, MaxDepth, MaxDocumentBytes, read_open_json_object,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepBody;
use ceyx_index::library::{FolderView, Freshness, LibraryIndex};
use ceyx_storage::sequence::{
    NewStep, SequenceName, Step, StepHolding, WriteOutcome, write_content,
};
use ceyx_storage::store::ObjectStore;
use ceyx_storage::tree::bucket_of;

use super::folder;
use super::library::{Running, block_on, server};
use crate::server::folder_access::{Change, folders_to_place};

/// The folders: 10 at the top, and 10 in each folder until all are made.
const FOLDERS: usize = 10_000;

/// An index that is never behind.
struct Current;

impl Freshness for Current {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// The `id` of the folder `number`.
fn id(number: usize) -> Identifier {
    Identifier::parse(&format!("f_{number:05}")).unwrap()
}

/// The folder that holds the folder `number`, none at the top.
const fn holder(number: usize) -> Option<usize> {
    if number < 10 {
        None
    } else {
        Some((number - 10) / 10)
    }
}

/// How many folders are `number` and those under it.
fn size_under(number: usize) -> usize {
    let first = number * 10 + 10;
    1 + (first..first + 10)
        .filter(|child| *child < FOLDERS)
        .map(size_under)
        .sum::<usize>()
}

/// Writes in `store` the parts of the tree whose folders have the names and parents `folders`
/// (CON-50), and answers the body that names them (CON-49): one act for each of 10 000 folders
/// would take the test too long.
async fn tree_of(store: &dyn ObjectStore, folders: &[(String, Option<usize>)]) -> StepBody {
    let mut parts: BTreeMap<u8, Vec<String>> = BTreeMap::new();
    for (number, (name, parent)) in folders.iter().enumerate() {
        let parent = parent.map_or_else(String::new, |parent| {
            format!(",\"parent\":\"{}\"", id(parent).as_str())
        });
        let id = id(number);
        parts.entry(bucket_of(&id)).or_default().push(format!(
            "{{\"id\":\"{}\",\"kind\":\"shared\",\"name\":\"{name}\"{parent}}}",
            id.as_str()
        ));
    }
    let mut named = Vec::new();
    for (bucket, folders) in parts {
        let part = format!(
            "{{\"bucket\":{bucket},\"contract\":\"ceyx.folder_tree_part\",\
             \"contract_version\":\"1.0.0\",\"folders\":[{}]}}",
            folders.join(",")
        );
        let content = write_content(store, part.into_bytes(), 0).await.unwrap();
        let object = content.object_name().unwrap();
        let digits = object.as_str().split('/').nth(1).unwrap().to_owned();
        named.push(format!(
            "{{\"bucket\":{bucket},\"content\":{{\"generation\":0,\"sha256\":\"{digits}\"}}}}"
        ));
    }
    let tree = format!(
        "{{\"contract\":\"ceyx.folder_tree\",\"contract_version\":\"1.0.0\",\"parts\":[{}]}}",
        named.join(",")
    );
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1_000_000).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    StepBody {
        contract: "ceyx.folder_tree".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: read_open_json_object(tree.as_bytes(), limits).unwrap(),
    }
}

/// The step of the tree of `folders` in the store of `server`, after `last`, and the view the
/// index gives of it.
async fn view_of(
    server: &Running,
    folders: &[(String, Option<usize>)],
    last: Option<&Step>,
) -> (Step, FolderView) {
    let shared = server.shared;
    let step = NewStep {
        holding: StepHolding::State(tree_of(shared.store, folders).await),
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new("folders").unwrap();
    let written = shared.library.writer.write(&sequence, last, step).await;
    let WriteOutcome::Written(step) = written.unwrap() else {
        panic!("the step was taken");
    };
    let index = LibraryIndex::new();
    let forms = &shared.library.forms;
    index.rebuild(shared.store, forms).await.unwrap();
    (step, index.folder_view(&Current).unwrap())
}

#[test]
fn con_14_13_sto_5_7_an_act_places_only_the_folders_whose_access_it_can_change() {
    let (server, _) = server(&folder("folder-access"), "", false);
    block_on(async {
        let mut folders: Vec<(String, Option<usize>)> = (0..FOLDERS)
            .map(|number| (format!("Folder {number}"), holder(number)))
            .collect();
        let (first, before) = view_of(&server, &folders, None).await;
        assert_eq!(before.folders().count(), FOLDERS);
        assert_eq!(folders_to_place(&before, &before, Change::Entry).len(), 0);
        for number in [0, 150, 9_999] {
            let placed = folders_to_place(&before, &before, Change::Grants(&id(number)));
            assert_eq!(placed.len(), size_under(number), "the grants of {number}");
        }
        folders[150].1 = Some(3);
        folders[7].0 = "Another".to_owned();
        let (_, after) = view_of(&server, &folders, Some(&first)).await;
        let placed = folders_to_place(&before, &after, Change::Tree);
        assert_eq!(
            placed.len(),
            size_under(150),
            "a new name changes no access"
        );
        assert!(placed.contains(&id(150)) && !placed.contains(&id(3)));
    });
}
