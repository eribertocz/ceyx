//! A folder sent to the trash bin with every folder under it and recovered as one (CON-50.3,
//! CON-66.1, CON-66.3).

use ceyx_contracts::generated::Instant;

use super::{LEVELS, Lowercase, id, seed, shared};
use crate::removal::tests::Condemned;
use crate::removal::tests::ports::put;
use crate::sequence::tests::fake_store::FakeStore;
use crate::store::ObjectStore;
use crate::tree::change::{TreeChange, apply, apply_all, write_parts};
use crate::tree::folder::{Folder, FolderTrash};
use crate::tree::held::HeldTree;
use crate::tree::read::{folders_sequence, read_tree};
use crate::tree::trash::{RecoveredInto, TrashTime, recover_changes, trash_changes};

/// The trash time of the tests.
fn time() -> TrashTime {
    TrashTime {
        since: Instant::parse("2026-12-20T10:00:00Z").unwrap(),
        until: Instant::parse("2027-01-19T10:00:00Z").unwrap(),
        by: crate::tree::FolderOwner {
            issuer: "https://id.example.test".to_owned(),
            subject: "ada".to_owned(),
        },
    }
}

/// Applies `changes` to `on` and writes them as the next step.
async fn write_all(store: &dyn ObjectStore, on: &HeldTree, changes: Vec<TreeChange>) -> HeldTree {
    let tree = apply_all(on, changes, &Lowercase, LEVELS).unwrap();
    let content = write_parts(store, &tree, &Condemned::default())
        .await
        .unwrap();
    put(
        store,
        &folders_sequence().unwrap(),
        tree.after(),
        content.holding,
    )
    .await;
    read_tree(store, &Lowercase).await.unwrap()
}

/// A company tree: `f_company` holds `f_sales`, which holds `f_east`.
async fn company(store: &dyn ObjectStore) -> HeldTree {
    seed(
        store,
        vec![
            shared("f_company", "Company", None),
            shared("f_sales", "Sales", Some("f_company")),
            shared("f_east", "East", Some("f_sales")),
        ],
    )
    .await
}

#[tokio::test]
async fn con_66_1_a_folder_goes_to_the_trash_bin_with_the_folders_under_it_in_one_step() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let changes = trash_changes(&on, &id("f_sales"), &time()).unwrap();
    let after = write_all(&store, &on, changes).await;
    let sales = after.folder(&id("f_sales")).unwrap();
    assert_eq!(sales.parent, None);
    assert_eq!(
        sales.trash,
        Some(FolderTrash {
            since: time().since,
            until: time().until,
            from: Some(id("f_company")),
            with: None,
            by: time().by,
        })
    );
    let east = after.folder(&id("f_east")).unwrap();
    assert_eq!(east.parent, None);
    let trash = east.trash.as_ref().unwrap();
    assert_eq!(trash.from, Some(id("f_sales")));
    assert_eq!(trash.with, Some(id("f_sales")));
    assert!(after.folder(&id("f_company")).unwrap().trash.is_none());
}

#[tokio::test]
async fn con_50_3_a_folder_in_the_trash_bin_holds_no_name_and_takes_no_folder() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_sales"), &time()).unwrap(),
    )
    .await;
    let again = apply(
        &on,
        TreeChange::Create(shared("f_sales_2", "SALES", Some("f_company"))),
        &Lowercase,
        LEVELS,
    );
    assert!(again.is_ok());
    let at_top = apply(
        &on,
        TreeChange::Create(shared("f_top", "sales", None)),
        &Lowercase,
        LEVELS,
    );
    assert!(at_top.is_ok());
    let inside = apply(
        &on,
        TreeChange::Create(shared("f_inside", "Inside", Some("f_sales"))),
        &Lowercase,
        LEVELS,
    )
    .unwrap_err();
    assert_eq!(inside.code_text(), "CYX_LIB_NOT_FOUND");
    let written = write_all(
        &store,
        &on,
        vec![TreeChange::Create(shared(
            "f_sales_2",
            "Sales",
            Some("f_company"),
        ))],
    )
    .await;
    assert!(written.folder(&id("f_sales")).unwrap().in_trash());
}

#[tokio::test]
async fn con_66_3_a_folder_recovered_returns_with_every_folder_sent_with_it() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_sales"), &time()).unwrap(),
    )
    .await;
    let changes = recover_changes(&on, &id("f_sales"), &RecoveredInto::Before).unwrap();
    let after = write_all(&store, &on, changes).await;
    assert_eq!(
        *after.folder(&id("f_sales")).unwrap(),
        shared("f_sales", "Sales", Some("f_company"))
    );
    assert_eq!(
        *after.folder(&id("f_east")).unwrap(),
        shared("f_east", "East", Some("f_sales"))
    );
}

#[tokio::test]
async fn con_66_3_a_folder_whose_former_parent_is_in_the_trash_bin_returns_at_the_top() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_sales"), &time()).unwrap(),
    )
    .await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_company"), &time()).unwrap(),
    )
    .await;
    let changes = recover_changes(&on, &id("f_sales"), &RecoveredInto::Before).unwrap();
    let after = write_all(&store, &on, changes).await;
    assert_eq!(
        *after.folder(&id("f_sales")).unwrap(),
        shared("f_sales", "Sales", None)
    );
    assert_eq!(
        *after.folder(&id("f_east")).unwrap(),
        shared("f_east", "East", Some("f_sales"))
    );
}

#[tokio::test]
async fn con_66_3_a_sibling_that_took_the_name_meanwhile_recovers_nothing() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_sales"), &time()).unwrap(),
    )
    .await;
    let on = write_all(
        &store,
        &on,
        vec![TreeChange::Create(shared(
            "f_new",
            "sales",
            Some("f_company"),
        ))],
    )
    .await;
    let changes = recover_changes(&on, &id("f_sales"), &RecoveredInto::Before).unwrap();
    let refused = apply_all(&on, changes, &Lowercase, LEVELS).unwrap_err();
    assert_eq!(refused.code_text(), "CYX_LIB_NAME_TAKEN");
}

#[tokio::test]
async fn con_66_2_a_folder_sent_with_another_is_not_recovered_alone() {
    let store = FakeStore::default();
    let on = company(&store).await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("f_sales"), &time()).unwrap(),
    )
    .await;
    let alone = recover_changes(&on, &id("f_east"), &RecoveredInto::Before).unwrap_err();
    assert_eq!(alone.code_text(), "CYX_LIB_NOT_FOUND");
    let twice = trash_changes(&on, &id("f_sales"), &time()).unwrap_err();
    assert_eq!(twice.code_text(), "CYX_LIB_NOT_FOUND");
}

#[tokio::test]
async fn rol_10_6_a_folder_recovered_into_another_comes_back_as_a_shared_folder() {
    let store = FakeStore::default();
    let on = seed(
        &store,
        vec![
            super::personal("p_old", "2026-12-01", 5),
            shared("f_inner", "Inner", Some("p_old")),
            super::personal("p_admin", "2026-12-01", 6),
        ],
    )
    .await;
    let on = write_all(
        &store,
        &on,
        trash_changes(&on, &id("p_old"), &time()).unwrap(),
    )
    .await;
    let into = RecoveredInto::Folder(id("p_admin"));
    let after = write_all(
        &store,
        &on,
        recover_changes(&on, &id("p_old"), &into).unwrap(),
    )
    .await;
    let recovered: &Folder = after.folder(&id("p_old")).unwrap();
    assert_eq!(recovered.parent, Some(id("p_admin")));
    assert_eq!(recovered.kind, crate::tree::FolderKind::Shared);
    assert_eq!(
        after.folder(&id("f_inner")).unwrap().parent,
        Some(id("p_old"))
    );
}

#[tokio::test]
async fn rol_10_6_the_personal_folder_of_a_forgotten_owner_goes_to_the_trash_bin_as_one_act() {
    use crate::person::{ForgottenFolder, trash_personal_folder};
    use crate::removal::tests::ports::{Ports, Witness};
    use crate::tree::FolderOwner;

    let store = FakeStore::default();
    let on = seed(
        &store,
        vec![
            super::personal("p_old", "2026-12-01", 5),
            shared("f_inner", "Inner", Some("p_old")),
        ],
    )
    .await;
    let ports = Ports::new(4);
    let witness = Witness::new(&ports.clock, 0);
    let condemned = Condemned::default();
    let folder = ForgottenFolder {
        forms: &Lowercase,
        condemned: &condemned,
        levels: LEVELS,
        time: &time(),
    };
    let owner = FolderOwner {
        issuer: "i".repeat(5),
        subject: "subject".to_owned(),
    };
    let sent = trash_personal_folder(&ports.writer(&store), &owner, folder, &witness)
        .await
        .unwrap();
    assert_eq!(sent, Some(id("p_old")));
    let after = read_tree(&store, &Lowercase).await.unwrap();
    assert_eq!(
        after.last().unwrap().number().get(),
        on.last().unwrap().number().get() + 1
    );
    assert!(after.folder(&id("p_old")).unwrap().in_trash());
    let inner = after.folder(&id("f_inner")).unwrap().trash.clone().unwrap();
    assert_eq!(inner.with, Some(id("p_old")));
    assert_eq!(witness.asked().len(), 2);
    let none = trash_personal_folder(&ports.writer(&store), &owner, folder, &witness)
        .await
        .unwrap();
    assert_eq!(none, None);
}
