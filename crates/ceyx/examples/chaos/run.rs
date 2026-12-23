//! A night on real servers, from the arguments and the environment to the exit code.

use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, SystemClock, new_identifier, random_bytes};
use ceyx_crypto::SystemRandomness;

use crate::night::{self, Ended};
use crate::people::{AUTHORS_AT_WORK, READER_TEAM, team};
use crate::servers::Servers;
use crate::settings::Settings;
use crate::shared::Shared;

/// The exit code of a night in which something did not hold.
const FAILED: u8 = 1;

/// The exit code of a night that could not start.
const NOT_RUN: u8 = 2;

/// Prints `line`.
fn print(line: &str) {
    // A line that cannot be printed changes nothing of the exit code, which the workflow reads.
    let _ = writeln!(std::io::stdout().lock(), "{line}");
}

/// Runs the night of the arguments.
pub(crate) fn chaos() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let settings = match Settings::read(&arguments, &|name| std::env::var(name).ok()) {
        Ok(settings) => settings,
        Err(wrong) => return not_run(&wrong),
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build();
    let Ok(runtime) = runtime else {
        return not_run("no runtime");
    };
    runtime.block_on(night_of(&settings))
}

/// Says why the night could not start.
fn not_run(wrong: &str) -> ExitCode {
    print(&format!("chaos: {wrong}"));
    ExitCode::from(NOT_RUN)
}

/// Runs the night of `settings`: its seed is drawn when they give none.
async fn night_of(settings: &Settings) -> ExitCode {
    let (clock, randomness) = (Arc::new(SystemClock), SystemRandomness);
    let drawn = random_bytes::<4>(&randomness).map(u32::from_be_bytes);
    let run = new_identifier(&*clock, &randomness);
    let (Ok(drawn), Ok(run)) = (drawn, run) else {
        return not_run("no randomness");
    };
    let seed = settings.seed.unwrap_or(u64::from(drawn));
    print(&format!("seed {seed}"));
    let prefix = format!("chaos-{}", run.hyphenated());
    let folder = std::env::temp_dir().join(&prefix);
    print(&format!("the servers print in {}", folder.display()));
    let mut teams: Vec<String> = (0..AUTHORS_AT_WORK).map(team).collect();
    teams.push(READER_TEAM.to_owned());
    let clock: Arc<dyn Clock> = clock;
    let places = (folder, prefix.as_str());
    let servers = Servers::start(settings, places, &teams, seed, Arc::clone(&clock)).await;
    let servers = match servers {
        Ok(servers) => servers,
        Err(wrong) => return not_run(&wrong),
    };
    let shared = Arc::new(Shared::new(Arc::new(servers), clock));
    let ended = night::run(&shared, seed, settings.lasts, &print).await;
    told(&shared, &ended, seed, settings.lasts.as_secs() / 60)
}

/// Prints how the night of `seed`, of `minutes`, ended.
fn told(shared: &Shared, ended: &Ended, seed: u64, minutes: u64) -> ExitCode {
    for (what, count) in shared.counts() {
        print(&format!("{count} acts {what}"));
    }
    let items = shared.ledger(|ledger| ledger.len());
    let measured = format!("{} breakages, {items} items", ended.breakages);
    if ended.problems.is_empty() {
        print(&format!("ok PRF-9.3: {measured}"));
        return ExitCode::SUCCESS;
    }
    for problem in &ended.problems {
        print(problem);
    }
    print(&format!(
        "FAIL PRF-9.3: {measured}; repeat it with: just chaos --seed {seed} --minutes {minutes}"
    ));
    ExitCode::from(FAILED)
}
