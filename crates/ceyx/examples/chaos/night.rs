//! The night (PRF-9.1 to PRF-9.3): the installation prepared, people at work, and one breakage
//! after another, each followed, once the store answers, by a look at everything that must hold.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use tokio::task::JoinSet;

use crate::breakage::{Breakage, Order, SERVERS};
use crate::dice::Dice;
use crate::installation::session::Session;
use crate::ledger::{Item, ItemKind};
use crate::people::{AUTHORS_AT_WORK, Author, Secrets, administrator, reader, team, visit};
use crate::shared::{FAILS_CLOSED, SessionState, Shared};
use crate::world::Act;

/// How long a server has to be ready, and the servers to agree (PRF-9.3, STO-5.8).
const SETTLES: Duration = Duration::from_mins(1);

/// How long a look that did not hold waits for the next.
const LOOKS_EVERY: Duration = Duration::from_secs(1);

/// How long before a look the records it looks for start: a server whose clock is behind (PRF-9.1)
/// writes them earlier.
const CLOCK_BEHIND: Duration = Duration::from_secs(15);

/// The time people work with nothing broken before each breakage, in milliseconds.
const CALM: (u64, u64) = (500, 4_000);

/// How long the preparation of a night may have taken before the first breakage.
const NIGHT_STARTED: Duration = Duration::from_mins(10);

/// The draw of the dice of the time between breakages; the people use the ones after it.
const CALM_STREAM: u64 = 1;

/// The draw of the dice of the first person.
const PEOPLE_STREAM: u64 = 10;

/// How a night ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    /// The breakages made.
    pub(crate) breakages: usize,
    /// What was found wrong; nothing for a night that passed.
    pub(crate) problems: Vec<String>,
}

/// Creates an item of `kind` in the preparation, or says why it failed.
async fn prepared(
    shared: &Shared,
    session: &Session,
    kind: ItemKind,
    name: &str,
    place: Option<&str>,
) -> Result<Item, String> {
    let act = Act::Create {
        kind,
        name: name.to_owned(),
        place: place.map(str::to_owned),
    };
    let done = shared.act(0, session, &act).await;
    done.ok_or_else(|| format!("{name} was not created: {:?}", shared.counts()))
}

/// Creates the folder `name` at the top, shared with `teams`.
async fn shared_folder(
    shared: &Shared,
    session: &Session,
    name: &str,
    teams: Vec<String>,
) -> Result<String, String> {
    let folder = prepared(shared, session, ItemKind::Folder, name, None).await?;
    let id = folder.id.clone();
    if !teams.is_empty() {
        let act = Act::Share { folder, teams };
        let done = shared.act(0, session, &act).await;
        done.ok_or_else(|| format!("{name} was not shared"))?;
    }
    Ok(id)
}

/// Prepares the installation and sets the people of `seed` to work on `people`. Answers the
/// session of the administrator.
///
/// # Errors
///
/// What could not be prepared: nothing is broken yet, so it is a defect too.
async fn prepare(
    shared: &Arc<Shared>,
    seed: u64,
    people: &mut JoinSet<()>,
) -> Result<Session, String> {
    let dice = |person: usize| {
        let person = u64::try_from(person).unwrap_or_default();
        Dice::new(seed, PEOPLE_STREAM + person)
    };
    let session = administrator(shared)
        .await
        .ok_or("the administrator could not sign in")?;
    for number in 0..AUTHORS_AT_WORK {
        let mut homes = [String::new(), String::new()];
        for (home, name) in homes.iter_mut().zip(["first", "second"]) {
            let name = format!("The {name} folder of author {number}");
            *home = shared_folder(shared, &session, &name, vec![team(number)]).await?;
        }
        let author = Author::arrive(shared, number, homes, dice(number)).await;
        let author = author.ok_or("an author could not sign in")?;
        people.spawn(author.live(Arc::clone(shared)));
    }
    let hidden = shared_folder(shared, &session, "Never shared", vec![team(0)]).await?;
    let shown = shared_folder(shared, &session, "Shared now and then", Vec::new()).await?;
    for place in [&hidden, &shown] {
        let name = format!("A dashboard of {place}");
        prepared(shared, &session, ItemKind::Entry, &name, Some(place)).await?;
    }
    let secrets = Secrets {
        administrator: session.clone(),
        reader: reader(shared).await.ok_or("the reader could not sign in")?,
        shown,
        hidden,
        dice: dice(AUTHORS_AT_WORK),
    };
    people.spawn(secrets.live(Arc::clone(shared)));
    people.spawn(visit(Arc::clone(shared), dice(AUTHORS_AT_WORK + 1)));
    Ok(session)
}

/// Runs the night of `seed` on what `shared` holds, for the time `lasts`, printing each breakage
/// with `print`. It ends at the first thing that does not hold.
pub(crate) async fn run(
    shared: &Arc<Shared>,
    seed: u64,
    lasts: Duration,
    print: &(dyn Fn(&str) + Sync),
) -> Ended {
    let mut people = JoinSet::new();
    let mut problems = are_ready(shared).await;
    let mut breakages = 0;
    if problems.is_empty() {
        match prepare(shared, seed, &mut people).await {
            Ok(session) => {
                (breakages, problems) = broken_again(shared, seed, lasts, &session, print).await;
            }
            Err(problem) => problems.push(problem),
        }
    }
    shared.end();
    while people.join_next().await.is_some() {}
    Ended {
        breakages,
        problems,
    }
}

/// Breaks, mends and looks until `lasts` has passed or something does not hold: how many times,
/// and what.
async fn broken_again(
    shared: &Arc<Shared>,
    seed: u64,
    lasts: Duration,
    administrator: &Session,
    print: &(dyn Fn(&str) + Sync),
) -> (usize, Vec<String>) {
    let start = shared.clock.monotonic();
    let calm = Dice::new(seed, CALM_STREAM);
    let mut number = 0;
    let mut since = earlier(shared.clock.wall_time(), NIGHT_STARTED);
    for breakages in Order::new(seed) {
        if shared.since(start) >= lasts {
            break;
        }
        number += 1;
        shared.clock.sleep(calm.time(CALM.0, CALM.1)).await;
        let at = shared.since(start).as_secs();
        for breakage in &breakages {
            print(&format!("{number} at {at} s: {breakage}"));
        }
        break_and_mend(shared, breakages).await;
        let next = earlier(shared.clock.wall_time(), CLOCK_BEHIND);
        let problems = look(shared, administrator, since).await;
        since = next;
        if !problems.is_empty() {
            return (number, problems);
        }
    }
    (number, Vec::new())
}

/// The instant `before` earlier than `time`.
fn earlier(time: WallTime, before: Duration) -> WallTime {
    let before = i128::try_from(before.as_nanos()).unwrap_or(i128::MAX);
    WallTime::from_unix_nanoseconds(time.unix_nanoseconds().saturating_sub(before))
}

/// Makes `breakages` at once and mends each when its time ends.
async fn break_and_mend(shared: &Shared, mut breakages: Vec<Breakage>) {
    breakages.sort_by_key(|breakage| breakage.lasts);
    for breakage in &breakages {
        shared.world.break_down(breakage.kind);
    }
    let mut passed = Duration::ZERO;
    for breakage in breakages {
        let left = breakage.lasts.saturating_sub(passed);
        shared.clock.sleep(left).await;
        passed = breakage.lasts;
        shared.world.mend(breakage.kind);
    }
}

/// The servers that are not ready within the time they have (PRF-9.3).
async fn are_ready(shared: &Shared) -> Vec<String> {
    let start = shared.clock.monotonic();
    let mut waited: Vec<usize> = (0..SERVERS).collect();
    loop {
        let mut left = Vec::new();
        for server in waited {
            if !shared.world.is_ready(server).await {
                left.push(server);
            }
        }
        if left.is_empty() || shared.since(start) >= SETTLES {
            return left
                .iter()
                .map(|server| format!("server {server} is not ready after 60 s"))
                .collect();
        }
        waited = left;
        shared.clock.sleep(LOOKS_EVERY).await;
    }
}

/// Everything that must hold once nothing is broken (PRF-9.3), looked at while nobody works. The
/// records looked for are those since `since`.
async fn look(shared: &Shared, administrator: &Session, since: WallTime) -> Vec<String> {
    let late = are_ready(shared).await;
    if !late.is_empty() {
        return late;
    }
    let _closed = shared.gate.write().await;
    let mut problems = shared.take_problems();
    let library = || the_same_library(shared, administrator);
    problems.extend(once_settled(shared, library).await);
    problems.extend(once_settled(shared, || the_right_sessions(shared)).await);
    let requests = shared.take_requests();
    let records = || every_record(shared, administrator, &requests, since);
    problems.extend(once_settled(shared, records).await);
    problems.extend(shared.world.verify().await);
    problems
}

/// What `look` finds wrong, looked at again until it finds nothing or the time the servers have
/// to agree has passed.
async fn once_settled<Looking: Future<Output = Vec<String>>>(
    shared: &Shared,
    look: impl Fn() -> Looking,
) -> Vec<String> {
    let start = shared.clock.monotonic();
    loop {
        let problems = look().await;
        if problems.is_empty() || shared.since(start) >= SETTLES {
            return problems;
        }
        shared.clock.sleep(LOOKS_EVERY).await;
    }
}

/// Whether every server shows the same library, and one the acts answered allow; the doubts are
/// then settled with it.
async fn the_same_library(shared: &Shared, administrator: &Session) -> Vec<String> {
    let mut first: Option<Vec<Item>> = None;
    for server in 0..SERVERS {
        let mut shown = match shared.world.library(server, administrator).await {
            Ok(shown) => shown,
            Err(code) => return vec![format!("server {server} does not list: {code:?}")],
        };
        shown.sort_by(|one, other| one.id.cmp(&other.id));
        let problems = shared.ledger(|ledger| ledger.compare(&shown));
        if !problems.is_empty() {
            return problems
                .iter()
                .map(|problem| format!("on server {server}, {problem}"))
                .collect();
        }
        if first.get_or_insert_with(|| shown.clone()) != &shown {
            return vec![format!("server {server} does not list what server 0 does")];
        }
    }
    shared.ledger(|ledger| ledger.settle(&first.unwrap_or_default()));
    Vec::new()
}

/// Whether every server honors the sessions that are alive and refuses those that ended.
async fn the_right_sessions(shared: &Shared) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, session, state) in shared.sessions() {
        let expected = match state {
            SessionState::Alive => true,
            SessionState::Ended(at) if shared.since(at) > FAILS_CLOSED => false,
            // Nobody knows, or a server may still not have heard.
            SessionState::InDoubt | SessionState::Ended(_) => continue,
        };
        let mut is_right = true;
        for server in 0..SERVERS {
            let honored = shared.world.honors(server, &session).await;
            if honored != Some(expected) {
                is_right = false;
                problems.push(format!(
                    "server {server} answers {honored:?} of the session of {name}, {state:?}"
                ));
            }
        }
        if is_right && !expected {
            shared.forget(&session);
        }
    }
    problems
}

/// Whether the activity log holds, as "done", every one of `requests` (CON-15.4).
async fn every_record(
    shared: &Shared,
    administrator: &Session,
    requests: &BTreeMap<String, String>,
    since: WallTime,
) -> Vec<String> {
    match shared.world.recorded(0, administrator, since).await {
        Ok(recorded) => requests
            .iter()
            .filter(|(request, _)| !recorded.contains(*request))
            .map(|(request, act)| format!("no record of request {request} is done: {act}"))
            .collect(),
        Err(code) => vec![format!("the activity log does not answer: {code:?}")],
    }
}
