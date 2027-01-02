//! The tests of the recorder (STO-8.1, CON-15.1 to CON-15.4, CON-15.7 to CON-15.9, CON-15.14,
//! CON-15.16, CON-15.17), on a store in memory with a manual clock and scripted randomness.

mod acts;
mod counted;
mod dropped;
mod receipts;
mod refusals;

use ceyx_contracts::generated::{
    ActivityRecordActedOnKind, ActivityRecordDocument, ActivityRecordPersonIdentity, Uuid,
};
use ceyx_storage::store::ObjectStore;
use ceyx_telemetry::Metrics;

use crate::chain::tests::{Ports, groups_of};
use crate::record::{Act, ActedOn, Actor, Change, Door, RecordedAct, Recorder};

/// The person of the tests.
pub(crate) fn person(number: usize) -> ActivityRecordPersonIdentity {
    ActivityRecordPersonIdentity {
        issuer: "https://login.example.invalid/tenant".to_owned(),
        subject: format!("person-{number:06}"),
    }
}

/// The request of the tests.
pub(crate) fn request() -> Uuid {
    Uuid::parse("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a21").unwrap()
}

/// The act `act` of person 1 through the browser, on the folder `folder` when given.
pub(crate) fn act_of(act: RecordedAct, folder: Option<&str>) -> Act {
    Act {
        act,
        actor: Actor::Person(person(1)),
        door: Door::Browser,
        object: folder.map(|id| ActedOn::Item {
            kind: ActivityRecordActedOnKind::Folder,
            id: id.to_owned(),
            version: None,
        }),
        change: Change::default(),
        request_id: request(),
    }
}

/// The recorder of the test server on `store`.
pub(crate) fn recorder<'a>(ports: &'a Ports, store: &'a dyn ObjectStore) -> Recorder<'a> {
    Recorder::new(ports.steps(store), Metrics::disabled())
}

/// Every record of the chain of 2026-06-30, in its order.
pub(crate) async fn records(store: &dyn ObjectStore) -> Vec<ActivityRecordDocument> {
    groups_of(store, "2026-06-30").await.concat()
}
