//! Which folders have the same access (ROL-3.3), kept from one search to the next until the tree
//! or the grants change (STO-12.5).

use ceyx_contracts::document::ContractName;
use ceyx_contracts::generated::{read_grants, write_grants};
use ceyx_storage::tree::{Folder, FolderKind};

use super::{Fresh, MemoryStore, Ports, body_of, done, example, grants_body, hand, identifier};
use crate::library::{FolderView, LibraryIndex};

/// A shared folder `id`, in `parent`.
fn folder(id: &str, parent: Option<&str>) -> Folder {
    Folder {
        id: identifier(id),
        name: id.to_owned(),
        parent: parent.map(identifier),
        kind: FolderKind::Shared,
        trash: None,
    }
}

/// The folder whose access `id` has in `view`.
fn giver<'a>(view: &'a FolderView, id: &str) -> Option<&'a str> {
    let (position, giver) = view.access_giver(&identifier(id))?;
    assert!(position < view.access_givers());
    Some(giver.as_str())
}

/// The folders of `index` now.
fn view(index: &LibraryIndex) -> FolderView {
    index.folder_view(&Fresh::default()).unwrap()
}

#[tokio::test]
async fn rol_3_3_a_folder_has_the_access_of_the_nearest_one_that_has_grants_or_is_at_the_top() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    assert_eq!(giver(&view(&index), "f_deep"), None);
    ports.folders_of_every_kind(&store).await;
    for (id, parent) in [
        ("f_mid", "f_sales"),
        ("f_deep", "f_mid"),
        ("f_a_deeper", "f_deep"),
        ("f_own", "f_personal"),
    ] {
        ports.create_folder(&store, folder(id, Some(parent))).await;
    }
    hand(&index, &store, &[done("folders", 7)]).await;
    let at_first = view(&index);
    for (id, expected) in [
        ("f_sales", "f_sales"),
        ("f_mid", "f_sales"),
        ("f_a_deeper", "f_sales"),
        ("f_own", "f_personal"),
        ("f_old", "f_old"),
    ] {
        assert_eq!(giver(&at_first, id), Some(expected), "{id}");
    }
    assert_eq!(giver(&at_first, "f_other"), None);
    assert_eq!(at_first.access_givers(), 3);

    let granted = ports
        .state(&store, "grants/f_mid", None, grants_body())
        .await;
    hand(&index, &store, &[done("grants/f_mid", 1)]).await;
    let with_grants = view(&index);
    assert_eq!(giver(&with_grants, "f_a_deeper"), Some("f_mid"));
    assert_eq!(giver(&with_grants, "f_mid"), Some("f_mid"));
    assert_eq!(with_grants.access_givers(), 4);
    // A view taken before stays as it was.
    assert_eq!(giver(&at_first, "f_a_deeper"), Some("f_sales"));

    let mut none = read_grants(&example(ContractName::Grants, "two_groups.json")).unwrap();
    none.grants.clear();
    let none = body_of("ceyx.grants", write_grants(&none));
    ports
        .state(&store, "grants/f_mid", Some(&granted), none)
        .await;
    hand(&index, &store, &[done("grants/f_mid", 2)]).await;
    assert_eq!(giver(&view(&index), "f_a_deeper"), Some("f_sales"));

    ports
        .create_folder(&store, folder("f_new", Some("f_a_deeper")))
        .await;
    hand(&index, &store, &[done("folders", 8)]).await;
    assert_eq!(giver(&view(&index), "f_new"), Some("f_sales"));
}

#[tokio::test]
async fn sto_12_22_the_count_holds_which_folders_have_the_same_access() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    ports.folders_of_every_kind(&store).await;
    hand(&index, &store, &[done("folders", 3)]).await;
    let before = index.memory_bytes().unwrap();
    assert_eq!(view(&index).access_givers(), 3);
    assert!(index.memory_bytes().unwrap() > before);
}
