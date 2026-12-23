//! The times of the records (PRF-8.4), asked of a running server as a browser asks: each value
//! the median of 5 runs (PRF-8.3), and each run of requests its 95th percentile.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_http_client::Method;
use ceyx_storage::store::ObjectStore;

use crate::installation::browser::{Answer, Browser};
use crate::installation::configuration::ADMINISTRATORS;
use crate::installation::json::{library_request, list, member, text, with_text};
use crate::installation::session::Session;
use crate::measured::{Measured, RUNS, percentile_95};
use crate::people::{TEAMS, team};
use crate::run::print;
use crate::site::{Served, Site};

/// The requests of a run.
const REQUESTS: usize = 100;

/// The steps of the snapshots (STO-5.5): without them, a server builds its index again.
const SNAPSHOTS: &str = "work/snapshots/";

/// How long a server that is ready may take to write a snapshot. It looks every 30 seconds, and
/// takes the turn of the activity log first (CON-53.4).
const SNAPSHOT_WAIT: Duration = Duration::from_mins(10);

/// How often a snapshot is looked for.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// The media type of a request.
const JSON: &str = "application/json";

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

/// The time a server needs to be ready on an empty folder, `RUNS` times, each on a folder of its
/// own that `site` gives.
///
/// # Errors
///
/// Why a server did not start.
pub(crate) async fn first_starts(
    site: impl Fn(usize) -> std::io::Result<Site>,
) -> Result<Measured, String> {
    let mut runs = Vec::with_capacity(RUNS);
    for run in 0..RUNS {
        let site = site(run).map_err(|error| error.to_string())?;
        runs.push(site.serve().await?.ready_after);
    }
    Ok(Measured::times("start.empty", &runs))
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

/// Leaves the installation of `site` as one at rest, with a snapshot when it writes one: no
/// time measured after holds the work a server does once.
///
/// # Errors
///
/// Why a server did not start, or the failure of the store.
pub(crate) async fn at_rest(site: &Site, store: &Arc<dyn ObjectStore>) -> Result<(), String> {
    let _server = site.serve().await?;
    snapshot_written(site, &**store).await
}

/// The time the index needs to load at the start of a server of `site`, without a snapshot and
/// with one (STO-12.7); and the last server, which goes on.
///
/// # Errors
///
/// Why a server did not start, or the failure of the store.
pub(crate) async fn index_starts(
    site: &Site,
    store: &Arc<dyn ObjectStore>,
) -> Result<([Measured; 2], Served), String> {
    let mut without = Vec::with_capacity(RUNS);
    let mut with = Vec::with_capacity(RUNS);
    let mut last = None;
    for _ in 0..RUNS {
        drop(last.take());
        without_snapshots(&**store).await?;
        let served = site.serve().await?;
        without.push(served.ready_after);
        last = Some(served);
    }
    snapshot_written(site, &**store).await?;
    for _ in 0..RUNS {
        drop(last.take());
        let served = site.serve().await?;
        with.push(served.ready_after);
        last = Some(served);
    }
    let measured = [
        Measured::times("start.index_without_snapshot", &without),
        Measured::times("start.index_with_snapshot", &with),
    ];
    Ok((measured, last.ok_or("no run")?))
}

/// The administrator at a server, whose requests are timed.
struct Person<'a> {
    /// The site.
    site: &'a Site,
    /// The browser.
    browser: &'a Browser,
    /// The session.
    session: Session,
}

impl Person<'_> {
    /// The answer to a request, and the time it took. An answer that is not "done" is an error:
    /// a time of something else is never a record.
    async fn timed(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<(Answer, Duration), String> {
        let start = self.site.now();
        let body = body.map(|body| (JSON, body));
        let answer = self.browser.ask(method, path, &self.session, body).await;
        let took = self.site.since(start);
        match answer {
            Ok(answer) if answer.is_done() => Ok((answer, took)),
            Ok(answer) => Err(format!("{path} answered {}", answer.code())),
            Err(silence) => Err(format!("{path}: {silence:?}")),
        }
    }

    /// The time of a read that must hold at least `least` items.
    async fn read(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        least: usize,
    ) -> Result<Duration, String> {
        let (answer, took) = self.timed(method, path, body).await?;
        let page = answer.json().ok_or("an answer that is no page")?;
        let items = list(&page, "items").len();
        if items < least {
            return Err(format!("{path} answered {items} items, not {least}"));
        }
        Ok(took)
    }

    /// The time of the act `request` of the item at `path`, on its state now, with `members`.
    async fn act(
        &self,
        path: &str,
        request: &str,
        members: Vec<(String, ceyx_contracts::document::Node)>,
    ) -> Result<Duration, String> {
        let (item, _) = self.timed(Method::Get, path, None).await?;
        let item = item.json().ok_or("an answer that is no item")?;
        let mut all = vec![with_text("on", text(&item, "identity").unwrap_or_default())];
        all.extend(members);
        let body = library_request(request, all);
        let (after, took) = self
            .timed(Method::Post, &format!("{path}/acts"), Some(body))
            .await?;
        let is_item = after
            .json()
            .is_some_and(|item| member(&item, "id").is_some());
        is_item.then_some(took).ok_or("no item answered".to_owned())
    }
}

/// The record `name` of `RUNS` runs of `REQUESTS` requests each; `ask` makes the request of a
/// number, each number once.
async fn runs_of<Asking: Future<Output = Result<Duration, String>>>(
    name: &'static str,
    ask: impl Fn(usize) -> Asking,
) -> Result<Measured, String> {
    let mut runs = Vec::with_capacity(RUNS);
    for run in 0..RUNS {
        let mut times = Vec::with_capacity(REQUESTS);
        for request in 0..REQUESTS {
            times.push(ask(run * REQUESTS + request).await?);
        }
        runs.push(percentile_95(times));
    }
    Ok(Measured::times(name, &runs))
}

/// Measures what a person asks of the server `served` of `site`, what they read and then what
/// they change, and gives each value to `tell` as soon as it has it.
///
/// # Errors
///
/// What was not answered as it must be.
pub(crate) async fn requests(
    site: &Site,
    served: &Served,
    asked: &Asked,
    tell: &(dyn Fn(&Measured) + Sync),
) -> Result<(), String> {
    let session = served.browser.sign_in("measurer", &[ADMINISTRATORS]).await;
    let person = Person {
        site,
        browser: &served.browser,
        session: session.ok_or("the administrator could not sign in")?,
    };
    reads(&person, asked, tell).await?;
    acts(&person, asked, tell).await
}

/// Measures what `person` reads.
async fn reads(
    person: &Person<'_>,
    asked: &Asked,
    tell: &(dyn Fn(&Measured) + Sync),
) -> Result<(), String> {
    let folder = format!("/entries?folder={}&limit=200", asked.large.as_str());
    let folder = runs_of("folder.first_page", |_| {
        person.read(Method::Get, &folder, None, 200)
    });
    tell(&folder.await?);
    let search = runs_of("search.heaviest", |_| {
        let word = vec![with_text("text", &asked.word)];
        let body = library_request("search", word);
        person.read(Method::Post, "/search", Some(body), 50)
    });
    tell(&search.await?);
    let activity = runs_of("activity.page", |_| {
        person.read(Method::Get, "/activity?limit=200", None, 200)
    });
    tell(&activity.await?);
    Ok(())
}

/// Measures what `person` changes: an item renamed and moved, and a folder shared.
async fn acts(
    person: &Person<'_>,
    asked: &Asked,
    tell: &(dyn Fn(&Measured) + Sync),
) -> Result<(), String> {
    let entry = |number: usize| -> Result<String, String> {
        let entry = asked.entries.get(number).ok_or("too few items")?;
        Ok(format!("/entries/{}", entry.as_str()))
    };
    let folder = |number: usize| {
        let folder = asked.folders.get(number % asked.folders.len().max(1));
        folder.map(Identifier::as_str).ok_or("no folder".to_owned())
    };
    let (entry, folder) = (&entry, &folder);
    let rename = runs_of("act.rename", |number| async move {
        let name = with_text("name", &format!("Measured {number}"));
        person.act(&entry(number)?, "rename", vec![name]).await
    });
    tell(&rename.await?);
    let moved = runs_of("act.move", |number| async move {
        let into = with_text("folder", folder(number)?);
        person.act(&entry(number)?, "move", vec![into]).await
    });
    tell(&moved.await?);
    let share = runs_of("act.share", |number| async move {
        let path = format!("/folders/{}", folder(number)?);
        person
            .act(&path, "set_grants", vec![grants_of(number)])
            .await
    });
    tell(&share.await?);
    Ok(())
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
