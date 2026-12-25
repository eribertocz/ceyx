//! The runs of the program: the counts of a pull request, or everything, as a night measures it.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, SystemClock, new_identifier};
use ceyx_contracts::error::Failure;
use ceyx_crypto::SystemRandomness;
use ceyx_index::library::LibraryIndex;
use ceyx_storage::store::ObjectStore;

use crate::counts::{count_requests, memory_per_item};
use crate::data::DataSize;
use crate::day::{Before, DAY_CLOSE, close_day, printed_time};
use crate::heaviest::heaviest_word;
use crate::library::kept;
use crate::library_data::LibraryData;
use crate::measured::{Measured, RUNS};
use crate::opened::{Ports, open_server};
use crate::programs::{Program, in_turns, programs, side_by_side};
use crate::site::Site;
use crate::store_copy::copy;
use crate::times::{Asked, at_rest, first_starts, index_starts, requests};

/// The argument of the run of a pull request.
const COUNTS: &str = "counts";

/// The argument of a program asked for the close of a day alone, before the path of the file that
/// holds the table `storage` of the store.
const DAY: &str = "day";

/// The items of the folder that is opened (PRF-8.4).
const LARGE_FOLDER: usize = 1_000;

/// A tenth of the data, which a pull request has the time to write: the time of the folders is
/// the square of their number, for each act of the tree writes all of it (STO-3.13).
const TENTH: DataSize = DataSize {
    people: DataSize::MEASURED.people / 10,
    shared: DataSize::MEASURED.shared / 10,
    in_each: DataSize::MEASURED.in_each,
};

/// The variable that holds the path of the executable of the reference, as the job `records`
/// builds it. Without it only this program is measured (PRF-8.2).
const REFERENCE: &str = "CEYX_LOAD_REFERENCE";

/// The exit code of a measurement that could not be made.
const NOT_MEASURED: u8 = 2;

/// The variables of an S3-compatible store: its endpoint and its bucket.
const STORE: [&str; 2] = ["CEYX_LOAD_ENDPOINT", "CEYX_LOAD_BUCKET"];

/// Prints `line`.
pub(crate) fn print(line: &str) {
    // A line that cannot be printed is one the check does not find, and it fails.
    let _ = writeln!(std::io::stdout().lock(), "{line}");
}

/// Prints each of `measured`.
fn print_all(measured: &[Measured]) {
    for each in measured {
        print(&each.line());
    }
}

/// The code of `failure`, as an error of the program.
fn told(failure: Failure) -> String {
    failure.code_text().to_owned()
}

/// Measures what the arguments ask, and prints it.
pub(crate) fn records() -> ExitCode {
    let asked = std::env::args().nth(1).unwrap_or_default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        print("records: no runtime");
        return ExitCode::from(NOT_MEASURED);
    };
    let ended = runtime.block_on(async {
        match asked.as_str() {
            DAY => day().await,
            COUNTS => counts().await,
            _ => {
                counts().await?;
                whole().await
            }
        }
    });
    match ended {
        Ok(()) => ExitCode::SUCCESS,
        Err(wrong) => {
            print(&format!("records: {wrong}"));
            ExitCode::from(NOT_MEASURED)
        }
    }
}

/// The counts, on a tenth of the data.
async fn counts() -> Result<(), String> {
    let data = LibraryData::of(TENTH, LARGE_FOLDER).await.map_err(told)?;
    let index = LibraryIndex::new();
    let rebuilt = index.rebuild(data.store, data.server.forms).await;
    rebuilt.map_err(told)?;
    let memory = memory_per_item("tenth.index.memory_per_item", &data, &index);
    print_all(&[memory.map_err(told)?]);
    print_all(&count_requests(&data).await.map_err(told)?);
    Ok(())
}

/// The folder of the files of the run, and the table `storage` of a store under `name`: the one
/// of the environment, or a folder there.
fn places(run: &str, name: &str) -> (PathBuf, String) {
    let folder = std::env::temp_dir().join(run);
    let [endpoint, bucket] = STORE.map(|name| std::env::var(name).ok());
    let storage = match (endpoint, bucket) {
        (Some(endpoint), Some(bucket)) => format!(
            "[storage]\nendpoint = '{endpoint}'\nbucket = '{bucket}'\nprefix = '{run}-{name}'\n\
             addressing = \"path\"\n"
        ),
        _ => folder_storage(&folder.join(name)),
    };
    (folder, storage)
}

/// The table `storage` of the local folder `store`.
fn folder_storage(store: &std::path::Path) -> String {
    format!("[storage]\nfolder = '{}'\n", store.display())
}

/// Closes the day of the store that the file of the second argument names, and prints the time.
async fn day() -> Result<(), String> {
    let file = std::env::args_os().nth(2).ok_or("no file of a store")?;
    let storage = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
    let store: &'static Arc<dyn ObjectStore> = kept(open(&storage, Arc::new(SystemClock)).await?);
    let took = close_day(&**store, kept(SystemClock), kept(SystemRandomness)).await;
    let new = Program::New(std::path::PathBuf::new());
    print_all(&[Measured::times(&new, DAY_CLOSE, &[took.map_err(told)?])]);
    Ok(())
}

/// The time each of `programs` needs to close the day of `store`, whose table `storage` is
/// written in `folder` for them. What each wrote is removed before the next, and what the last
/// wrote stays.
async fn day_closes(
    programs: &[Program],
    folder: &std::path::Path,
    storage: &str,
    store: &dyn ObjectStore,
) -> Result<Vec<Measured>, String> {
    let file = folder.join("store.toml");
    std::fs::write(&file, storage).map_err(|error| error.to_string())?;
    let before = Before::of(store).await.map_err(told)?;
    let runs = in_turns(programs, RUNS, async |turn| {
        if turn.number > 0 {
            before.restore(store).await.map_err(told)?;
        }
        let mut command = std::process::Command::new(turn.program.executable());
        command.arg(DAY).arg(&file);
        let ended = tokio::task::spawn_blocking(move || command.output()).await;
        let output = ended.map_err(|error| error.to_string())?;
        let output = output.map_err(|error| error.to_string())?;
        let printed = String::from_utf8_lossy(&output.stdout);
        printed_time(&printed).ok_or_else(|| format!("{DAY_CLOSE}: {}", printed.trim_end()))
    });
    let runs = runs.await?;
    let each = programs.iter().zip(&runs);
    Ok(each
        .map(|(program, runs)| Measured::times(program, DAY_CLOSE, runs))
        .collect())
}

/// The records on the whole of the data, each time of every program, in turns.
async fn whole() -> Result<(), String> {
    let programs = programs(std::env::var_os(REFERENCE).map(PathBuf::from))?;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let run = new_identifier(&*clock, &SystemRandomness).map_err(told)?;
    let run = format!("records-{}", run.hyphenated());
    let folder = std::env::temp_dir().join(&run).join("programs");
    let programs = side_by_side(programs, &folder).map_err(|error| error.to_string())?;
    let empty = |number: usize| {
        let folder = std::env::temp_dir()
            .join(&run)
            .join(format!("empty-{number}"));
        let store = folder.join("store");
        std::fs::create_dir_all(&store)?;
        Site::new(folder, folder_storage(&store), Arc::clone(&clock))
    };
    print_all(&first_starts(&programs, empty).await?);
    let data = LibraryData::of(DataSize::MEASURED, LARGE_FOLDER).await;
    let data = data.map_err(told)?;
    let index = LibraryIndex::new();
    let rebuilt = index.rebuild(data.store, data.server.forms).await;
    rebuilt.map_err(told)?;
    let memory = memory_per_item("index.memory_per_item", &data, &index);
    print_all(&[memory.map_err(told)?]);
    let (word, found) = heaviest_word(&data, &index).map_err(told)?;
    print(&format!("the heaviest search finds {found} items"));
    drop(index);
    let (folder, storage) = places(&run, "store");
    let (site, store) = filled(&folder, &storage, &data, clock).await?;
    print_all(&day_closes(&programs, &folder, &storage, &*store).await?);
    let new = programs.last().ok_or("no program")?;
    at_rest(new, &site, &store).await?;
    print_all(&index_starts(&programs, &site, &store).await?);
    let asked = Asked {
        large: data.large,
        entries: data.entries,
        folders: data.folders,
        word,
    };
    print_all(&requests(&programs, &site, &asked).await?);
    Ok(())
}

/// The store of the table `storage`, opened and proved.
async fn open(storage: &str, clock: Arc<dyn Clock>) -> Result<Arc<dyn ObjectStore>, String> {
    let ports = Ports {
        clock,
        randomness: Arc::new(SystemRandomness),
    };
    let variable = |name: &str| std::env::var(name).ok();
    let opened = open_server(storage, &ports, &variable).await;
    Ok(opened.map_err(|failed| failed.0)?.store)
}

/// The site whose files are in `folder` and whose store, that of the table `storage`, holds
/// `data`.
async fn filled(
    folder: &std::path::Path,
    storage: &str,
    data: &LibraryData,
    clock: Arc<dyn Clock>,
) -> Result<(Site, Arc<dyn ObjectStore>), String> {
    let site = Site::new(folder.to_owned(), storage.to_owned(), Arc::clone(&clock));
    let site = site.map_err(|error| error.to_string())?;
    std::fs::create_dir_all(folder.join("store")).map_err(|error| error.to_string())?;
    let store = open(storage, clock).await?;
    copy(data.store, &store).await.map_err(told)?;
    Ok((site, store))
}
