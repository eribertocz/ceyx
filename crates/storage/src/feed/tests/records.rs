//! The records and the readers of a feed step and a registry step (STO-5.15, CON-39, CON-40).

use std::path::{Path, PathBuf};

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, Node,
    canonical_bytes, read_document, read_json_object,
};
use ceyx_contracts::generated::{StepBody, Uuid};
use ceyx_text::normalization::is_nfc;

use super::{
    OTHER_SERVER, Ports, TestStore, assert_identifiers_only, body_bytes, body_of, change, code,
    example_records, feed_of, large_alive, put_first, sequence, start, steps_of, version,
};
use crate::feed::body::registration_body;
use crate::feed::{FeedRecord, Notice, read_feed_step, read_registry_step};
use crate::sequence::{NewStep, StepHolding, StepPlace, WriteOutcome};
use crate::store::corrupt;

/// The limits of a step (CON-37.6).
fn step_limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(5_000_000).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    }
}

/// The folder of the published files of `ceyx.feed_records` under `contracts/<kind>`.
fn published(kind: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(kind)
        .join("ceyx.feed_records")
}

/// The canonical bytes of the published example `name` of `ceyx.feed_records`.
fn example_bytes(name: &str) -> Vec<u8> {
    let bytes = std::fs::read(published("examples").join(name)).unwrap();
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        &bytes,
        ContractName::FeedRecords,
        &versions,
        step_limits(),
        &is_nfc,
    )
    .unwrap();
    canonical_bytes(read.tree())
}

/// The body that holds `tree` as it is, with the envelope it names.
fn raw_body(tree: Node) -> StepBody {
    let Node::Object(fields) = &tree else {
        panic!("not an object");
    };
    let text = |name: &str| {
        fields
            .iter()
            .find_map(|(field, node)| match node {
                Node::Text(text) if field == name => Some(text.clone()),
                _ => None,
            })
            .unwrap()
    };
    StepBody {
        contract: text("contract"),
        contract_version: text("contract_version"),
        as_read: tree,
    }
}

#[tokio::test]
async fn con_39_2_every_form_is_written_and_read_back_and_the_example_is_the_same_bytes() {
    let store = TestStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    let report = writer.write(example_records()).await;
    assert_eq!((report.written, report.failure), (7, None));
    let feed = feed_of(writer.identity());
    let steps = steps_of(&store.inner, &feed).await;
    assert_eq!(read_feed_step(&steps[0]).unwrap(), example_records());
    assert_eq!(
        body_bytes(&steps[0]),
        example_bytes("a_publish_and_notices.json")
    );
    writer.leave().await.unwrap();
    let steps = steps_of(&store.inner, &feed).await;
    assert_eq!(body_bytes(&steps[1]), example_bytes("leaving.json"));
    let other = sequence("feeds/01938f2a-0000-7000-8000-000000000066");
    let closed = put_first(&store.inner, &other, body_of(&[FeedRecord::Closed])).await;
    assert_eq!(read_feed_step(&closed).unwrap(), [FeedRecord::Closed]);
    assert_eq!(
        body_bytes(&closed),
        example_bytes("closed_by_another_server.json")
    );
}

#[tokio::test]
async fn sto_5_15_every_record_holds_identifiers_and_numbers_only() {
    let store = TestStore::default();
    let ports = Ports::new(2);
    let mut writer = start(&store, &ports).await;
    let mut records = example_records();
    records.push(large_alive());
    writer.write(records).await;
    writer.leave().await.unwrap();
    let other = sequence("feeds/01938f2a-0000-7000-8000-000000000066");
    put_first(&store.inner, &other, body_of(&[FeedRecord::Closed])).await;
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn con_39_3_each_file_of_the_test_kit_as_the_body_of_a_step_is_corrupt() {
    let store = TestStore::default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(published("test-kit"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "expected.json"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 10);
    for (index, path) in files.iter().enumerate() {
        let tree = read_json_object(&std::fs::read(path).unwrap(), step_limits()).unwrap();
        let feed = sequence(&format!("feeds/01938f2a-0000-7000-8000-{index:012}"));
        let step = put_first(&store.inner, &feed, raw_body(tree)).await;
        let failure = read_feed_step(&step).unwrap_err();
        assert_eq!(code(&failure), code(&corrupt()), "{}", path.display());
    }
}

#[tokio::test]
async fn con_39_3_a_feed_step_that_is_not_a_change_or_of_another_contract_is_corrupt() {
    let store = TestStore::default();
    let ports = Ports::new(3);
    let feed = sequence("feeds/01938f2a-0000-7000-8000-000000000055");
    let writer = ports.other(&store.inner, OTHER_SERVER);
    let state = NewStep {
        holding: StepHolding::State(body_of(&[FeedRecord::Closed])),
        record_id: None,
        claim: None,
    };
    let void = NewStep {
        holding: StepHolding::Void(StepPlace {
            sequence: feed.clone(),
            number: super::number(1),
        }),
        record_id: None,
        claim: None,
    };
    let server = Uuid::parse(OTHER_SERVER).unwrap();
    let registration = change(registration_body(&server, &version("0.1.0")).unwrap());
    let mut last = None;
    for step in [state, void, registration] {
        let WriteOutcome::Written(written) =
            writer.write(&feed, last.as_ref(), step).await.unwrap()
        else {
            panic!("taken");
        };
        assert_eq!(
            code(&read_feed_step(&written).unwrap_err()),
            code(&corrupt())
        );
        last = Some(written);
    }
}

#[tokio::test]
async fn con_40_1_a_registry_step_whose_body_names_another_server_is_corrupt() {
    let store = TestStore::default();
    let named = Uuid::parse("01938f2a-0000-7000-8000-000000000044").unwrap();
    let registry = sequence("registry");
    let step = put_first(
        &store.inner,
        &registry,
        registration_body(&named, &version("0.1.0")).unwrap(),
    )
    .await;
    assert_eq!(
        code(&read_registry_step(&step).unwrap_err()),
        code(&corrupt())
    );
}

#[tokio::test]
async fn con_40_1_a_registry_step_of_another_contract_or_not_a_change_is_corrupt() {
    let store = TestStore::default();
    let ports = Ports::new(4);
    let registry = sequence("registry");
    let writer = ports.other(&store.inner, OTHER_SERVER);
    let server = Uuid::parse(OTHER_SERVER).unwrap();
    let state = NewStep {
        holding: StepHolding::State(registration_body(&server, &version("0.1.0")).unwrap()),
        record_id: None,
        claim: None,
    };
    let mut last = None;
    for step in [change(body_of(&[FeedRecord::Closed])), state] {
        let WriteOutcome::Written(written) =
            writer.write(&registry, last.as_ref(), step).await.unwrap()
        else {
            panic!("taken");
        };
        assert_eq!(
            code(&read_registry_step(&written).unwrap_err()),
            code(&corrupt())
        );
        last = Some(written);
    }
    let own = change(registration_body(&server, &version("0.1.0")).unwrap());
    let WriteOutcome::Written(written) = writer.write(&registry, last.as_ref(), own).await.unwrap()
    else {
        panic!("taken");
    };
    assert_eq!(read_registry_step(&written).unwrap(), server);
}

/// The sequence of a session, as a `session_step` notice names it.
const SESSION_SEQUENCE: &str = "sessions/0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0b40";

/// A feed body holding the one record `record`, written as JSON.
fn one_record_body(record: &str) -> StepBody {
    let text = format!(
        r#"{{"contract":"ceyx.feed_records","contract_version":"1.0.0","records":[{record}]}}"#
    );
    raw_body(read_json_object(text.as_bytes(), step_limits()).unwrap())
}

#[tokio::test]
async fn con_39_2_a_session_step_notice_is_written_and_read_back() {
    let store = TestStore::default();
    let ports = Ports::new(5);
    let mut writer = start(&store, &ports).await;
    let notices = vec![
        FeedRecord::Notice(Notice::SessionStep {
            sequence: sequence(SESSION_SEQUENCE),
            number: super::number(2),
        }),
        FeedRecord::Notice(Notice::SessionStep {
            sequence: sequence(SESSION_SEQUENCE),
            number: super::number(3),
        }),
    ];
    let report = writer.write(notices.clone()).await;
    assert_eq!((report.written, report.failure), (2, None));
    let steps = steps_of(&store.inner, &feed_of(writer.identity())).await;
    assert_eq!(read_feed_step(&steps[0]).unwrap(), notices);
    let expected = one_record_body(&format!(
        r#"{{"kind":"notice","topic":"session_step","sequence":"{SESSION_SEQUENCE}","number":2}},{{"kind":"notice","topic":"session_step","sequence":"{SESSION_SEQUENCE}","number":3}}"#
    ));
    assert_eq!(body_bytes(&steps[0]), canonical_bytes(&expected.as_read));
    assert_identifiers_only(&store.inner).await;
}

#[tokio::test]
async fn con_39_2_a_session_step_notice_without_number_or_with_session_is_corrupt() {
    let store = TestStore::default();
    let records = [
        format!(r#"{{"kind":"notice","topic":"session_step","sequence":"{SESSION_SEQUENCE}"}}"#),
        format!(
            r#"{{"kind":"notice","topic":"session_step","sequence":"{SESSION_SEQUENCE}","number":2,"session":"sha256:{}"}}"#,
            "4".repeat(64)
        ),
    ];
    for (index, record) in records.iter().enumerate() {
        let feed = sequence(&format!(
            "feeds/01938f2a-0000-7000-8000-{:012}",
            100 + index
        ));
        let step = put_first(&store.inner, &feed, one_record_body(record)).await;
        let failure = read_feed_step(&step).unwrap_err();
        assert_eq!(code(&failure), code(&corrupt()), "{record}");
    }
}
