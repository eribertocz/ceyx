//! The folder tree and the grants read from storage while a feed cannot be followed (STO-5.17).

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::tree::KeptTree;

use super::super::{FolderView, Freshness, LibraryIndex, StoredAccess, TextNameForm};
use super::{MemoryStore, Ports, done, grants_body, hand, has_code, identifier};

/// A follower whose index is not trusted: what was read from storage, `None` before it was.
struct NotTrusted(Option<FolderView>);

impl Freshness for NotTrusted {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }

    fn stored_access(&self) -> Result<Option<FolderView>, Failure> {
        self.0.clone().map(Some).ok_or_else(Failure::internal)
    }
}

#[tokio::test]
async fn sto_5_17_the_grants_of_storage_decide_and_the_index_stays_as_the_feeds_made_it() {
    let (store, ports, index) = (MemoryStore::default(), Ports::new(), LibraryIndex::new());
    let forms = TextNameForm::new().unwrap();
    ports.folder(&store, "f_sales", "Sales").await;
    let granted = ports
        .state(&store, "grants/f_sales", None, grants_body())
        .await;
    hand(
        &index,
        &store,
        &[done("folders", 1), done("grants/f_sales", 1)],
    )
    .await;
    let sales = identifier("f_sales");
    let mut access = StoredAccess::default();
    let kept = KeptTree::default();
    let view = access.read(&store, &forms, &kept).await.unwrap();
    assert!(view.folder(&sales).is_some());
    assert!(!view.grants(&sales).is_empty());

    // Changes no feed tells of.
    ports.remove(&store, "grants/f_sales", &granted).await;
    ports.folder(&store, "f_finance", "Finance").await;
    ports
        .state(&store, "grants/f_finance", None, grants_body())
        .await;
    let trusted = super::Fresh::default();
    let of_index = index.folder_view(&trusted).unwrap();
    assert!(!of_index.grants(&sales).is_empty());

    let refused = index.folder_view(&NotTrusted(None)).unwrap_err();
    assert_eq!(
        refused,
        Failure::internal(),
        "never the grants of the index"
    );
    let read = NotTrusted(Some(access.read(&store, &forms, &kept).await.unwrap()));
    let view = index.folder_view(&read).unwrap();
    assert!(view.grants(&sales).is_empty());
    let finance = identifier("f_finance");
    assert!(view.folder(&finance).is_some());
    assert!(!view.grants(&finance).is_empty());
    let of_index = index.folder_view(&trusted).unwrap();
    assert!(of_index.folder(&finance).is_none());
}

#[tokio::test]
async fn sto_5_17_damaged_grants_give_no_access_and_a_store_that_fails_gives_no_answer() {
    let (store, ports) = (MemoryStore::default(), Ports::new());
    let forms = TextNameForm::new().unwrap();
    ports.folder(&store, "f_sales", "Sales").await;
    ports.folder(&store, "f_finance", "Finance").await;
    for sequence in ["grants/f_sales", "grants/f_finance"] {
        ports.state(&store, sequence, None, grants_body()).await;
    }
    let mut access = StoredAccess::default();
    let kept = KeptTree::default();
    access.read(&store, &forms, &kept).await.unwrap();
    store.put(
        "grants/f_sales/000000000/000000000002",
        b"{\"damaged\":true}".to_vec(),
    );
    let view = access.read(&store, &forms, &kept).await.unwrap();
    assert!(view.grants(&identifier("f_sales")).is_empty());
    assert!(!view.grants(&identifier("f_finance")).is_empty());
    store.fail(true);
    let failure = access.read(&store, &forms, &kept).await.unwrap_err();
    assert!(has_code(&failure, "CYX_STO_UNAVAILABLE"));
}
