//! The openings of a server, over its ports (CON-9.10, CON-27).

use std::sync::Arc;

use ceyx_accipiter_client::{Caller, CompactReceipt};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{OpeningContract, OpeningDocument, PanelRequestDocument};
use ceyx_sign_in::session::{StoredOpening, new_open};
use ceyx_storage::sequence::SequenceName;

use crate::call::{AcceptedCall, accepted, opening_of};
use crate::failure::ViewingFailure;
use crate::opening::{Registry, ends_a_session, open_session};
use crate::pass::as_reader;
use crate::port::{CallName, OpenRequest, Reader, Viewing, ViewingFuture};
use crate::ports::ViewingPorts;
use crate::view::applied;

/// The version of `ceyx.opening` written.
const OPENING_VERSION: &str = "1.0.0";

/// The openings of a server and their calls, over the modules below.
pub struct ServedViewing {
    /// Those modules.
    ports: ViewingPorts,
    /// The calls in course.
    pub(crate) registry: Arc<Registry>,
}

impl ServedViewing {
    /// The openings made with `ports`, without a call.
    #[must_use]
    pub fn new(ports: ViewingPorts) -> Self {
        Self {
            ports,
            registry: Arc::default(),
        }
    }

    /// Ends the calls of `session`, which ended: each cancels its queries in Accipiter (CON-14.6).
    pub fn session_ended(&self, session: &SequenceName) {
        self.registry.stop_session(session);
    }

    /// The sessions that have a call in course on this server.
    #[must_use]
    pub fn sessions_in_course(&self) -> Vec<SequenceName> {
        self.registry.sessions().into_iter().collect()
    }

    /// Opens what `request` asks for `reader`.
    async fn opened(
        &self,
        reader: &Reader,
        request: OpenRequest,
    ) -> Result<OpeningDocument, ViewingFailure> {
        let ports = &self.ports;
        let dashboards = &ports.dashboards;
        let version = request.version.as_ref();
        let stored = dashboards
            .published(reader, &request.dashboard, version)
            .await?;
        let capabilities =
            |caller: Caller| async move { ports.capabilities.of(&reader.person, &caller).await };
        let capabilities = as_reader(ports, &reader.session, capabilities).await?;
        let capabilities = &capabilities;
        let catalog = ports
            .catalogs
            .catalog(&reader.person, reader.language)
            .await?;
        let definition = stored.definition.as_ref().clone();
        let definition = ports.delivery.dashboard(catalog.as_deref(), definition);
        let (asked, as_of) = (request.view.as_ref(), request.as_of.as_ref());
        let as_of = as_of.or_else(|| asked.and_then(|view| view.as_of.as_ref()));
        let applied = applied(&definition, &stored.version, asked, as_of)?;
        let session = |caller: Caller| async move {
            open_session(ports, (&caller, capabilities), as_of).await
        };
        let session = as_reader(ports, &reader.session, session).await?;
        let opening = StoredOpening {
            open: new_open(&*ports.randomness)?,
            dashboard: request.dashboard,
            version: stored.version,
            ticket: session.ticket,
            session: session.identifier,
            model: session.model,
            description: session.description,
            last_used: ports.clock.wall_time(),
        };
        ports
            .sessions
            .keep(&reader.session, opening.clone())
            .await?;
        // A visit that could not be written down never stops who opens the dashboard.
        let publication = &opening.description.publication;
        let visits = &ports.visits;
        let visit = visits.visit(&reader.person, &opening.dashboard, publication);
        let previous_visit = visit.await.unwrap_or_default();
        Ok(OpeningDocument {
            contract: OpeningContract::CeyxOpening,
            contract_version: OPENING_VERSION.to_owned(),
            dashboard: opening.dashboard,
            dropped: (!applied.dropped.is_empty()).then_some(applied.dropped),
            open: opening.open,
            previous_visit,
            session: opening.description,
            version: opening.version,
            view: Box::new(applied.view),
        })
    }

    /// The signed summary of the session behind the opening `open` of `reader`.
    async fn summary_of(
        &self,
        reader: &Reader,
        open: &str,
    ) -> Result<CompactReceipt, ViewingFailure> {
        let ports = &self.ports;
        let opening = opening_of(ports, reader, open).await?;
        let ticket = &opening.ticket;
        let summary = |caller: Caller| async move {
            let called = ports.accipiter.session_summary(&caller, ticket);
            match called.await.outcome {
                Err(failure) if ends_a_session(&failure) => Ok(None),
                outcome => outcome.map(Some),
            }
        };
        let summary = as_reader(ports, &reader.session, summary).await?;
        summary.ok_or_else(|| Failure::new(ErrorCode::RCT_SUMMARY_UNAVAILABLE).into())
    }
}

impl Viewing for ServedViewing {
    fn open<'a>(
        &'a self,
        reader: &'a Reader,
        request: OpenRequest,
    ) -> ViewingFuture<'a, OpeningDocument> {
        Box::pin(self.opened(reader, request))
    }

    fn close<'a>(&'a self, reader: &'a Reader, open: &'a str) -> ViewingFuture<'a, ()> {
        Box::pin(async move {
            opening_of(&self.ports, reader, open).await?;
            self.ports.sessions.forget(&reader.session, open).await?;
            self.registry.stop_opening(&reader.session, open);
            Ok(())
        })
    }

    fn call<'a>(
        &'a self,
        reader: &'a Reader,
        call: CallName,
        request: PanelRequestDocument,
    ) -> ViewingFuture<'a, AcceptedCall> {
        Box::pin(accepted(
            &self.ports,
            &self.registry,
            (reader, call),
            request,
        ))
    }

    fn summary<'a>(
        &'a self,
        reader: &'a Reader,
        open: &'a str,
    ) -> ViewingFuture<'a, CompactReceipt> {
        Box::pin(self.summary_of(reader, open))
    }

    fn cancel<'a>(
        &'a self,
        reader: &'a Reader,
        open: &'a str,
        call: &'a CallName,
        ask: &'a str,
    ) -> ViewingFuture<'a, ()> {
        Box::pin(async move {
            opening_of(&self.ports, reader, open).await?;
            self.registry.cancel(&reader.session, open, call, ask);
            Ok(())
        })
    }
}
