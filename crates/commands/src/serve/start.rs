//! The steps of `ceyx serve` after those of `ceyx check`: `brand.store`, `server.register` and
//! `server.listen` (ADM-7.13), then the server, which serves until the signal to stop and
//! ends with `passed` (ADM-7.14). They run on one `tokio` runtime with several threads, the
//! runtime of the server.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{CURRENT_VERSION, ServerSettings, listen};
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::{GuardedStore, ObjectStore, StoreProof};

use super::brand_store::{BRAND, store_brand};
use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::ports::{Ports, StartedServer};
use crate::status::ExitStatus;
use crate::storage_steps::ProvedStore;

/// The store and the ports of the server, which live as long as its process: every request
/// holds them.
struct Lasting {
    /// The store, with the lock of its folder, behind the mode of the server (ADM-6.6).
    store: &'static GuardedStore,
    /// The clock port.
    clock: &'static dyn Clock,
    /// The randomness port.
    randomness: &'static dyn Randomness,
}

impl Lasting {
    /// `store` and the ports of `ports`, kept for the life of the process.
    fn keep(store: Arc<dyn ObjectStore>, ports: &Ports<'_>) -> Self {
        Self {
            store: Box::leak(Box::new(GuardedStore::new(store))),
            clock: &**Box::leak(Box::new(Arc::clone(&ports.clock))),
            randomness: &**Box::leak(Box::new(Arc::clone(&ports.randomness))),
        }
    }
}

/// Runs the steps after those of `ceyx check` on `configuration`, `secrets` and `proved`, all
/// passed, then serves until the signal to stop.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(super) fn start(
    configuration: Configuration,
    secrets: Secrets,
    proved: ProvedStore,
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
        Ok(runtime) => runtime.block_on(start_steps(configuration, secrets, proved, ports, lines)),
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
    proved: ProvedStore,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let (proof, clock_offset) = (proved.proof, proved.clock_offset);
    let lasting = Lasting::keep(proved.store, ports);
    let identity = match brand_step(&configuration, &lasting, lines).await? {
        Ok(identity) => identity,
        Err(status) => return Ok(status),
    };
    let version = Version::from(CURRENT_VERSION);
    let started = FeedWriter::start_as(
        lasting.store,
        lasting.clock,
        lasting.randomness,
        version,
        identity,
    );
    let feed = match started.await {
        Ok(feed) => feed,
        Err(failure) => return fail(Step::ServerRegister, &failure, lines),
    };
    lines.ok(Step::ServerRegister)?;
    if let Ok(identity) = uuid::Uuid::parse_str(feed.identity().as_str()) {
        configuration.name_server(identity);
    }
    let started = match opened(configuration, secrets, lasting, feed, (proof, clock_offset)).await {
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

/// The feed identity drawn (STO-5.1), then the step `brand.store` with it when
/// `configuration` writes the table `brand` (ADM-7.13): the identity, or the status of the
/// start that ends here.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn brand_step(
    configuration: &Configuration,
    lasting: &Lasting,
    lines: &mut Lines<'_>,
) -> Result<Result<Uuid, ExitStatus>, OutputBroken> {
    let has_brand = configuration.is_table_written(BRAND);
    let first = if has_brand {
        Step::BrandStore
    } else {
        Step::ServerRegister
    };
    let identity = match feed_identity(lasting) {
        Ok(identity) => identity,
        Err(failure) => return fail(first, &failure, lines).map(Err),
    };
    if has_brand {
        let writer = StepWriter {
            store: lasting.store,
            clock: lasting.clock,
            randomness: lasting.randomness,
            server: identity.clone(),
        };
        match store_brand(configuration, &writer).await {
            Ok(()) => lines.ok(Step::BrandStore)?,
            Err(failure) => return fail(Step::BrandStore, &failure, lines).map(Err),
        }
    }
    Ok(Ok(identity))
}

/// The feed identity of the server (STO-5.1), drawn from the ports of `lasting` before
/// `brand.store`, which writes its steps with it, and registered by `server.register`
/// (ADM-7.13).
///
/// # Errors
///
/// [`Failure::internal`] when the ports give no identifier.
fn feed_identity(lasting: &Lasting) -> Result<Uuid, Failure> {
    let identifier = new_identifier(lasting.clock, lasting.randomness)?;
    Uuid::parse(&identifier.hyphenated().to_string()).ok_or_else(Failure::internal)
}

/// The step `server.listen`: the settings of the server read and its address opened; `feed`, and
/// what proves the store again with the difference of the clocks, go with them.
///
/// # Errors
///
/// `CYX_INTERNAL` when the settings cannot be made or the address cannot be listened on.
async fn opened(
    configuration: Configuration,
    secrets: Secrets,
    lasting: Lasting,
    feed: FeedWriter<'static>,
    (proof, clock_offset): (Arc<dyn StoreProof>, Duration),
) -> Result<StartedServer, Failure> {
    let settings = ServerSettings::new(&configuration, &secrets)?;
    let listener = listen(settings.listen).await?;
    Ok(StartedServer {
        configuration,
        secrets,
        settings,
        listener,
        store: lasting.store,
        proof,
        clock: lasting.clock,
        randomness: lasting.randomness,
        feed,
        clock_offset,
    })
}
