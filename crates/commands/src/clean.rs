//! `ceyx storage clean` (ADM-7.16): the steps `configuration` and `secrets`, the step that opens
//! the store and `storage.layout`, then `clean.turn`, `clean.condemn` and `clean.delete`: one
//! turn of the cleaning work of Maintenance, taken even when it is not yet due, but never a
//! deletion before `storage.removal_wait` (STO-9.7). The command registers a feed identity of
//! its own and leaves when it ends (STO-11.12), and records the activity records it removed
//! with the actor `operator` (CON-15.5).

pub(crate) mod alive;
mod removed;
mod witnessed;

use std::path::Path;
use std::time::Duration;

use ceyx_activity_log::record::Recorder;
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, KeyPath, SecretValue, Secrets};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::ActivityRecordActingCommand;
use ceyx_http_server::CURRENT_VERSION;
use ceyx_index::condemned::CondemnedNames;
use ceyx_index::library::TextNameForm;
use ceyx_maintenance::cleaning::{Cleaned, CleaningInputs};
use ceyx_maintenance::{MaintenanceSettings, Turns};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::session::{SealedSteps, SessionKeys};
use ceyx_storage::store::{ObjectName, ObjectStore, named_store};
use ceyx_storage::work::{CleaningDue, Work, cleaning_due, read_work};
use ceyx_telemetry::Metrics;
use tokio::sync::Mutex;

use crate::configuration_steps::read_configuration_and_secrets;
use crate::layout_commands::run_after_layout;
use crate::lines::{Lines, OutputBroken, Step};
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;

pub use removed::RemovedDays;
use witnessed::Witnessed;

/// The steps of a cleaning turn, in their order (ADM-7.16).
const TURN_STEPS: [Step; 3] = [Step::CleanTurn, Step::CleanCondemn, Step::CleanDelete];

/// Runs `ceyx storage clean` on the configuration at `path`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn storage_clean(
    path: &Path,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let (configuration, secrets) =
        match read_configuration_and_secrets(path, inputs.registry, inputs.secrets, lines)? {
            Ok(read) => read,
            Err(status) => return Ok(status),
        };
    let steps = async |store: &dyn ObjectStore, lines: &mut Lines<'_>| {
        let turned = match CleanSettings::read(&configuration, &secrets) {
            Ok(settings) => {
                let ports = inputs.ports;
                turn(store, &*ports.clock, &*ports.randomness, &settings).await
            }
            Err(failure) => Err(Stopped::at(Step::CleanTurn, failure)),
        };
        print_turn(turned, lines)
    };
    let named = named_store(&configuration);
    let passed = run_after_layout(named, &TURN_STEPS, steps, inputs.ports, lines)?;
    lines.verdict(passed)
}

/// The lines of the three steps: `ok` for each when `turned`, the step of the phase that is not
/// of the turn included; else those before the one that stopped, its failure, and `skip`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn print_turn(
    turned: Result<(), Stopped>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let Err(stopped) = turned else {
        TURN_STEPS.iter().try_for_each(|step| lines.ok(*step))?;
        return Ok(true);
    };
    let mut steps = TURN_STEPS.into_iter();
    for step in steps.by_ref().take_while(|step| *step != stopped.step) {
        lines.ok(step)?;
    }
    match &stopped.object {
        Some(object) => lines.failure_at(stopped.step, &stopped.failure, object)?,
        None => lines.failure(stopped.step, &stopped.failure)?,
    }
    steps.try_for_each(|step| lines.skip(step))?;
    Ok(false)
}

/// Where a turn stopped: the step, its failure and its object, when it has one.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Stopped {
    /// The step.
    pub(crate) step: Step,
    /// Its failure.
    pub(crate) failure: Failure,
    /// The object it failed on.
    pub(crate) object: Option<ObjectName>,
}

impl Stopped {
    /// `failure` at `step`, on no object.
    const fn at(step: Step, failure: Failure) -> Self {
        Self {
            step,
            failure,
            object: None,
        }
    }
}

/// What a cleaning turn takes from the configuration and its secrets.
pub(crate) struct CleanSettings {
    /// The settings of the turns, a condemning step due at once after a deletion (ADM-7.16).
    turns: MaintenanceSettings,
    /// The keys of `keys.sessions`, to read the sessions and the attempts (STO-7.6).
    keys: SessionKeys,
    /// The depth of folders (CON-17.8).
    levels: usize,
}

impl CleanSettings {
    /// The settings of `configuration` and `secrets`, both checked.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when a key the registry gives is missing.
    pub(crate) fn read(configuration: &Configuration, secrets: &Secrets) -> Result<Self, Failure> {
        let key = |table, name| KeyPath::from_parts(table, name).ok_or_else(Failure::internal);
        let sessions: Vec<&[u8]> = secrets
            .list(&key("keys", "sessions")?)
            .ok_or_else(Failure::internal)?
            .iter()
            .map(SecretValue::expose)
            .collect();
        Ok(Self {
            turns: MaintenanceSettings {
                cleaning_every: Duration::ZERO,
                ..MaintenanceSettings::read(configuration)?
            },
            keys: SessionKeys::from_configured(&sessions)?,
            levels: configuration
                .integer(&key("limits", "folder_depth")?)
                .and_then(|levels| usize::try_from(levels).ok())
                .ok_or_else(Failure::internal)?,
        })
    }
}

/// One turn of cleaning on `store`, with the ports `clock` and `randomness`. Inside
/// `storage.removal_wait` after a condemning step nothing is written: the next step would be a
/// deletion STO-9.7 does not allow yet.
///
/// # Errors
///
/// Where the turn stopped: at `clean.turn` when another writer took it (`CYX_STO_CONFLICT`) or
/// its step could not be written, else at the phase of the turn.
pub(crate) async fn turn(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    randomness: &dyn Randomness,
    settings: &CleanSettings,
) -> Result<(), Stopped> {
    let witnessed = Witnessed::new(store);
    let mut step = Step::CleanTurn;
    let done = async {
        let held = read_work(&witnessed, Work::Cleaning).await?;
        let (wait, every) = (settings.turns.removal_wait, settings.turns.cleaning_every);
        let phase = match cleaning_due(&witnessed, clock, &held, wait, every).await? {
            CleaningDue::NotYet => return Ok(()),
            CleaningDue::Condemn => Step::CleanCondemn,
            CleaningDue::Delete(_) => Step::CleanDelete,
        };
        let version = Version::from(CURRENT_VERSION);
        let feed = FeedWriter::start(&witnessed, clock, randomness, version).await?;
        step = phase;
        let writer = StepWriter {
            store: &witnessed,
            clock,
            randomness,
            server: feed.identity().clone(),
        };
        let feed = Mutex::new(feed);
        let cleaned = clean(&writer, &feed, settings).await;
        if matches!(cleaned, Ok(Cleaned::Taken)) {
            step = Step::CleanTurn;
        }
        let object = witnessed.last();
        let left = feed.into_inner().leave().await;
        match cleaned {
            Ok(Cleaned::Taken) => Err(Stop::Conflict),
            Ok(_) => left.map_err(Stop::Last),
            Err(failure) => Err(Stop::On(failure, object)),
        }
    }
    .await;
    let (failure, object) = match done {
        Ok(()) => return Ok(()),
        Err(Stop::Conflict) => (Failure::new(ErrorCode::STO_CONFLICT), None),
        Err(Stop::Last(failure)) => (failure, witnessed.last()),
        Err(Stop::On(failure, object)) => (failure, object),
    };
    let is_turn = object
        .as_ref()
        .is_some_and(|object| object.as_str().starts_with(TURN_OBJECTS));
    Err(Stopped {
        step: if is_turn { Step::CleanTurn } else { step },
        failure,
        object,
    })
}

/// The start of the names of the steps of the cleaning work (STO-2.3).
const TURN_OBJECTS: &str = "work/cleaning/";

/// Why a turn stopped.
enum Stop {
    /// Another writer took the turn.
    Conflict,
    /// This failure, on the object last asked for.
    Last(Failure),
    /// This failure, on this object.
    On(Failure, Option<ObjectName>),
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Self {
        Self::Last(failure)
    }
}

/// One turn of Maintenance as the server of `writer`, whose feed is `feed`, and the record of
/// the activity records it removed.
///
/// # Errors
///
/// The failures of the turn, of the store and of the activity log.
async fn clean(
    writer: &StepWriter<'_>,
    feed: &Mutex<FeedWriter<'_>>,
    settings: &CleanSettings,
) -> Result<Cleaned, Failure> {
    let condemned = CondemnedNames::new();
    condemned.read(writer.store).await?;
    let sealed = SealedSteps {
        store: writer.store,
        keys: &settings.keys,
        clock: writer.clock,
        randomness: writer.randomness,
        server: writer.server.clone(),
    };
    let alive = alive::versions_alive(writer.store, writer.clock).await?;
    let forms = TextNameForm::new()?;
    let turns = Turns {
        writer,
        feed,
        condemned: &condemned,
        settings: settings.turns,
    };
    let keep_days = settings.turns.keep_activity_days;
    let days = RemovedDays::before(writer.store, writer.clock, keep_days).await?;
    let cleaned = turns
        .clean_once(CleaningInputs {
            alive: &alive,
            sealed: &sealed,
            forms: &forms,
            levels: settings.levels,
        })
        .await?;
    let removed = days.removed(writer.store).await?;
    if removed > 0 {
        let steps = StepWriter {
            store: writer.store,
            clock: writer.clock,
            randomness: writer.randomness,
            server: writer.server.clone(),
        };
        let recorder = Recorder::new(steps, Metrics::disabled());
        let command = ActivityRecordActingCommand::StorageClean;
        recorder.records_removed_by(command, removed).await?;
        recorder.close().await?;
    }
    Ok(cleaned)
}
