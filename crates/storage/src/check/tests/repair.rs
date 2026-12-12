//! The repair of a store (STO-11.1, STO-11.14), cases 7 to 10 of the issue.

use ceyx_contracts::error::{ErrorCode, RetryAfterErrorCode};

use super::memory_store::MemoryStore;
use super::{
    Ports, alter, checked, content, content_object, listed, new_store, repaired, sign_of_life,
    step_object, write_draft,
};
use crate::sequence::ContentName;

/// The draft with a gap of the tests.
const GAPPED: &str = "drafts/d_gap";

/// The draft without its snapshot of the tests.
const UNNAMED: &str = "drafts/d_lost";

/// The store of storage test case 29: a draft of 5 steps without step 3, a draft of 4 steps
/// whose step 2 names an absent snapshot, and a content object with one byte changed. Answers
/// the damaged content.
async fn case_29(store: &MemoryStore, ports: &Ports) -> ContentName {
    let first = content(store, "first version").await;
    let lost = content(store, "version before 2").await;
    let damaged = content(store, "a damaged one").await;
    write_draft(store, ports, GAPPED, 5, &[]).await;
    write_draft(store, ports, UNNAMED, 4, &[(1, first), (2, lost)]).await;
    store.remove(&step_object(GAPPED, 3));
    store.remove(&content_object(&lost));
    alter(store, &content_object(&damaged), 1);
    damaged
}

#[tokio::test]
async fn sto_11_14_a_server_alive_30_seconds_ago_refuses_the_repair() {
    let store = new_store();
    let ports = Ports::new(1);
    case_29(&store, &ports).await;
    sign_of_life(&store, &ports).await;
    let report = checked(&store).await;
    ports.wait(30);
    store.take_writes();
    let (failure, object) = repaired(&store, &report, &ports).await.unwrap_err();
    assert_eq!(failure.code_text(), ErrorCode::STO_STORE_IN_USE.as_str());
    assert_eq!(object, None);
    assert_eq!(store.take_writes(), (0, Vec::new()));
}

#[tokio::test]
async fn sto_11_14_with_no_server_alive_the_listed_objects_are_deleted_in_order() {
    let store = new_store();
    let ports = Ports::new(1);
    let damaged = case_29(&store, &ports).await;
    sign_of_life(&store, &ports).await;
    let report = checked(&store).await;
    ports.wait(91);
    store.take_writes();
    repaired(&store, &report, &ports).await.unwrap();
    let (_, deletes) = store.take_writes();
    let mut expected: Vec<String> = vec![
        step_object(GAPPED, 4),
        step_object(GAPPED, 5),
        step_object(UNNAMED, 2),
        step_object(UNNAMED, 3),
        step_object(UNNAMED, 4),
    ];
    expected.push(content_object(&damaged));
    assert_eq!(deletes, expected);
    assert!(checked(&store).await.is_clean());
}

#[tokio::test]
async fn sto_11_14_a_damaged_content_a_kept_step_names_is_never_deleted() {
    let store = new_store();
    let ports = Ports::new(1);
    let damaged = content(&store, "a damaged one").await;
    alter(&store, &content_object(&damaged), 1);
    let report = checked(&store).await;
    assert_eq!(listed(&report).0, vec![content_object(&damaged)]);
    write_draft(&store, &ports, UNNAMED, 1, &[(1, damaged)]).await;
    store.take_writes();
    repaired(&store, &report, &ports).await.unwrap();
    assert_eq!(store.take_writes(), (0, Vec::new()));
    assert!(store.names().contains(&content_object(&damaged)));
}

#[tokio::test]
async fn sto_11_14_adm_7_9_a_failed_delete_stops_the_repair_and_names_its_object() {
    let store = new_store();
    let ports = Ports::new(1);
    case_29(&store, &ports).await;
    let report = checked(&store).await;
    store.take_writes();
    store.fail_delete(2);
    let (failure, object) = repaired(&store, &report, &ports).await.unwrap_err();
    assert_eq!(
        failure.code_text(),
        RetryAfterErrorCode::STO_UNAVAILABLE.as_str()
    );
    assert_eq!(
        object.map(|name| name.as_str().to_owned()),
        Some(step_object(GAPPED, 5))
    );
    let (_, deletes) = store.take_writes();
    assert_eq!(deletes, vec![step_object(GAPPED, 4)]);
    assert!(store.names().contains(&step_object(GAPPED, 5)));
    assert!(store.names().contains(&step_object(UNNAMED, 2)));
}
