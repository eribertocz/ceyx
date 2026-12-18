//! The row STO-12.14: 10 000 requests on held sessions; 1 000 first requests. Each session is
//! signed in on one server; another server, which never held it, serves its first request and
//! then 10 more, at once after it; the requests of the second server's store are counted around
//! each request (STO-7.7).

use ceyx_storage::session::HeldSessions;

use crate::delayed_store::Requests;
use crate::report::Row;
use crate::servers::Server;
use crate::signed::sign_in;

/// The first requests, one per session (STO-12.14).
pub(crate) const FIRST_REQUESTS: usize = 1_000;

/// The requests on each held session after its first: 10 000 in all (STO-12.14).
pub(crate) const HELD_PER_SESSION: usize = 10;

/// The most reads of a first request (STO-7.7).
const MOST_FIRST_READS: u64 = 3;

/// What the row measured: the requests of the store around each request.
#[derive(Debug, Default)]
pub(crate) struct HeldTally {
    /// Around each first request.
    pub(crate) first: Vec<Requests>,
    /// Around each request on a held session.
    pub(crate) held: Vec<Requests>,
    /// The code of each request that failed.
    pub(crate) failed: Vec<String>,
}

/// Runs the row: `sessions` sessions signed in on `signing`, each requested on `serving` once
/// and then `held` times.
pub(crate) async fn measure_held(
    signing: &Server,
    serving: &Server,
    counts: (usize, usize),
) -> HeldTally {
    let (count, held_requests) = counts;
    let mut tally = HeldTally::default();
    let mut feed = match serving.feed().await {
        Ok(feed) => feed,
        Err(failure) => {
            tally.failed.push(failure.code_text().to_owned());
            return tally;
        }
    };
    let mut memory = HeldSessions::new();
    let sessions = serving.sessions();
    for _ in 0..count {
        let signed = match sign_in(signing).await {
            Ok(signed) => signed,
            Err(failure) => {
                tally.failed.push(failure.code_text().to_owned());
                continue;
            }
        };
        let head = signed.request();
        for index in 0..=held_requests {
            let before = serving.store.requests();
            let answer = sessions.of_request(&mut feed, &mut memory, &head).await;
            let requests = serving.store.requests().since(&before);
            if let Err(failure) = answer {
                tally.failed.push(failure.code_text().to_owned());
            }
            if index == 0 {
                tally.first.push(requests);
            } else {
                tally.held.push(requests);
            }
        }
    }
    tally
}

/// The verdict of STO-12.14 for `tally`, which should hold `expected` first requests and
/// requests on held sessions.
pub(crate) fn verdict_of_held(tally: &HeldTally, expected: (usize, usize)) -> Row {
    let mut failures = Vec::new();
    let counts = [
        (tally.first.len(), expected.0, "first requests"),
        (tally.held.len(), expected.1, "requests on held sessions"),
    ];
    for (count, wanted, what) in counts {
        if count != wanted {
            failures.push(format!("{count} {what} measured, not {wanted}"));
        }
    }
    let storage = tally
        .held
        .iter()
        .filter(|requests| requests.total() > 0)
        .count();
    if storage > 0 {
        failures.push(format!(
            "{storage} requests on held sessions with a storage request"
        ));
    }
    let over = tally
        .first
        .iter()
        .filter(|requests| !within_first(requests))
        .count();
    if over > 0 {
        failures.push(format!(
            "{over} first requests with more than 3 reads or a write"
        ));
    }
    if !tally.failed.is_empty() {
        failures.push(format!("{} requests failed", tally.failed.len()));
    }
    let most = tally.first.iter().map(Requests::reading).max().unwrap_or(0);
    let (reads, lists) = tally.first.iter().fold((0, 0), |(reads, lists), requests| {
        (reads + requests.reads, lists + requests.lists)
    });
    let held_requests: u64 = tally.held.iter().map(Requests::total).sum();
    Row {
        id: "STO-12.14",
        failures,
        measured: format!(
            "STO-12.14 measured: {} requests on held sessions, {held_requests} storage requests; {} first requests, at most {most} reads each ({reads} reads and {lists} lists in all)",
            tally.held.len(),
            tally.first.len(),
        ),
        details: failed_codes(&tally.failed),
    }
}

/// Whether a first request made at most 3 requests, each one that only reads (STO-7.7).
const fn within_first(requests: &Requests) -> bool {
    requests.reading() <= MOST_FIRST_READS && requests.creates == 0 && requests.deletes == 0
}

/// A line for each code of a request that failed, with its count.
fn failed_codes(failed: &[String]) -> Vec<String> {
    let mut codes = std::collections::BTreeMap::<&str, usize>::new();
    for code in failed {
        *codes.entry(code.as_str()).or_default() += 1;
    }
    codes
        .into_iter()
        .map(|(code, count)| format!("STO-12.14 failed: {count} requests with {code}"))
        .collect()
}
