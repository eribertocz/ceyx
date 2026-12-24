//! The times of the records (PRF-8.4), asked of a running server as a browser asks: each value
//! the median of 5 runs (PRF-8.3), and each run of requests its 95th percentile. The programs are
//! measured in turns, each run on a server of its own; one server runs at a time, so that none
//! works while another is timed.

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_http_client::Method;
use ceyx_storage::store::ObjectStore;

use crate::installation::configuration::ADMINISTRATORS;
use crate::installation::json::{library_request, with_text};
use crate::measured::{Measured, REQUESTS, measurer, median, percentile_95};
use crate::people::{TEAMS, team};
use crate::person::Person;
use crate::programs::{Program, Turn, in_turns};
use crate::run::print;
use crate::site::Site;

/// The starts of a run on an empty folder, whose time is their 95th percentile, as its bound is
/// (PRF-8.4): they fall in two groups, and the median of a few falls in one or the other by chance.
const STARTS: usize = 20;

/// The steps of the snapshots (STO-5.5): without them, a server builds its index again.
const SNAPSHOTS: &str = "work/snapshots/";

/// How long a server that is ready may take to write a snapshot. It looks every 30 seconds, and
/// takes the turn of the activity log first (CON-53.4).
const SNAPSHOT_WAIT: Duration = Duration::from_mins(10);

/// How often a snapshot is looked for.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// What the requests ask for.
pub(crate) struct Asked {
    /// The folder of 1 000 items.
    pub(crate) large: Identifier,
    /// Items to act on; each act has one of its own.
    pub(crate) entries: Vec<Identifier>,
    /// Folders to share and to move items into.
    pub(crate) folders: Vec<Identifier>,
    /// The word of the heaviest search.
    pub(crate) word: String,
}

/// The times of the record `name` of each of `programs`, whose runs are `runs`, in their order.
fn of_each(programs: &[Program], name: &'static str, runs: &[Vec<Duration>]) -> Vec<Measured> {
    let each = programs.iter().zip(runs);
    each.map(|(program, runs)| Measured::times(program, name, runs))
        .collect()
}

/// The time a server of each of `programs` needs to be ready on an empty folder, `STARTS` times in
/// each run, each on a folder of its own that `site` gives for a number. The median of the starts
/// is told beside it and compared with nothing: a 95th percentile does not show how many starts
/// are slow.
///
/// # Errors
///
/// Why a server did not start.
pub(crate) async fn first_starts(
    programs: &[Program],
    site: impl Fn(usize) -> std::io::Result<Site>,
) -> Result<Vec<Measured>, String> {
    let runs = in_turns(programs, async |turn| {
        let mut starts = Vec::with_capacity(STARTS);
        for start in 0..STARTS {
            let site = site(turn.number * STARTS + start).map_err(|error| error.to_string())?;
            starts.push(site.serve(turn.program).await?.ready_after);
        }
        print(&format!(
            "run {} of {}start.empty: the median of its {STARTS} starts is {} ms",
            turn.number + 1,
            turn.program.prefix(),
            median(&starts).as_millis()
        ));
        Ok(percentile_95(starts))
    });
    Ok(of_each(programs, "start.empty", &runs.await?))
}

/// The code of `failure`.
fn told(failure: Failure) -> String {
    failure.code_text().to_owned()
}

/// Removes every snapshot of `store`, so that the next server builds its index again.
async fn without_snapshots(store: &dyn ObjectStore) -> Result<(), String> {
    for name in store.list(SNAPSHOTS).await.map_err(told)? {
        store.delete(&name).await.map_err(told)?;
    }
    Ok(())
}

/// Waits until a server of `site` that runs wrote a snapshot in `store`, as long as one may take,
/// and tells when none did. What is measured next is then what an installation without one gives:
/// a start as slow as that is a value to publish, never one to leave out (PRF-8.6).
///
/// # Errors
///
/// The code of a failure of the store.
async fn snapshot_written(site: &Site, store: &dyn ObjectStore) -> Result<(), String> {
    let start = site.now();
    while store.list(SNAPSHOTS).await.map_err(told)?.is_empty() {
        if site.since(start) > SNAPSHOT_WAIT {
            print("no server wrote a snapshot: what follows is measured without one");
            return Ok(());
        }
        site.wait(LOOK_EVERY).await;
    }
    Ok(())
}

/// Leaves the installation of `site` as one at rest, with a snapshot when a server of `program`
/// writes one: no time measured after holds the work a server does once.
///
/// # Errors
///
/// Why a server did not start, or the failure of the store.
pub(crate) async fn at_rest(
    program: &Program,
    site: &Site,
    store: &Arc<dyn ObjectStore>,
) -> Result<(), String> {
    let _server = site.serve(program).await?;
    snapshot_written(site, &**store).await
}

/// The time the index needs to load at the start of a server of `site` of each of `programs`,
/// without a snapshot and with one (STO-12.7).
///
/// # Errors
///
/// Why a server did not start, or the failure of the store.
pub(crate) async fn index_starts(
    programs: &[Program],
    site: &Site,
    store: &Arc<dyn ObjectStore>,
) -> Result<Vec<Measured>, String> {
    let without = in_turns(programs, async |turn| {
        without_snapshots(&**store).await?;
        Ok(site.serve(turn.program).await?.ready_after)
    });
    let without = without.await?;
    let new = programs.last().ok_or("no program")?;
    at_rest(new, site, store).await?;
    let with = in_turns(programs, async |turn| {
        Ok(site.serve(turn.program).await?.ready_after)
    });
    let mut measured = of_each(programs, "start.index_without_snapshot", &without);
    measured.extend(of_each(programs, "start.index_with_snapshot", &with.await?));
    Ok(measured)
}

/// What a person asks of a server, one for each record.
#[derive(Clone, Copy, Debug)]
enum Request {
    /// The first page of the folder of 1 000 items.
    Folder,
    /// The heaviest search.
    Search,
    /// A page of the activity log.
    Activity,
    /// An item renamed.
    Rename,
    /// An item moved.
    Move,
    /// A folder shared.
    Share,
}

impl Request {
    /// What a person reads.
    const READS: [Self; 3] = [Self::Folder, Self::Search, Self::Activity];

    /// What they change.
    const ACTS: [Self; 3] = [Self::Rename, Self::Move, Self::Share];

    /// The name of its record.
    fn name(self) -> &'static str {
        match self {
            Self::Folder => "folder.first_page",
            Self::Search => "search.heaviest",
            Self::Activity => "activity.page",
            Self::Rename => "act.rename",
            Self::Move => "act.move",
            Self::Share => "act.share",
        }
    }

    /// The time `person` waits for it; each act has a `number` of its own, by which it finds the
    /// item it changes.
    async fn ask(
        self,
        person: &Person<'_>,
        asked: &Asked,
        number: usize,
    ) -> Result<Duration, String> {
        match self {
            Self::Folder => {
                let path = format!("/entries?folder={}&limit=200", asked.large.as_str());
                person.read(Method::Get, &path, None, 200).await
            }
            Self::Search => {
                let word = vec![with_text("text", &asked.word)];
                let body = library_request("search", word);
                person.read(Method::Post, "/search", Some(body), 50).await
            }
            Self::Activity => {
                let path = "/activity?limit=200";
                person.read(Method::Get, path, None, 200).await
            }
            Self::Rename => {
                let name = with_text("name", &format!("Measured {number}"));
                person
                    .act(&asked.entry(number)?, "rename", vec![name])
                    .await
            }
            Self::Move => {
                let into = with_text("folder", asked.folder(number)?);
                person.act(&asked.entry(number)?, "move", vec![into]).await
            }
            Self::Share => {
                let path = format!("/folders/{}", asked.folder(number)?);
                let grants = vec![grants_of(number)];
                person.act(&path, "set_grants", grants).await
            }
        }
    }
}

impl Asked {
    /// The path of the item of the act `number`.
    fn entry(&self, number: usize) -> Result<String, String> {
        let entry = self.entries.get(number).ok_or("too few items")?;
        Ok(format!("/entries/{}", entry.as_str()))
    }

    /// The folder of the act `number`.
    fn folder(&self, number: usize) -> Result<&str, String> {
        let folder = self.folders.get(number % self.folders.len().max(1));
        folder.map(Identifier::as_str).ok_or("no folder".to_owned())
    }
}

/// One run of each of `requests` at a server of `site` of the program of `turn`, on its own: the
/// 95th percentile of each. The run is told as it ends, with the longest of all, which a percentile
/// hides.
async fn run_of(
    requests: &[Request],
    site: &Site,
    asked: &Asked,
    turn: Turn<'_>,
) -> Result<Vec<Duration>, String> {
    let served = site.serve(turn.program).await?;
    let mut run = Vec::with_capacity(requests.len());
    for request in requests {
        let browser = &served.browser;
        let measurer = measurer(request.name());
        let session = browser.sign_in(&measurer, &[ADMINISTRATORS]);
        let person = Person {
            site,
            browser,
            session: session.await.ok_or("the administrator could not sign in")?,
        };
        let mut times = Vec::with_capacity(REQUESTS);
        for number in 0..REQUESTS {
            let number = turn.number * REQUESTS + number;
            times.push(request.ask(&person, asked, number).await?);
        }
        let longest = times.iter().max().copied().unwrap_or_default();
        let value = percentile_95(times);
        print(&format!(
            "run {} of {}{}: {} ms, the longest {} ms",
            turn.number + 1,
            turn.program.prefix(),
            request.name(),
            value.as_millis(),
            longest.as_millis()
        ));
        run.push(value);
    }
    Ok(run)
}

/// Measures what a person asks of a server of `site` of each of `programs`: every run of what they
/// read, and only then what they change. An act adds to the log of the day, which a read of it
/// feels, so reads between acts would find another log in each run, and each program its own.
///
/// # Errors
///
/// Why a server did not start, or what was not answered as it must be.
pub(crate) async fn requests(
    programs: &[Program],
    site: &Site,
    asked: &Asked,
) -> Result<Vec<Measured>, String> {
    let mut measured = Vec::new();
    for requests in [Request::READS, Request::ACTS] {
        let runs = in_turns(programs, async |turn| {
            run_of(&requests, site, asked, turn).await
        });
        let runs = runs.await?;
        for (place, request) in requests.into_iter().enumerate() {
            let own = |runs: &Vec<Vec<Duration>>| {
                let runs = runs.iter();
                runs.filter_map(|run| run.get(place).copied()).collect()
            };
            let own: Vec<Vec<Duration>> = runs.iter().map(own).collect();
            measured.extend(of_each(programs, request.name(), &own));
        }
    }
    Ok(measured)
}

/// The member `grants` of the request `number`: one grant, to a team.
fn grants_of(number: usize) -> (String, ceyx_contracts::document::Node) {
    use ceyx_contracts::document::Node;
    let grant = vec![
        with_text("group", &team(number % TEAMS)),
        with_text("level", "view"),
    ];
    ("grants".to_owned(), Node::List(vec![Node::Object(grant)]))
}
