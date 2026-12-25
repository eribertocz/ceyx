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
use ceyx_sign_in::attempt::ProviderCalls;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::{GuardedStore, ObjectStore};

use super::brand_store::{BRAND, store_brand};
use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::ports::{Ports, StartedServer};
use crate::status::ExitStatus;
use crate::storage_steps::ProvedStore;

/// How long the threads of the server may take to end once it stopped: a store that no longer
/// answers may hold one for ever, and the process ends without it (REL-4.5).
const END_OF_RUNTIME: Duration = Duration::from_secs(2);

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
    fn keep(store: &Arc<dyn ObjectStore>, ports: &Ports<'_>) -> Self {
        Self {
            store: Box::leak(Box::new(GuardedStore::new(Arc::clone(store)))),
            clock: &**Box::leak(Box::new(Arc::clone(&ports.clock))),
            randomness: &**Box::leak(Box::new(Arc::clone(&ports.randomness))),
        }
    }
}

/// What the steps of `ceyx check`, all passed, hand to those after them.
pub(super) struct PassedSteps {
    /// The configuration.
    pub(super) configuration: Configuration,
    /// Its secrets.
    pub(super) secrets: Secrets,
    /// The store, proved.
    pub(super) store: ProvedStore,
    /// The calls to the identity provider; `None` when no client could be built.
    pub(super) provider: Option<Arc<dyn ProviderCalls>>,
}

/// Runs the steps after those of `ceyx check` on what these gave, `passed`, then serves until
/// the signal to stop.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(super) fn start(
    passed: PassedSteps,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let first = if passed.configuration.is_table_written(BRAND) {
        Step::BrandStore
    } else {
        Step::ServerRegister
    };
    match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => {
            let ended = runtime.block_on(start_steps(passed, ports, lines));
            runtime.shutdown_timeout(END_OF_RUNTIME);
            match ended? {
                ExitStatus::Passed => lines.last(LastLine::Passed).map(|()| ExitStatus::Passed),
                status => Ok(status),
            }
        }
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

/// The three steps, then the server until it stops; its last line is left to its caller.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn start_steps(
    mut passed: PassedSteps,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let lasting = Lasting::keep(&passed.store.store, ports);
    let identity = match brand_step(&passed.configuration, &lasting, lines).await? {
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
        passed.configuration.name_server(identity);
    }
    let started = match opened(passed, lasting, feed).await {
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

/// The step `server.listen`: the settings of the server read from what `passed` holds and its
/// address opened; `feed` goes with them.
///
/// # Errors
///
/// `CYX_INTERNAL` when the settings cannot be made or the address cannot be listened on.
async fn opened(
    passed: PassedSteps,
    lasting: Lasting,
    feed: FeedWriter<'static>,
) -> Result<StartedServer, Failure> {
    let PassedSteps {
        configuration,
        secrets,
        store,
        provider,
    } = passed;
    let calls = provider.ok_or_else(Failure::internal)?;
    let settings = ServerSettings::new(&configuration, &secrets)?;
    let listener = listen(settings.listen).await?;
    Ok(StartedServer {
        configuration,
        secrets,
        settings,
        listener,
        store: lasting.store,
        proof: store.proof,
        calls,
        clock: lasting.clock,
        randomness: lasting.randomness,
        feed,
        clock_offset: store.clock_offset,
    })
}
