//! What the server records of a query, and an installation that names no Accipiter.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::time::Duration;

use ceyx_accipiter_client::{
    AccessToken, Accipiter, BrakeShare, CallFailure, CallReport, Called, Caller, LaneLimits,
    PersonCapabilities, QueryRequest, RequestIdentifier, ResultFormat, SessionMoment,
    SessionOpening, SessionTicket, TokenStanding, ValuesRequest,
};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::ErrorClass;
use ceyx_contracts::generated::{Instant, Uuid};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::{QueryOutcome, ViewingRecords};

use super::Site;
use crate::server::tests::library::block_on;
use crate::server::viewing::absent::NoNeighbor;

/// The answer of Accipiter whose receipt does not verify.
const ANSWER: &str = "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b";

#[test]
fn rct_2_5_a_refused_receipt_is_recorded_with_the_identifiers_of_both_sides() {
    block_on(async {
        let site = Site::new("viewing-records").await;
        let (ports, person) = (site.ports(), site.reader().person);
        let request = Uuid::parse("0190a000-0000-7000-8000-000000000001").unwrap();
        // One whose identifier is not of Accipiter is recorded too, without it.
        for neighbor in [ANSWER, "not an identifier"] {
            let neighbor = RequestIdentifier(neighbor.to_owned());
            ports.query_ended(QueryOutcome::Answered, &CallReport::default());
            let failed = QueryOutcome::Failed(ErrorClass::Internal);
            ports.query_ended(failed, &CallReport::default());
            ports.query_defective(&request, &neighbor);
            let recorded = ports.receipt_refused(&person, &request, &neighbor).await;
            assert_eq!(recorded, Ok(()));
        }
        let store = site.server.shared.store;
        let mut found = String::new();
        for name in store.list("activity/").await.unwrap() {
            if let ReadOutcome::Found(bytes) = store.read(&name, 5_000_000).await.unwrap() {
                found.push_str(&String::from_utf8_lossy(&bytes));
            }
        }
        assert_eq!(found.matches("\"act\":\"receipt_failed\"").count(), 2);
        assert_eq!(found.matches(ANSWER).count(), 1);
    });
}

/// That `called` failed as a call to a neighbor that is down.
fn is_down<T>(called: Called<T>) {
    let Some(CallFailure::Call(failure)) = called.outcome.err() else {
        panic!("not a failure of Ceyx");
    };
    assert_eq!(failure.code_text(), "CYX_ADM_NEIGHBOR_UNAVAILABLE");
}

#[test]
fn adm_4_3_rel_3_9_without_an_accipiter_every_call_is_to_a_neighbor_that_is_down() {
    let brake = BrakeShare(NonZeroU32::MIN);
    let caller = Caller {
        token: AccessToken::new("any".to_owned()),
        standing: TokenStanding::Accepted,
        brake,
    };
    let capabilities = PersonCapabilities {
        version: "0.9.0".to_owned(),
        functions: BTreeSet::new(),
        requests_at_once: NonZeroU32::MIN,
        requests_per_minute: NonZeroU32::MIN,
        interactive: LaneLimits {
            time_limit: Duration::from_secs(1),
            longest_wait: Duration::from_secs(1),
        },
        longest_session: Duration::from_secs(1),
        as_read: Node::List(Vec::new()),
    };
    let (ticket, request) = (
        SessionTicket::new("any".to_owned()),
        RequestIdentifier(ANSWER.to_owned()),
    );
    let opening = SessionOpening::Current(SessionMoment {
        reference_time: Instant::parse("2026-06-30T12:00:00Z").unwrap(),
        time_zone: None,
        life: None,
    });
    let query = QueryRequest {
        body: Node::List(Vec::new()),
        format: ResultFormat::Json,
    };
    let values = ValuesRequest {
        body: Node::List(Vec::new()),
    };
    block_on(async {
        let (none, who) = (&NoNeighbor, &caller);
        assert_eq!(none.takes_new_tokens(brake), Ok(()));
        is_down(none.ready().await);
        is_down(none.receipt_keys().await);
        is_down(none.capabilities(who).await);
        is_down(none.catalog(who, InterfaceLanguage::English).await);
        is_down(none.open_session(who, &opening).await);
        is_down(none.news(who, &ticket).await);
        is_down(none.query(who, &ticket, &capabilities, &query).await);
        is_down(none.values(who, &ticket, &capabilities, &values).await);
        is_down(none.receipt(who, &request).await);
        is_down(none.session_summary(who, &ticket).await);
        is_down(none.cancel(who, &request).await);
    });
}
