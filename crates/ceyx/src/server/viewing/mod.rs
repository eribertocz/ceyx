//! Viewing in the server (8.7): Accipiter and what is known of it, and each port of Viewing over the
//! sessions, the library, the records and the memory of the server.
//!
//! - [`ViewingState`]: what the server shares of it, built with the server; what answers the routes of
//!   an opening ([`ServedViewing`]) enters once the server is whole ([`serve_viewing`]).
//! - The ports, each in its module, are implemented by [`ServerPorts`].
//! - [`keep_viewing`]: what the server does on its own: it reaches Accipiter once to be ready
//!   (ADM-6.16), asks its news (PRF-6.19) and ends the calls of the sessions that ended (CON-14.6).

mod absent;
mod catalogs;
mod dashboards;
mod ending;
mod openings;
mod records;
mod sessions;
mod values;
mod visits;
mod works;

#[cfg(test)]
mod tests;

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use ceyx_accipiter_client::{Accipiter, AccipiterClient, BrakeShare};
use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_configuration::{Configuration, Secrets};
use ceyx_context_calculations::ExactCalculations;
use ceyx_contracts::error::{Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_delivery::{CATALOG_BYTES, CATALOG_RECHECK, Delivery, HeldCatalogs};
use ceyx_http_client::HttpClient;
use ceyx_limits::{ServersAlive, share_of};
use ceyx_planner::QueryPlanner;
use ceyx_receipt_check::{FingerprintWorkers, ReceiptChecker, ReceiptKeyring};
use ceyx_sign_in::accipiter_token::{AccipiterTokens, NoAccipiter, TokenCheck};
use ceyx_viewing::{HeldCapabilities, ServedViewing, ViewingPorts};

use super::handlers::ServerPorts;
use super::shared::Shared;
use dashboards::PublishedVersions;
use openings::UnwrittenOpenings;
use sessions::RightsSeen;

use values::ViewingValues;
pub(super) use works::keep_viewing;

/// The version stated for an Accipiter whose version nobody knows (REL-3.7).
const UNKNOWN_VERSION: &str = "0.0.0";

/// `CYX_ADM_NEIGHBOR_UNAVAILABLE`, to be asked again in a second.
fn unavailable() -> Failure {
    let wait = RetryAfterSeconds::at_least_one(1);
    Failure::retry_after(RetryAfterErrorCode::ADM_NEIGHBOR_UNAVAILABLE, wait)
}

/// The Accipiter of `configuration`, called as `clock` and `randomness` say, trusting the authorities
/// of `secrets` besides those of the platform (REL-3.3); none answers when it names no address.
///
/// # Errors
///
/// `CYX_INTERNAL` when the client cannot be built.
pub(super) fn accipiter_of(
    configuration: &Configuration,
    secrets: &Secrets,
    clock: &Arc<dyn Clock>,
    randomness: &Arc<dyn Randomness>,
) -> Result<Arc<dyn Accipiter>, Failure> {
    let Some(address) = ViewingValues::read(configuration)?.address else {
        return Ok(Arc::new(absent::NoNeighbor));
    };
    let http = HttpClient::trusting(Arc::clone(clock), secrets.trusted_authorities())
        .map_err(|_| Failure::internal())?;
    let (clock, randomness) = (Arc::clone(clock), Arc::clone(randomness));
    Ok(Arc::new(AccipiterClient::new(
        &address, http, clock, randomness,
    )))
}

/// What gives this server's share of the brake of `limit` refused tokens, among the servers `alive`
/// (SGN-5.7, ADM-5.3).
fn brake_share(limit: u32, alive: &ServersAlive<Uuid>, clock: &dyn Clock) -> BrakeShare {
    let share = share_of(limit, alive.count(clock.monotonic()));
    BrakeShare(NonZeroU32::new(share).unwrap_or(NonZeroU32::MIN))
}

/// What answers the routes of an opening, and the catalogs it reads with.
struct Served {
    /// The openings and their calls.
    viewing: Arc<ServedViewing>,
    /// The catalog of each person (PRF-3.7).
    catalogs: Arc<HeldCatalogs>,
}

/// What the server shares of Viewing.
pub(crate) struct ViewingState {
    /// The settings.
    values: ViewingValues,
    /// Accipiter.
    accipiter: Arc<dyn Accipiter>,
    /// What finds out whether Accipiter takes a new token (SGN-5.2).
    tokens: Box<dyn AccipiterTokens>,
    /// What Accipiter allows each person.
    capabilities: Arc<HeldCapabilities>,
    /// Whether Accipiter answered once (ADM-6.16).
    is_reached: AtomicBool,
    /// The role and the groups each session had when it last asked Accipiter.
    rights: RightsSeen,
    /// The openings a read-only server could not write.
    unwritten: UnwrittenOpenings,
    /// The published versions read last.
    versions: PublishedVersions,
    /// What answers, once the server is whole.
    served: OnceLock<Served>,
}

impl ViewingState {
    /// The state of a server of `configuration` that calls `accipiter`, among the servers `alive`, on
    /// `clock`.
    ///
    /// # Errors
    ///
    /// Those of [`ViewingValues::read`].
    pub(super) fn read(
        configuration: &Configuration,
        accipiter: Arc<dyn Accipiter>,
        (alive, clock): (&Arc<ServersAlive<Uuid>>, &Arc<dyn Clock>),
    ) -> Result<Self, Failure> {
        let values = ViewingValues::read(configuration)?;
        let capabilities = HeldCapabilities::new(Arc::clone(&accipiter), Arc::clone(clock));
        let capabilities = Arc::new(capabilities);
        let tokens: Box<dyn AccipiterTokens> = match (&values.address, &values.resource) {
            (Some(_), Some(resource)) => {
                let (alive, now, limit) = (Arc::clone(alive), Arc::clone(clock), values.brake);
                let share = move || brake_share(limit, &alive, &*now);
                let (accipiter, clock) = (Arc::clone(&accipiter), Arc::clone(clock));
                let check = TokenCheck::new(accipiter, resource.clone(), clock, share);
                let heard = Arc::clone(&capabilities);
                Box::new(check.telling(move |read| heard.stated(read)))
            }
            _ => Box::new(NoAccipiter),
        };
        Ok(Self {
            values,
            tokens,
            capabilities,
            accipiter,
            is_reached: AtomicBool::new(false),
            rights: RightsSeen::default(),
            unwritten: UnwrittenOpenings::default(),
            versions: PublishedVersions::default(),
            served: OnceLock::new(),
        })
    }

    /// Accipiter.
    pub(super) fn accipiter(&self) -> &dyn Accipiter {
        &*self.accipiter
    }

    /// What finds out whether Accipiter takes a new token.
    pub(super) fn tokens(&self) -> &dyn AccipiterTokens {
        &*self.tokens
    }

    /// Whether the configuration names an Accipiter.
    pub(super) const fn has_accipiter(&self) -> bool {
        self.values.address.is_some()
    }

    /// Whether the server may be ready: Accipiter answered once, or there is none (ADM-6.16).
    pub(super) fn is_reached(&self) -> bool {
        !self.has_accipiter() || self.is_reached.load(Ordering::SeqCst)
    }

    /// Notes that Accipiter answered.
    pub(super) fn note_reached(&self) {
        self.is_reached.store(true, Ordering::SeqCst);
    }

    /// The version of Accipiter the configuration states, or `0.0.0` (CON-12.12).
    pub(super) fn configured_version(&self) -> &str {
        self.values.version.as_deref().unwrap_or(UNKNOWN_VERSION)
    }

    /// The version of Accipiter that its capabilities state, or the configured one until they are read
    /// (CON-67.5).
    pub(super) fn version(&self) -> String {
        let stated = self.capabilities.stated_version();
        stated.unwrap_or_else(|| self.configured_version().to_owned())
    }

    /// What answers the routes of an opening.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` before [`serve_viewing`].
    pub(super) fn viewing(&self) -> Result<&Arc<ServedViewing>, Failure> {
        let served = self.served.get().ok_or_else(Failure::internal)?;
        Ok(&served.viewing)
    }

    /// The catalogs kept, once the server is whole.
    fn catalogs(&self) -> Option<&Arc<HeldCatalogs>> {
        self.served.get().map(|served| &served.catalogs)
    }
}

/// Makes what answers the routes of an opening over `shared`, which is whole now.
pub(super) fn serve_viewing(shared: &'static Shared, randomness: &Arc<dyn Randomness>) {
    let state = &shared.viewing;
    let ports = Arc::new(ServerPorts(shared));
    let clock = || Arc::clone(&shared.clock_port);
    let catalogs = Arc::new(HeldCatalogs::new(
        Arc::clone(&ports) as _,
        clock(),
        CATALOG_BYTES,
        CATALOG_RECHECK,
    ));
    let keyring = ReceiptKeyring::new(Arc::clone(&ports) as _, clock());
    let workers = FingerprintWorkers::half_of_the_cores();
    let viewing = ServedViewing::new(ViewingPorts {
        accipiter: Arc::clone(&state.accipiter),
        capabilities: Arc::clone(&state.capabilities),
        catalogs: Arc::clone(&catalogs) as _,
        delivery: Arc::new(Delivery),
        planner: Arc::new(QueryPlanner::new()),
        receipts: Arc::new(ReceiptChecker::new(Arc::new(keyring), workers)),
        calculations: Arc::new(ExactCalculations::new()),
        records: Arc::clone(&ports) as _,
        dashboards: Arc::clone(&ports) as _,
        sessions: Arc::clone(&ports) as _,
        visits: ports,
        queues: Arc::clone(&shared.queues),
        load: Arc::clone(&shared.load),
        panel_calls: state.values.panel_calls,
        clock: clock(),
        randomness: Arc::clone(randomness),
    });
    let served = Served {
        viewing: Arc::new(viewing),
        catalogs,
    };
    // A server is made whole once.
    let _again = state.served.set(served);
}
