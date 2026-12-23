//! The tests of the days of the log (STO-7.4, STO-8.2 to STO-8.5, CON-15.5, CON-15.11,
//! CON-15.12, CON-57, CON-58), on a store in memory with manual clocks and scripted randomness.

mod closing;
mod joining;
mod removing;

use std::sync::{Arc, Mutex};

use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::generated::{ActivityRecordDocument, StepBody, Uuid};
use ceyx_crypto::{JsonWebKeySet, SigningKey, public_key_set};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, NewStep, SequenceName, StepHolding, StepWriter, end_of};
use ceyx_storage::store::ObjectStore;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use crate::chain::tests::Ports;

/// The Ed25519 key of RFC 8037, appendix A.1, as PKCS #8.
const ED25519_PKCS8: &str = "302e020100300506032b6570042204209d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The feed identity of the second test server.
pub(crate) const OTHER_SERVER: &str = "01938f2a-0000-7000-8000-000000000002";

/// The signing key of the tests.
pub(crate) fn key() -> SigningKey {
    let bytes: Vec<u8> = (0..ED25519_PKCS8.len())
        .step_by(2)
        .map(|place| u8::from_str_radix(&ED25519_PKCS8[place..place + 2], 16).unwrap())
        .collect();
    SigningKey::from_pkcs8(&bytes).unwrap()
}

/// The published key set of [`key`].
pub(crate) fn keys() -> JsonWebKeySet {
    JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key()]))).unwrap()
}

/// The step writer of the server `server` with the ports `ports`.
pub(crate) fn steps_of<'a>(
    ports: &'a Ports,
    store: &'a dyn ObjectStore,
    server: &str,
) -> StepWriter<'a> {
    StepWriter {
        server: Uuid::parse(server).unwrap(),
        ..ports.steps(store)
    }
}

/// A list of condemned content that holds nothing.
pub(crate) struct NothingCondemned;

impl CondemnedContent for NothingCondemned {
    fn is_condemned(&self, _: &ContentName) -> Result<bool, ceyx_contracts::error::Failure> {
        Ok(false)
    }
}

/// Writes in `sequence` the next step, naming `record_id`: the item step of an act.
pub(crate) async fn item_step(
    store: &dyn ObjectStore,
    ports: &Ports,
    sequence: &str,
    record_id: &str,
) {
    named_step(store, ports, sequence, "", record_id).await;
}

/// Writes in `sequence` the next step, whose body holds `name`, naming `record_id`.
pub(crate) async fn named_step(
    store: &dyn ObjectStore,
    ports: &Ports,
    sequence: &str,
    name: &str,
    record_id: &str,
) {
    let holding = StepHolding::State(body_holding(name));
    next_step(store, ports, sequence, holding, Some(record_id)).await;
}

/// The body of an item step that holds `name`, as it is read back.
pub(crate) fn body_holding(name: &str) -> StepBody {
    StepBody {
        contract: "ceyx.folder_tree".to_owned(),
        contract_version: "1.0.0".to_owned(),
        as_read: Node::Object(
            [
                ("contract", "ceyx.folder_tree"),
                ("contract_version", "1.0.0"),
                ("name", name),
            ]
            .map(|(field, text)| (field.to_owned(), Node::Text(text.to_owned())))
            .to_vec(),
        ),
    }
}

/// Writes `holding` as the next step of `sequence`, naming `record_id`.
pub(crate) async fn next_step(
    store: &dyn ObjectStore,
    ports: &Ports,
    sequence: &str,
    holding: StepHolding,
    record_id: Option<&str>,
) {
    let sequence = SequenceName::new(sequence).unwrap();
    let last = end_of(store, &sequence).await.unwrap();
    let step = NewStep {
        holding,
        record_id: record_id.map(str::to_owned),
        claim: None,
    };
    ports
        .steps(store)
        .write(&sequence, last.as_ref(), step)
        .await
        .unwrap();
}

/// The `record_id` of `record` as a step names it.
pub(crate) fn id_of(record: &ActivityRecordDocument) -> String {
    record.record_id.as_str().to_owned()
}

/// The events written, each its fields as texts.
pub(crate) type Events = Arc<Mutex<Vec<Vec<(String, String)>>>>;

/// A subscriber that keeps every event.
pub(crate) struct Collector(pub(crate) Events);

/// Reads the fields of one event as texts.
struct Fields<'a>(&'a mut Vec<(String, String)>);

impl Visit for Fields<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }
}

impl Subscriber for Collector {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Vec::new();
        event.record(&mut Fields(&mut fields));
        self.0.lock().unwrap().push(fields);
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}
