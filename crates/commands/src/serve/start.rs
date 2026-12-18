//! The steps of `ceyx serve` after those of `ceyx check`: `brand.store`, `server.register` and
//! `server.listen` (ADM-7.13), then the server, which serves until the signal to stop and
//! ends with `passed` (ADM-7.14). They run on one `tokio` runtime with several threads, the
//! runtime of the server.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_http_server::{CURRENT_VERSION, ServerSettings, listen};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::store::ObjectStore;

use super::brand_store::{BRAND, store_brand};
use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::ports::{Ports, StartedServer};
use crate::status::ExitStatus;

/// The store and the ports of the server, which live as long as its process: every request
/// holds them.
struct Lasting {
    /// The store, with the lock of its folder.
    store: &'static dyn ObjectStore,
    /// The clock port.
    clock: &'static dyn Clock,
    /// The randomness port.
    randomness: &'static dyn Randomness,
}

impl Lasting {
    /// `store` and the ports of `ports`, kept for the life of the process.
    fn keep(store: Arc<dyn ObjectStore>, ports: &Ports<'_>) -> Self {
        Self {
            store: &**Box::leak(Box::new(store)),
            clock: &**Box::leak(Box::new(Arc::clone(&ports.clock))),
            randomness: &**Box::leak(Box::new(Arc::clone(&ports.randomness))),
        }
    }
}

/// Runs the steps after those of `ceyx check` on `configuration`, `secrets` and `store`, all
/// passed, then serves until the signal to stop.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(super) fn start(
    configuration: Configuration,
    secrets: Secrets,
    store: Arc<dyn ObjectStore>,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let first = if configuration.is_table_written(BRAND) {
        Step::BrandStore
    } else {
        Step::ServerRegister
    };
    match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime.block_on(start_steps(configuration, secrets, store, ports, lines)),
        Err(_) => fail(first, &Failure::internal(), lines),
    }
}

/// `FAIL <step> <code>` for `failed`, `skip` for each step after it, then `failed`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
fn fail(
    failed: Step,
    failure: &Failure,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let order = [Step::BrandStore, Step::ServerRegister, Step::ServerListen];
    let later: Vec<Step> = order
        .into_iter()
        .skip_while(|step| *step != failed)
        .skip(1)
        .collect();
    lines.fail_then_skip(failed, failure, &later)?;
    lines.verdict(false)
}

/// The three steps, then the server until it stops.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn start_steps(
    mut configuration: Configuration,
    secrets: Secrets,
    store: Arc<dyn ObjectStore>,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let lasting = Lasting::keep(store, ports);
    if configuration.is_table_written(BRAND) {
        match store_brand(&configuration, lasting.store).await {
            Ok(()) => lines.ok(Step::BrandStore)?,
            Err(failure) => return fail(Step::BrandStore, &failure, lines),
        }
    }
    let version = Version::from(CURRENT_VERSION);
    let feed =
        match FeedWriter::start(lasting.store, lasting.clock, lasting.randomness, version).await {
            Ok(feed) => feed,
            Err(failure) => return fail(Step::ServerRegister, &failure, lines),
        };
    lines.ok(Step::ServerRegister)?;
    if let Ok(identity) = uuid::Uuid::parse_str(feed.identity().as_str()) {
        configuration.name_server(identity);
    }
    let started = match opened(configuration, secrets, lasting, feed).await {
        Ok(started) => started,
        Err(failure) => return fail(Step::ServerListen, &failure, lines),
    };
    let serving = match ports.server.ok_or_else(Failure::internal) {
        Ok(door) => door.start(started),
        Err(failure) => Err(failure),
    };
    let serving = match serving {
        Ok(serving) => serving,
        Err(failure) => return fail(Step::ServerListen, &failure, lines),
    };
    lines.ok(Step::ServerListen)?;
    lines.flush()?;
    serving.await;
    lines.last(LastLine::Passed)?;
    Ok(ExitStatus::Passed)
}

/// The step `server.listen`: the settings of the server read and its address opened.
///
/// # Errors
///
/// `CYX_INTERNAL` when the settings cannot be made or the address cannot be listened on.
async fn opened(
    configuration: Configuration,
    secrets: Secrets,
    lasting: Lasting,
    feed: FeedWriter<'static>,
) -> Result<StartedServer, Failure> {
    let settings = ServerSettings::new(&configuration, &secrets)?;
    let listener = listen(settings.listen).await?;
    Ok(StartedServer {
        configuration,
        secrets,
        settings,
        listener,
        store: lasting.store,
        clock: lasting.clock,
        randomness: lasting.randomness,
        feed,
    })
}
