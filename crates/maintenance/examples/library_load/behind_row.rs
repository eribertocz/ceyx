//! The row STO-12.9: a server cut from the store for 60 seconds answers `CYX_STO_INDEX_BEHIND`
//! from second 10 to its next complete round, and then has the index of the others (STO-5.10).

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_library::entry::EntryChange;

use crate::data::change_entry;
use crate::follower::{FollowingServer, ROUND_EVERY};
use crate::people::Someone;
use crate::report::Row;
use crate::run::Run;
use crate::small::{Small, small_installation};
use crate::stores::ServerStore;

/// How long after its last complete round started an index still answers (STO-5.10).
const BEHIND_AFTER: Duration = Duration::from_secs(10);

/// How often the server is asked whether its index answers.
const ASKED_EVERY: Duration = Duration::from_millis(100);

/// The rounds the server may take, once joined again, to have the index of the others.
const ROUNDS_AFTER: usize = 3;

/// The name of the row.
const ROW: &str = "STO-12.9";

/// What the server answered while it was cut from the store.
#[derive(Default)]
struct Answers {
    /// How often it was asked.
    asked: usize,
    /// How long after its last complete round started it first answered that it is behind.
    first_behind: Option<Duration>,
    /// Its answers against STO-5.10.
    wrong: usize,
}

/// Asks `server`, whose last complete round started at `complete`, until `next`, whether its
/// index answers.
async fn ask_until(
    run: &Run,
    server: &FollowingServer,
    complete: MonotonicInstant,
    next: MonotonicInstant,
    answers: &mut Answers,
) {
    while run.clock.monotonic().duration_since(next).is_none() {
        let before = run.since(complete);
        let behind = server.follower.behind().is_err();
        let after = run.since(complete);
        answers.asked += 1;
        if behind && answers.first_behind.is_none() {
            answers.first_behind = Some(after);
        }
        // An answer given while the tenth second passed may be either.
        if (behind && after <= BEHIND_AFTER) || (!behind && before > BEHIND_AFTER) {
            answers.wrong += 1;
        }
        run.clock.sleep(ASKED_EVERY).await;
    }
}

/// As [`measure_behind`].
async fn measure(run: &Run, cut_for: Duration) -> Result<Row, Failure> {
    let small = small_installation(run, "behind").await?;
    let store = run.server_store(&small.installation);
    let other = run.server_store(&small.installation);
    let (mut server, _) = FollowingServer::start(store, run.clock, run.randomness, None).await?;
    let (mut others, _) = FollowingServer::start(other, run.clock, run.randomness, None).await?;
    let mut complete = run.clock.monotonic();
    server.round().await?;
    store.cut(true);
    let cut = run.clock.monotonic();
    let mut answers = Answers::default();
    let mut changes = 0;
    while run.since(cut) < cut_for {
        change(&small, &others, &mut changes).await?;
        let started = run.clock.monotonic();
        if server.round().await.is_ok() {
            complete = started;
        }
        let next = started
            .checked_add(ROUND_EVERY)
            .ok_or_else(Failure::internal)?;
        ask_until(run, &server, complete, next, &mut answers).await;
    }
    let behind_to_the_end = server.follower.behind().is_err();
    let equal = join_again(&mut server, &mut others, store).await?;
    let mut failures = Vec::new();
    if answers.wrong > 0 || !behind_to_the_end {
        failures.push("behind from second 10 to the next complete round".to_owned());
    }
    if !equal || !server.equals_storage(&*small.installation).await? {
        failures.push("then the same index as the others".to_owned());
    }
    let measured = format!(
        "cut for {} s while another server made {changes} changes: asked {} times, {} answers against STO-5.10, first behind {:.1} s after the start of its last complete round",
        cut_for.as_secs(),
        answers.asked,
        answers.wrong,
        answers.first_behind.unwrap_or_default().as_secs_f64(),
    );
    Ok(Row::new(ROW, measured, failures))
}

/// Makes one change through `others`: the entry of `small` takes another name.
async fn change(
    small: &Small,
    others: &FollowingServer,
    changes: &mut usize,
) -> Result<(), Failure> {
    let entry: &Identifier = small.entries.first().ok_or_else(Failure::internal)?;
    *changes += 1;
    let change = EntryChange::Rename {
        name: format!("Change {changes}"),
        description: None,
    };
    change_entry(&others.library, &Someone::author(0), entry, change).await
}

/// Joins `server` to its store again, and answers whether it then has the index of `others`.
async fn join_again(
    server: &mut FollowingServer,
    others: &mut FollowingServer,
    store: &ServerStore,
) -> Result<bool, Failure> {
    store.cut(false);
    others.round().await?;
    for _ in 0..ROUNDS_AFTER {
        server.round().await?;
        if server.follower.behind().is_ok() && server.index.states()? == others.index.states()? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The row STO-12.9, with the server cut for `cut_for`.
pub(crate) async fn measure_behind(run: &Run, cut_for: Duration) -> Row {
    measure(run, cut_for)
        .await
        .unwrap_or_else(|failure| Row::unmeasured(ROW, &failure))
}
