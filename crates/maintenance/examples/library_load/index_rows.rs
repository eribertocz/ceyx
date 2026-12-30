//! The rows STO-12.5 and STO-12.6: lists of a folder and searches answered from the index, by a
//! reader and by an administrator in turn, and the memory of the index.

use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_index::library::{
    CatalogItems, FoundEntry, Freshness, LibraryIndex, SEARCH_PAGE, Search, SearchQuery,
};
use ceyx_library::entry::{
    ListFilter, ListOrder, ListPage, ListViewer, list_entries, search_entries,
};
use ceyx_roles::{Role, RoleGrants};
use ceyx_storage::sequence::SequenceName;
use ceyx_text::collation::{Collation, InterfaceLanguage};

use crate::items::ItemSize;
use crate::people::{Someone, team};
use crate::report::Row;
use crate::run::{Run, percentile};
use crate::seeded::below;
use crate::texts::Words;

/// The bound of a list at the 95th percentile (STO-12.5).
const LIST_BOUND: Duration = Duration::from_millis(100);

/// The bound of a search at the 95th percentile (STO-12.5).
const SEARCH_BOUND: Duration = Duration::from_millis(200);

/// The page a person receives: the first, with the most entries of a page (CON-16.4).
const FIRST_PAGE: ListPage<'static> = ListPage {
    after: None,
    limit: SEARCH_PAGE,
};

/// The bytes of a mebibyte.
const MEBIBYTE: u64 = 1 << 20;

/// An index that is up to date.
struct UpToDate;

impl Freshness for UpToDate {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// What the lists and the searches read.
pub(crate) struct Asked<'a> {
    /// The index.
    pub(crate) index: &'a LibraryIndex,
    /// The roles of groups.
    pub(crate) roles: &'a RoleGrants,
    /// The folders listed.
    pub(crate) folders: &'a [Identifier],
    /// The words searched.
    pub(crate) words: &'a Words,
    /// How many lists, and how many searches.
    pub(crate) times: usize,
}

/// The time each list and each search took, in increasing order, and how many entries the
/// searches found, in increasing order.
#[derive(Default)]
struct Answered {
    /// The lists.
    lists: Vec<Duration>,
    /// The searches.
    searches: Vec<Duration>,
    /// The entries of each search.
    found: Vec<usize>,
}

/// Lists folders and searches words, drawn from the randomness of `run`.
fn ask(run: &Run, asked: &Asked<'_>) -> Result<Answered, Failure> {
    // A reader who sees two of the ten top folders and one folder of the second level.
    let groups = ["staff".to_owned(), team(0), team(4), team(31)];
    let people = [
        Someone::new("rui", Role::Reader, &groups),
        Someone::administrator(),
    ];
    let collation = Collation::of(InterfaceLanguage::English)?;
    let index: (&LibraryIndex, &dyn Freshness) = (asked.index, &UpToDate);
    let mut answered = Answered::default();
    for person in people.iter().cycle().take(asked.times) {
        let folder = asked
            .folders
            .get(below(run.randomness, asked.folders.len())?);
        let query = SearchQuery::new(asked.words.one(run.randomness)?);
        let start = run.clock.monotonic();
        let viewer = ListViewer::new(person.asker(), asked.roles, asked.index, &UpToDate)?;
        let filter = ListFilter {
            folder: folder.cloned(),
            kind: None,
            trash: false,
        };
        let order = ListOrder::Name;
        list_entries(index, &viewer, &filter, (order, &collation), FIRST_PAGE)?;
        answered.lists.push(run.since(start));
        let start = run.clock.monotonic();
        let viewer = ListViewer::new(person.asker(), asked.roles, asked.index, &UpToDate)?;
        let query = query.ok_or_else(Failure::internal)?;
        let named = CatalogItems::default();
        let search = Search {
            query: &query,
            named: &named,
        };
        search_entries(index, &viewer, search, None, &collation, FIRST_PAGE)?;
        answered.searches.push(run.since(start));
        let mut found: Vec<FoundEntry> = Vec::new();
        asked
            .index
            .search_found(&UpToDate, &viewer, search, &mut found)?;
        answered.found.push(found.len());
    }
    answered.lists.sort_unstable();
    answered.searches.sort_unstable();
    answered.found.sort_unstable();
    Ok(answered)
}

/// What `times` answers took, as the report writes it.
fn written(what: &str, times: &[Duration]) -> String {
    format!(
        "{what} p95 {:.2} ms, most {:.2} ms",
        percentile(times, 95).as_secs_f64() * 1_000.0,
        percentile(times, 100).as_secs_f64() * 1_000.0,
    )
}

/// The row STO-12.5 on the data of `size`. `requests` gives the storage requests of the server
/// so far.
pub(crate) fn list_and_search(
    run: &Run,
    asked: &Asked<'_>,
    size: ItemSize,
    requests: &dyn Fn() -> u64,
) -> Row {
    let name = format!("STO-12.5 {}", size.name());
    let before = requests();
    let answered = match ask(run, asked) {
        Ok(answered) => answered,
        Err(failure) => return Row::unmeasured(&name, &failure),
    };
    let requests = requests() - before;
    let mut failures = Vec::new();
    if percentile(&answered.lists, 95) >= LIST_BOUND {
        failures.push("a list under 100 ms at the 95th percentile".to_owned());
    }
    if percentile(&answered.searches, 95) >= SEARCH_BOUND {
        failures.push("a search under 200 ms at the 95th percentile".to_owned());
    }
    if requests > 0 {
        failures.push("no storage request".to_owned());
    }
    let measured = format!(
        "{} times: {}; {}, of a page of at most {} matches; {requests} storage requests",
        asked.times,
        written("a list", &answered.lists),
        written("a search", &answered.searches),
        answered.found.last().copied().unwrap_or_default(),
    );
    Row::new(&name, measured, failures)
}

/// The row STO-12.6 on the data of `size`: the count of `index` against its bound, with the peak
/// resident memory of the process `before` the data was loaded and `after` (STO-12.22).
pub(crate) fn memory(
    index: &LibraryIndex,
    size: ItemSize,
    before: Option<u64>,
    after: Option<u64>,
) -> Row {
    let name = format!("STO-12.6 {}", size.name());
    let bytes = match index.memory_bytes() {
        Ok(bytes) => bytes,
        Err(failure) => return Row::unmeasured(&name, &failure),
    };
    let bound = match size {
        ItemSize::Reference => 512 * MEBIBYTE,
        ItemSize::Largest => 2_048 * MEBIBYTE,
    };
    let failures = if bytes > bound {
        vec![format!("at most {} MiB", bound / MEBIBYTE)]
    } else {
        Vec::new()
    };
    let measured = format!(
        "{} MiB counted; peak resident memory of the process {} before the data was loaded, {} after",
        bytes / MEBIBYTE,
        crate::memory::written(before),
        crate::memory::written(after),
    );
    Row::new(&name, measured, failures)
}
