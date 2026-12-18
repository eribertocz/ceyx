//! The row STO-12.12: two servers renewing one session at once, 1 000 times; the claimant
//! stopped, 100 times. The cases at once run in lanes, one case after another in each; the
//! cases stopped all at once, so that their 30 seconds pass together. Each lane starts its own
//! feed on each server, one start at a time.

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::error::Failure;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

use crate::installation::Installation;
use crate::renewal_cases::{AtOnce, Pair, Stopped};
use crate::report::Row;
use crate::servers::Server;

/// The cases of two servers renewing one session at once (STO-12.12).
pub(crate) const AT_ONCE: usize = 1_000;

/// The cases of a claimant stopped (STO-12.12).
pub(crate) const STOPPED: usize = 100;

/// The lanes of the cases at once.
const LANES: usize = 10;

/// How long the other server waits before it takes a claim over (STO-7.2).
const TAKE_OVER_AFTER: Duration = Duration::from_secs(30);

/// The generation of the tokens after one renewal.
const RENEWED_GENERATION: u64 = 2;

/// What the row measured: each case, or the code of its failure.
#[derive(Debug, Default)]
pub(crate) struct RenewalTally {
    /// The cases at once.
    pub(crate) at_once: Vec<Result<AtOnce, String>>,
    /// The cases stopped.
    pub(crate) stopped: Vec<Result<Stopped, String>>,
}

/// The kind of the cases of a lane.
#[derive(Clone, Copy)]
enum Kind {
    /// Both servers at once.
    AtOnce,
    /// The claimant stopped.
    Stopped,
}

/// What one case of a lane gave.
enum Case {
    /// A case at once.
    AtOnce(Result<AtOnce, String>),
    /// A case stopped.
    Stopped(Result<Stopped, String>),
}

/// Runs the row on `first` and `second` with `installation`: `at_once` cases at once in
/// [`LANES`] lanes, then `stopped` cases stopped, all at once.
pub(crate) async fn measure_renewals(
    first: &Arc<Server>,
    second: &Arc<Server>,
    installation: &Arc<Installation>,
    cases: (usize, usize),
) -> RenewalTally {
    let (at_once, stopped) = cases;
    let starting = Arc::new(Mutex::new(()));
    let lanes = (0..LANES).map(|lane| {
        let count = at_once / LANES + usize::from(lane < at_once % LANES);
        (Kind::AtOnce, count)
    });
    let mut tally = RenewalTally::default();
    let servers = (first, second, installation, &starting);
    collect(&mut tally, run_lanes(servers, lanes.collect()).await);
    let lanes = (0..stopped).map(|_| (Kind::Stopped, 1)).collect();
    collect(&mut tally, run_lanes(servers, lanes).await);
    tally
}

/// Adds `cases` to `tally`.
fn collect(tally: &mut RenewalTally, cases: Vec<Case>) {
    for case in cases {
        match case {
            Case::AtOnce(case) => tally.at_once.push(case),
            Case::Stopped(case) => tally.stopped.push(case),
        }
    }
}

/// The servers, the installation and the lock of the feed starts of a run.
type Shared<'a> = (
    &'a Arc<Server>,
    &'a Arc<Server>,
    &'a Arc<Installation>,
    &'a Arc<Mutex<()>>,
);

/// Runs `lanes`, each of a kind and a count of cases, all at once: the cases of every lane.
async fn run_lanes(shared: Shared<'_>, lanes: Vec<(Kind, usize)>) -> Vec<Case> {
    let mut set = JoinSet::new();
    for (kind, count) in lanes {
        let (first, second) = (Arc::clone(shared.0), Arc::clone(shared.1));
        let installation = Arc::clone(shared.2);
        let starting = Arc::clone(shared.3);
        set.spawn(async move {
            let settings = installation.settings();
            let pair = Pair {
                first: &first,
                second: &second,
                installation: &installation,
                settings: &settings,
            };
            run_lane(&pair, &starting, kind, count).await
        });
    }
    let mut cases = Vec::new();
    while let Some(lane) = set.join_next().await {
        match lane {
            Ok(lane) => cases.extend(lane),
            Err(_) => cases.push(Case::AtOnce(Err(Failure::internal()
                .code_text()
                .to_owned()))),
        }
    }
    cases
}

/// Runs `count` cases of `kind` on `pair`, one after another, after starting a feed on each
/// server under the lock `starting`.
async fn run_lane(pair: &Pair<'_>, starting: &Mutex<()>, kind: Kind, count: usize) -> Vec<Case> {
    let started = {
        let _turn = starting.lock().await;
        match pair.first.feed().await {
            Ok(first) => pair.second.feed().await.map(|second| (first, second)),
            Err(failure) => Err(failure),
        }
    };
    let failed = |failure: Failure| failure.code_text().to_owned();
    let (mut first_feed, mut second_feed) = match started {
        Ok(feeds) => feeds,
        Err(failure) => {
            let code = failed(failure);
            return (0..count).map(|_| case_failed(kind, &code)).collect();
        }
    };
    let mut cases = Vec::with_capacity(count);
    for _ in 0..count {
        let feeds = (&mut first_feed, &mut second_feed);
        cases.push(match kind {
            Kind::AtOnce => Case::AtOnce(pair.at_once(feeds).await.map_err(failed)),
            Kind::Stopped => Case::Stopped(pair.stopped(feeds).await.map_err(failed)),
        });
    }
    cases
}

/// A case of `kind` that failed with `code`.
fn case_failed(kind: Kind, code: &str) -> Case {
    match kind {
        Kind::AtOnce => Case::AtOnce(Err(code.to_owned())),
        Kind::Stopped => Case::Stopped(Err(code.to_owned())),
    }
}

/// Whether a case at once gave one renewal.
const fn one_renewal(case: &AtOnce) -> bool {
    case.refreshes == 1 && matches!(case.generation, Some(RENEWED_GENERATION))
}

/// Whether a case stopped gave one renewal, by the other server, after 30 seconds.
fn taken_over(case: &Stopped) -> bool {
    case.claimant_refreshes == 1
        && case.refreshes == 1
        && matches!(case.generation, Some(RENEWED_GENERATION))
        && case.waited.is_some_and(|waited| waited >= TAKE_OVER_AFTER)
}

/// The verdict of STO-12.12 for `tally`, which should hold `expected` cases at once and
/// stopped.
pub(crate) fn verdict_of_renewals(tally: &RenewalTally, expected: (usize, usize)) -> Row {
    let (at_once, stopped) = (oks(&tally.at_once), oks(&tally.stopped));
    let mut failures = Vec::new();
    let single = at_once.iter().filter(|case| one_renewal(case)).count();
    let taken = stopped.iter().filter(|case| taken_over(case)).count();
    let counts = [
        (tally.at_once.len(), expected.0, "cases at once"),
        (tally.stopped.len(), expected.1, "cases stopped"),
    ];
    for (count, wanted, what) in counts {
        if count != wanted {
            failures.push(format!("{count} {what} measured, not {wanted}"));
        }
    }
    if single != tally.at_once.len() {
        let missing = tally.at_once.len() - single;
        failures.push(format!(
            "{missing} cases at once without exactly one renewal"
        ));
    }
    if taken != tally.stopped.len() {
        let missing = tally.stopped.len() - taken;
        failures.push(format!(
            "{missing} cases stopped without one renewal by the other server after 30 s"
        ));
    }
    let waited: Vec<u128> = stopped
        .iter()
        .filter_map(|case| case.waited.map(|waited| waited.as_millis()))
        .collect();
    let range = |pick: Option<&u128>| pick.map_or_else(|| "none".to_owned(), u128::to_string);
    Row {
        id: "STO-12.12",
        failures,
        measured: format!(
            "STO-12.12 measured: {} at once, {single} with one renewal; {} stopped, {taken} taken over after {} to {} ms",
            tally.at_once.len(),
            tally.stopped.len(),
            range(waited.iter().min()),
            range(waited.iter().max()),
        ),
        details: failed_codes(&tally.at_once, &tally.stopped),
    }
}

/// The cases that did not fail.
fn oks<T: Copy>(cases: &[Result<T, String>]) -> Vec<T> {
    cases
        .iter()
        .filter_map(|case| case.as_ref().ok().copied())
        .collect()
}

/// A line for each code of a case that failed, with its count.
fn failed_codes(
    at_once: &[Result<AtOnce, String>],
    stopped: &[Result<Stopped, String>],
) -> Vec<String> {
    let mut codes = std::collections::BTreeMap::<&str, usize>::new();
    let errors = at_once
        .iter()
        .filter_map(|case| case.as_ref().err())
        .chain(stopped.iter().filter_map(|case| case.as_ref().err()));
    for code in errors {
        *codes.entry(code.as_str()).or_default() += 1;
    }
    codes
        .into_iter()
        .map(|(code, count)| format!("STO-12.12 failed: {count} cases with {code}"))
        .collect()
}
