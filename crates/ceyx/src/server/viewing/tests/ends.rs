//! What a query began to write goes to its end, whatever ends the query meanwhile (RCT-2.5,
//! STO-3.17): the store holds the write, and the query is left.

use std::future::Future;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ceyx_accipiter_client::{AccessToken, BrakeShare, Caller, SessionTicket, TokenStanding};
use ceyx_clock_and_randomness::{SystemClock, within};
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, Uuid};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::session::{OpeningChange, StoredOpening};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_viewing::{CallName, SessionsOfReaders, Viewing};

use super::Site;
use super::laboratory::Laboratory;
use super::served::{Received, call, faulty_site, member, opened_in};
use super::sessions::opening;
use crate::server::shared::Shared;
use crate::server::tests::folder;
use crate::server::tests::library::{ADMINISTRATORS, block_on};
use crate::server::tests::read_only::{Faulty, faulty_server_with};

/// Longer than any of these tests takes.
const LIMIT: Duration = Duration::from_secs(20);

/// The card whose comparison has a changed figure, and whose value never comes.
const CARD: &str = "p_kpi_01";

/// The case of the laboratory in which it is so.
const CASE: &str = r#"{"failures":[{"operation":"query","question":"p_kpi_01/comparison","fault":"changed_value"},{"operation":"query","question":"p_kpi_01/value","fault":{"slow":3600000}}]}"#;

/// What leaves the query whose receipt was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaving {
    /// Another query of its ask fails.
    AnotherFails,
    /// Its ask is cancelled.
    Cancelled,
    /// The person goes away.
    Gone,
}

/// A site over `laboratory` on a store that the test holds, opened.
async fn held_site(name: &str, laboratory: &Laboratory) -> (Site, Arc<Faulty>, String) {
    let (folder, accipiter) = (folder(name), laboratory.client());
    let started =
        std::thread::spawn(move || faulty_server_with(&folder, ADMINISTRATORS, accipiter));
    let (server, cookie, store) = started.join().unwrap();
    let site = Site::of(server, cookie).with_folder().await;
    let (site, opened) = opened_in(site).await;
    (site, store, opened)
}

/// Waits until `count` works of the server are in course.
async fn in_course(shared: &Shared, count: usize) {
    while shared.in_course.load(Ordering::SeqCst) != count {
        tokio::task::yield_now().await;
    }
}

/// Lets every task that is ready run.
async fn settle() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

/// Records a refused receipt of the person `subject`.
async fn record_of(shared: &'static Shared, subject: &'static str) {
    let person = ActivityRecordPersonIdentity {
        issuer: "https://id.example.com".to_owned(),
        subject: subject.to_owned(),
    };
    let request = Uuid::parse("0190a000-0000-7000-8000-000000000009").unwrap();
    let recorded = shared.recorder.receipt_failed(person, &request, Vec::new());
    assert_eq!(recorded.await, Ok(()), "{subject}");
}

/// The records of refused receipts in the store of `shared`.
async fn records(shared: &Shared) -> Vec<String> {
    let mut found = Vec::new();
    for name in shared.store.list("activity/").await.unwrap() {
        if let ReadOutcome::Found(bytes) = shared.store.read(&name, 5_000_000).await.unwrap() {
            let text = String::from_utf8(bytes).unwrap();
            for record in text.split("\"act\":\"").skip(1) {
                if record.starts_with("receipt_failed\"") {
                    found.push(member(record, "subject"));
                }
            }
        }
    }
    found.sort();
    found
}

/// Leaves, as `leaving` says, a query whose record the store holds. It is written although nobody records
/// anything after it, who would end what was left; `in_a_batch`, so is that of another person in the same
/// step.
async fn leaves_its_record(leaving: Leaving, in_a_batch: bool) {
    let laboratory = Laboratory::start();
    let name = format!("viewing-left-{leaving:?}-{in_a_batch}");
    let (site, store, opened) = held_site(&name, &laboratory).await;
    let shared = site.server.shared;
    laboratory.case(CASE).await;
    store.hold(Some("activity/"));
    let mut others = Vec::new();
    if in_a_batch {
        // A first record takes the writer, so that the two after it share the next step.
        others.push(tokio::spawn(record_of(shared, "first")));
        store.holds(1).await;
    }
    let (accepted, received) = (call(&site, &opened, &[CARD]).await, Arc::default());
    let running = tokio::spawn({
        let received: Arc<Received> = Arc::clone(&received);
        async move { accepted.run(&*received).await }
    });
    in_course(shared, 1).await;
    settle().await;
    if in_a_batch {
        others.push(tokio::spawn(record_of(shared, "other")));
        settle().await;
        store.let_one_go();
    }
    store.holds(1 + usize::from(in_a_batch)).await;
    leave(leaving, (&site, &opened), &laboratory).await;
    if leaving == Leaving::Gone {
        running.abort();
    } else {
        // Every ask is answered; the call is not over, since who reads its end finds the record.
        received.whole().await;
        settle().await;
        assert!(!running.is_finished());
    }
    // Nothing is left of the call but its record, which the store still holds.
    assert_eq!(shared.in_course.load(Ordering::SeqCst), 1);
    let answers = received.0.lock().unwrap().len();
    assert_eq!(answers > 1, leaving == Leaving::AnotherFails);
    store.hold(None);
    assert_eq!(running.await.is_ok(), leaving != Leaving::Gone);
    for recorded in others {
        recorded.await.unwrap();
    }
    in_course(shared, 0).await;
    let expected = ["first", "other", "person-0001"];
    let expected = &expected[if in_a_batch { 0 } else { 2 }..];
    assert_eq!(records(shared).await, expected);
}

/// Ends the query of the call of `opened` as `leaving` says; who goes away only stops to listen.
async fn leave(leaving: Leaving, (site, opened): (&Site, &str), laboratory: &Laboratory) {
    match leaving {
        Leaving::AnotherFails => {
            let caller = Caller {
                token: AccessToken::new("any.eyJzdWIiOiJhbmEifQ.1".to_owned()),
                standing: TokenStanding::Accepted,
                brake: BrakeShare(NonZeroU32::MIN),
            };
            let value = laboratory.running().await;
            let ended = laboratory.client().cancel(&caller, &value).await;
            assert_eq!(ended.outcome, Ok(()));
        }
        Leaving::Cancelled => {
            let viewing = site.server.shared.viewing.viewing().unwrap();
            let (open, call) = (member(opened, "open"), CallName::new("call-1").unwrap());
            let reader = site.reader();
            viewing.cancel(&reader, &open, &call, CARD).await.unwrap();
        }
        Leaving::Gone => {}
    }
}

/// Runs `test`, which ends soon or not at all.
fn in_time(test: impl Future<Output = ()> + Send) {
    block_on(async {
        within(&SystemClock, LIMIT, test).await.expect("it ends");
    });
}

#[test]
fn rct_2_5_sto_3_17_a_refused_receipt_has_its_record_when_another_query_of_its_ask_fails() {
    for in_a_batch in [false, true] {
        in_time(leaves_its_record(Leaving::AnotherFails, in_a_batch));
    }
}

#[test]
fn rct_2_5_sto_3_17_a_refused_receipt_has_its_record_when_its_ask_is_cancelled() {
    for in_a_batch in [false, true] {
        in_time(leaves_its_record(Leaving::Cancelled, in_a_batch));
    }
}

#[test]
fn rct_2_5_sto_3_17_a_refused_receipt_has_its_record_when_the_person_goes_away() {
    for in_a_batch in [false, true] {
        in_time(leaves_its_record(Leaving::Gone, in_a_batch));
    }
}

#[test]
fn con_9_15_err_3_4_sto_3_17_a_query_that_is_left_leaves_its_session_whole() {
    in_time(async {
        let (site, store) = faulty_site("viewing-left-session");
        let (shared, ports, session) = (site.server.shared, site.ports(), site.session());
        site.token(TokenAcceptance::Accepted).await;
        let kept = opening(&site, "open-1");
        ports.keep(&session, kept.clone()).await.unwrap();
        let pass = ports.pass(&session).await.unwrap();
        store.hold(Some("sessions/"));
        let change = OpeningChange::Reopened {
            from: kept.ticket.clone(),
            opening: Box::new(StoredOpening {
                ticket: SessionTicket::new("again".to_owned()),
                ..kept
            }),
        };
        // Each is left while the store holds its step, and goes to its end.
        tokio::select! {
            _ = ports.change_opening(&session, "open-1", change) => panic!("it was held"),
            () = store.holds(1) => {}
        }
        store.hold(None);
        in_course(shared, 0).await;
        let found = ports.opening(&session, "open-1").await.unwrap().unwrap();
        assert_eq!(found.ticket.expose(), "again");
        store.hold(Some("sessions/"));
        tokio::select! {
            _ = ports.renewed(&session, &pass) => panic!("it was held"),
            () = store.holds(2) => {}
        }
        store.hold(None);
        in_course(shared, 0).await;
        let record = ports.live(&session).await.unwrap();
        assert_eq!(record.tokens.acceptance, TokenAcceptance::RefusedInUse);
    });
}
