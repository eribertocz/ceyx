//! The row STO-12.16: two servers taking one name at once, and two folder moves that form a
//! cycle together, 1 000 times each: one wins each time (CON-16.3, CON-17.9).

use std::sync::Arc;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_library::entry::EntryChange;
use ceyx_library::folder::{TreeRequest, read_folder, run_tree_act};
use ceyx_storage::store::ObjectStore;
use tokio::task::JoinSet;

use crate::data::change_entry;
use crate::library::{LibraryServer, NoneCondemned, kept};
use crate::memory_store::MemoryStore;
use crate::people::Someone;
use crate::report::Row;
use crate::run::Run;
use crate::small::{create_folder, import, server_in_memory};
use crate::texts::Words;

/// The name of the row.
const ROW: &str = "STO-12.16";

/// How many races run: how many installations, and the races of each, one after the other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Races {
    /// The installations, all at once.
    pub(crate) installations: usize,
    /// The races of each.
    pub(crate) in_each: usize,
}

impl Races {
    /// The 1 000 races of STO-12.16. Two acts on the folder tree of one installation decide on
    /// one sequence, so the races of an installation run one after the other.
    pub(crate) const MEASURED: Self = Self {
        installations: 25,
        in_each: 40,
    };
}

/// What two servers race for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prize {
    /// One name in one folder, for two entries.
    Name,
    /// Two folders, each moved into the other.
    Cycle,
}

impl Prize {
    /// How the installations of the race are named.
    const fn name(self) -> &'static str {
        match self {
            Self::Name => "names",
            Self::Cycle => "cycles",
        }
    }

    /// The code of the one that loses.
    const fn lost(self) -> &'static str {
        match self {
            Self::Name => "CYX_LIB_NAME_TAKEN",
            Self::Cycle => "CYX_LIB_FOLDER_CYCLE",
        }
    }
}

/// What the races of an installation gave.
#[derive(Clone, Copy, Debug, Default)]
struct Won {
    /// The races with one winner, the other refused with the code of the race.
    by_one: usize,
    /// The others.
    otherwise: usize,
}

/// Writes in memory what `races` races for `prize` need, and answers the pairs of `id`s.
async fn prepare(
    run: &Run,
    prize: Prize,
    races: usize,
) -> Result<(&'static MemoryStore, Vec<[Identifier; 2]>), Failure> {
    let (store, server) = server_in_memory(run.clock, run.randomness).await?;
    let words = Words::new(run.randomness)?;
    let author = Someone::author(0);
    let mut pairs = Vec::with_capacity(races);
    for race in 0..races {
        pairs.push(match prize {
            Prize::Name => [
                import(&server, &words, &author, None).await?,
                import(&server, &words, &author, None).await?,
            ],
            Prize::Cycle => [
                create_folder(&server, &format!("Left {race}")).await?,
                create_folder(&server, &format!("Right {race}")).await?,
            ],
        });
    }
    Ok((store, pairs))
}

/// Moves `folder` into `parent` through `server`, on its state now.
async fn move_into(
    server: &LibraryServer,
    folder: &Identifier,
    parent: &Identifier,
) -> Result<(), Failure> {
    let admin = Someone::administrator();
    let requester = admin.requester(server)?;
    let read = read_folder(server.acts().reading, &requester.viewer, folder).await?;
    let request = TreeRequest::Move {
        folder: folder.clone(),
        on: read.identity,
        parent: Some(parent.clone()),
    };
    run_tree_act(server.acts(), &requester, &request)
        .await
        .map(|_| ())
}

/// Takes `prize` through `server` for the first of `pair`, against the second.
async fn take(
    server: &LibraryServer,
    prize: Prize,
    [mine, other]: [&Identifier; 2],
    race: usize,
) -> Result<(), Failure> {
    match prize {
        Prize::Name => {
            let change = EntryChange::Rename {
                name: format!("One name {race}"),
                description: None,
            };
            change_entry(server, &Someone::author(0), mine, change).await
        }
        Prize::Cycle => move_into(server, mine, other).await,
    }
}

/// Runs the races for `prize` of one installation, `pairs`, between two servers of it.
async fn race_in(
    run: Run,
    installation: Arc<dyn ObjectStore>,
    prize: Prize,
    pairs: Vec<[Identifier; 2]>,
) -> Result<Won, Failure> {
    let mut servers = Vec::with_capacity(2);
    for _ in 0..2 {
        let store = run.server_store(&installation);
        let none = kept(NoneCondemned);
        servers.push(LibraryServer::start(store, run.clock, run.randomness, none).await?);
    }
    let [one, two] = &servers[..] else {
        return Err(Failure::internal());
    };
    let mut won = Won::default();
    for (race, [left, right]) in pairs.iter().enumerate() {
        let (first, second) = tokio::join!(
            take(one, prize, [left, right], race),
            take(two, prize, [right, left], race),
        );
        match (first, second) {
            (Ok(()), Err(lost)) | (Err(lost), Ok(())) if lost.code_text() == prize.lost() => {
                won.by_one += 1;
            }
            _ => won.otherwise += 1,
        }
    }
    Ok(won)
}

/// Runs `races` for `prize`, every installation at once.
async fn race(run: &Run, prize: Prize, races: Races) -> Result<Won, Failure> {
    let (written, pairs) = prepare(run, prize, races.in_each).await?;
    let mut installations = JoinSet::new();
    for number in 0..races.installations {
        let installation = run.installation(&format!("{}-{number}", prize.name()));
        run.copy(written.copy()?, &installation).await?;
        installations.spawn(race_in(run.clone(), installation, prize, pairs.clone()));
    }
    let mut won = Won::default();
    while let Some(ended) = installations.join_next().await {
        let ended = ended.map_err(|_| Failure::internal())??;
        won.by_one += ended.by_one;
        won.otherwise += ended.otherwise;
    }
    Ok(won)
}

/// The row STO-12.16, of `races` of each kind.
pub(crate) async fn measure_races(run: &Run, races: Races) -> Row {
    let (names, cycles) = tokio::join!(
        race(run, Prize::Name, races),
        race(run, Prize::Cycle, races)
    );
    let (names, cycles) = match (names, cycles) {
        (Ok(names), Ok(cycles)) => (names, cycles),
        (Err(failure), _) | (_, Err(failure)) => return Row::unmeasured(ROW, &failure),
    };
    let mut failures = Vec::new();
    let every = races.installations * races.in_each;
    if names.by_one != every || cycles.by_one != every {
        failures.push("one wins each time".to_owned());
    }
    let measured = format!(
        "one name taken at once {every} times: one winner {} times, otherwise {}; two moves forming a cycle {every} times: one winner {} times, otherwise {}",
        names.by_one, names.otherwise, cycles.by_one, cycles.otherwise,
    );
    Row::new(ROW, measured, failures)
}
