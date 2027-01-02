//! What every part of one call uses.

use std::sync::Arc;
use std::time::Duration;

use ceyx_accipiter_client::{Catalog, NeighborError, PersonCapabilities};
use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::document::JsonPointer;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, OpeningSession, PanelRequestDocument, ViewStateDocument,
};
use ceyx_limits::{PersonKey, QueryLimits, WaitingQuery};
use ceyx_planner::{Plan, PlanInput, PlannedQuery};

use super::keeping::KeptBytes;
use super::recording::Recording;
use crate::opening::LiveOpening;
use crate::port::Reader;
use crate::ports::ViewingPorts;

/// What a call was planned from: what a place of a query is found again with (CON-13.9).
pub(crate) struct Planned {
    /// The definition, after Delivery.
    pub(crate) definition: DashboardDocument,
    /// The request.
    pub(crate) request: PanelRequestDocument,
    /// The view state that applies.
    pub(crate) view: ViewStateDocument,
    /// The catalog of the person.
    pub(crate) catalog: Arc<Catalog>,
    /// The session of the opening, as it was when the dashboard was opened.
    pub(crate) session: OpeningSession,
}

impl Planned {
    /// What the planner reads.
    pub(crate) fn input(&self) -> PlanInput<'_> {
        PlanInput {
            definition: &self.definition,
            request: &self.request,
            view: &self.view,
            catalog: &self.catalog,
            session: &self.session,
            then: None,
        }
    }
}

/// What the queries of a call share.
pub(crate) struct CallContext {
    /// The modules below.
    pub(crate) ports: ViewingPorts,
    /// Who asks.
    pub(crate) reader: Reader,
    /// The opening.
    pub(crate) open: String,
    /// What its calls share.
    pub(crate) live: Arc<LiveOpening>,
    /// What Accipiter allows the person.
    pub(crate) capabilities: Arc<PersonCapabilities>,
    /// The bytes of the results its queries may still keep to calculate from (PRF-3.4).
    pub(crate) kept_bytes: Arc<KeptBytes>,
    /// The records its queries began.
    pub(crate) recording: Recording,
    /// What the call was planned from.
    pub(crate) planned: Planned,
    /// The plan.
    pub(crate) plan: Plan,
    /// When the call was received whole.
    pub(crate) received: MonotonicInstant,
}

impl CallContext {
    /// Puts one more query of the person in their queue (CON-9.13).
    ///
    /// # Errors
    ///
    /// `CYX_VIEW_QUEUE_FULL`.
    pub(crate) fn join(&self) -> Result<WaitingQuery, Failure> {
        let person = &self.reader.person;
        let limits = QueryLimits {
            requests_at_once: self.capabilities.requests_at_once,
            requests_per_minute: self.capabilities.requests_per_minute,
        };
        let person = PersonKey::new(&person.issuer, &person.subject);
        self.ports.queues.join(&person, limits)
    }

    /// The time since `instant`.
    pub(crate) fn since(&self, instant: MonotonicInstant) -> Duration {
        let now = self.ports.clock.monotonic();
        now.duration_since(instant).unwrap_or_default()
    }

    /// The place of the definition that the `location` of `error`, an error of `query`, came from.
    pub(crate) fn place_of(
        &self,
        query: &PlannedQuery,
        error: &NeighborError,
    ) -> Option<JsonPointer> {
        let location = error.upstream.location.as_deref()?;
        let input = self.planned.input();
        self.ports.planner.place_of(&input, query, location)
    }
}
