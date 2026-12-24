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
use crate::day::day_closes;
use crate::fixed_work::fixed_work;
use crate::heaviest::heaviest_word;
use crate::library::kept;
use crate::library_data::LibraryData;
use crate::measured::Measured;
use crate::opened::{Ports, open_server};
use crate::site::Site;
use crate::store_copy::copy;
use crate::times::{Asked, at_rest, first_starts, index_starts, requests};

/// The argument of the run of a pull request.
const COUNTS: &str = "counts";

/// The items of the folder that is opened (PRF-8.4).
const LARGE_FOLDER: usize = 1_000;

/// A tenth of the data, which a pull request has the time to write: the time of the folders is
/// the square of their number, for each act of the tree writes all of it (STO-3.13).
const TENTH: DataSize = DataSize {
    people: DataSize::MEASURED.people / 10,
    shared: DataSize::MEASURED.shared / 10,
    in_each: DataSize::MEASURED.in_each,
};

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
    let only_counts = std::env::args().nth(1).is_some_and(|run| run == COUNTS);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        print("records: no runtime");
        return ExitCode::from(NOT_MEASURED);
    };
    let ended = runtime.block_on(async {
        counts().await?;
        if only_counts { Ok(()) } else { night().await }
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

/// Everything, on the whole of the data, between two times of the fixed work (PRF-8.3).
async fn night() -> Result<(), String> {
    let before = fixed_work(&SystemClock).map_err(told)?;
    whole().await?;
    let after = fixed_work(&SystemClock).map_err(told)?;
    print_all(&[Measured::fixed_work(before, after)]);
    Ok(())
}

/// The records on the whole of the data.
async fn whole() -> Result<(), String> {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let run = new_identifier(&*clock, &SystemRandomness).map_err(told)?;
    let run = format!("records-{}", run.hyphenated());
    let empty = |number: usize| {
        let folder = std::env::temp_dir()
            .join(&run)
            .join(format!("empty-{number}"));
        let store = folder.join("store");
        std::fs::create_dir_all(&store)?;
        Site::new(folder, folder_storage(&store), Arc::clone(&clock))
    };
    print_all(&[first_starts(empty).await?]);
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
    let (site, store) = filled(&run, &data, clock).await?;
    let own: &'static Arc<dyn ObjectStore> = kept(Arc::clone(&store));
    let day = day_closes(&**own, kept(SystemClock), kept(SystemRandomness)).await;
    print_all(&[day.map_err(told)?]);
    at_rest(&site, &store).await?;
    let (starts, served) = index_starts(&site, &store).await?;
    print_all(&starts);
    let asked = Asked {
        large: data.large,
        entries: data.entries,
        folders: data.folders,
        word,
    };
    requests(&site, &served, &asked, &|measured| print(&measured.line())).await
}

/// The site of the run `run`, its store holding `data`.
async fn filled(
    run: &str,
    data: &LibraryData,
    clock: Arc<dyn Clock>,
) -> Result<(Site, Arc<dyn ObjectStore>), String> {
    let (folder, storage) = places(run, "store");
    let site = Site::new(folder.clone(), storage.clone(), Arc::clone(&clock));
    let site = site.map_err(|error| error.to_string())?;
    std::fs::create_dir_all(folder.join("store")).map_err(|error| error.to_string())?;
    let ports = Ports {
        clock,
        randomness: Arc::new(SystemRandomness),
    };
    let variable = |name: &str| std::env::var(name).ok();
    let opened = open_server(&storage, &ports, &variable).await;
    let store = opened.map_err(|failed| failed.0)?.store;
    copy(data.store, &store).await.map_err(told)?;
    Ok((site, store))
}
