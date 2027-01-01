//! What a call must pass before its first frame, and the plan of its asks (CON-9.6, CON-9.10,
//! CON-9.16).

use std::sync::Arc;

use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::frames::AskPosition;
use ceyx_contracts::generated::{
    PanelRequestAskPart, PanelRequestDocument, PanelResultFallbackType,
};
use ceyx_limits::WorkClass;
use ceyx_planner::Plan;
use ceyx_sign_in::session::{OpeningChange, StoredOpening};

use super::accepted::AcceptedCall;
use super::asks::{AskCourse, AskNames, Known, Progress, progress_of, with_streams_apart};
use super::context::{CallContext, Planned};
use super::recording::Recording;
use crate::failure::ViewingFailure;
use crate::opening::Registry;
use crate::port::{CallName, Reader};
use crate::ports::ViewingPorts;
use crate::reading::ReadDashboard;
use crate::view::{ShownPanels, applied};

/// The version that brings "What changed" (CON-26.7).
const WHAT_CHANGED_IN: &str = "0.8.0";

/// `CYX_VIEW_OPEN_NOT_FOUND`: the same for an opening of another, one that ended and one that never
/// was (CON-9.10).
const fn not_found() -> Failure {
    Failure::new(ErrorCode::VIEW_OPEN_NOT_FOUND)
}

/// The opening `open` of `reader`.
///
/// # Errors
///
/// `CYX_VIEW_OPEN_NOT_FOUND`; the failure of the session or of storage.
pub(crate) async fn opening_of(
    ports: &ViewingPorts,
    reader: &Reader,
    open: &str,
) -> Result<StoredOpening, Failure> {
    let found = ports.sessions.opening(&reader.session, open).await?;
    let now = ports.clock.wall_time();
    let living = found.filter(|opening| !opening.has_ended(now));
    living.ok_or_else(not_found)
}

/// The opening `request` names, whose use now is written down (CON-9.10).
async fn used(
    ports: &ViewingPorts,
    reader: &Reader,
    request: &PanelRequestDocument,
) -> Result<StoredOpening, Failure> {
    let opening = opening_of(ports, reader, &request.open).await?;
    let is_of_it = request.dashboard == opening.dashboard
        && request.version.as_ref() == Some(&opening.version);
    if !is_of_it {
        return Err(not_found());
    }
    let now = ports.clock.wall_time();
    if opening.writes_use(now) {
        let (session, used) = (&reader.session, OpeningChange::Used(now));
        ports
            .sessions
            .change_opening(session, &opening.open, used)
            .await?;
    }
    Ok(opening)
}

/// Why the ask that names `names` is refused before its plan is looked at: a panel or a filter that is
/// not there (CON-9.6), what a later version brings, or a class of work the server refuses now
/// (PRF-6.5).
fn refusal(
    ports: &ViewingPorts,
    shown: &ShownPanels,
    compares: bool,
    names: &AskNames,
) -> Option<ViewingFailure> {
    let is_shown = match (&names.panel, &names.filter) {
        (Some(panel), None) => shown.has_panel(panel),
        (None, Some(filter)) => shown.has_filter(filter),
        _ => false,
    };
    if !is_shown {
        return Some(Failure::new(ErrorCode::VIEW_PANEL_NOT_FOUND).into());
    }
    if compares {
        return Some(ViewingFailure::NotYet(WHAT_CHANGED_IN));
    }
    let is_ahead = names.is_prefetch || names.part == PanelRequestAskPart::DetailWindow;
    let class = if is_ahead {
        WorkClass::ReadAhead
    } else if names.searches {
        WorkClass::MemberSearch
    } else {
        return None;
    };
    ports.load.admit(class).err().map(ViewingFailure::from)
}

/// `CYX_ADM_NEIGHBOR_UNAVAILABLE`: without the catalog of the person nothing can be planned.
fn unavailable() -> Failure {
    let wait = RetryAfterSeconds::at_least_one(1);
    Failure::retry_after(RetryAfterErrorCode::ADM_NEIGHBOR_UNAVAILABLE, wait)
}

/// The course of each ask of `planned`, those of `names`, on the panels `shown`: refused before any
/// query, or as `plan` answers it.
fn courses(
    ports: &ViewingPorts,
    shown: &ShownPanels,
    planned: &Planned,
    (names, plan): (Vec<AskNames>, &Plan),
) -> Vec<AskCourse> {
    let compares = planned.request.compare_to.is_some();
    let mut plans = plan.asks.clone().into_iter();
    let course = |(position, names): (u32, AskNames)| {
        let known = |failure| Progress::Known(Known::Failed(failure));
        let planned = plans.next().map(progress_of);
        let progress = match (refusal(ports, shown, compares, &names), planned) {
            (None, Some(progress)) => progress,
            (Some(refusal), _) => known(refusal),
            // A plan without this ask is not one.
            (None, None) => known(Failure::internal().into()),
        };
        let r#type = names.panel.as_ref().and_then(|panel| shown.type_of(panel));
        let r#type = r#type.and_then(PanelResultFallbackType::from_text);
        AskCourse::new(AskPosition(position), names, progress, r#type)
    };
    (0..).zip(names).map(course).collect()
}

/// Accepts the call `name` that asks `request` for `reader`, and enters it in `registry`.
///
/// # Errors
///
/// Those of [`Viewing::call`](crate::Viewing::call).
pub(crate) async fn accepted(
    ports: &ViewingPorts,
    registry: &Arc<Registry>,
    (reader, name): (&Reader, CallName),
    request: PanelRequestDocument,
) -> Result<AcceptedCall, ViewingFailure> {
    let received = ports.clock.monotonic();
    let names: Option<Vec<AskNames>> = request.asks.iter().map(AskNames::of).collect();
    let names = names.ok_or_else(Failure::internal)?;
    let opening = used(ports, reader, &request).await?;
    let entered = registry.enter(reader, &request.open, name, ports.panel_calls)?;
    if request.view.stored.is_some() {
        return Err(Failure::new(ErrorCode::VIEW_STORED_NOT_FOUND).into());
    }
    let of = (&opening.dashboard, Some(&opening.version));
    let read = ReadDashboard::of(ports, reader, of).await?;
    let catalog = read.catalog.ok_or_else(unavailable)?;
    let asked = request.view.state.as_deref();
    let as_of = asked.and_then(|view| view.as_of.clone());
    let applied = applied(&read.definition, &read.version, asked, as_of.as_ref())?;
    let shown = ShownPanels::of(&read.definition, &applied.view, request.screen);
    let planned = Planned {
        definition: read.definition,
        request,
        view: applied.view,
        catalog,
        session: opening.description,
    };
    let plan = with_streams_apart(ports.planner.plan(&planned.input()));
    let asks = courses(ports, &shown, &planned, (names, &plan));
    let context = CallContext {
        ports: ports.clone(),
        reader: reader.clone(),
        open: opening.open,
        live: entered.opening,
        capabilities: read.capabilities,
        kept_bytes: Arc::default(),
        recording: Recording::default(),
        planned,
        plan,
        received,
    };
    Ok(AcceptedCall {
        context: Arc::new(context),
        asks,
        control: entered.control,
        place: entered.place,
    })
}
