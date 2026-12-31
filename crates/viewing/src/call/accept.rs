//! What a call must pass before its first frame, and the plan of its asks (CON-9.6, CON-9.10,
//! CON-9.16).

use std::sync::Arc;

use ceyx_accipiter_client::Caller;
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::frames::AskPosition;
use ceyx_contracts::generated::{
    PanelRequestAskPart, PanelRequestDocument, PanelResultFallbackType,
};
use ceyx_limits::WorkClass;
use ceyx_sign_in::session::StoredOpening;

use super::accepted::AcceptedCall;
use super::asks::{AskCourse, AskNames, Known, Progress, progress_of, with_streams_apart};
use super::context::{CallContext, Planned};
use crate::failure::ViewingFailure;
use crate::opening::Registry;
use crate::pass::as_reader;
use crate::port::{CallName, Reader};
use crate::ports::ViewingPorts;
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
    let mut opening = opening_of(ports, reader, &request.open).await?;
    let is_of_it = request.dashboard == opening.dashboard
        && request.version.as_ref() == Some(&opening.version);
    if !is_of_it {
        return Err(not_found());
    }
    let now = ports.clock.wall_time();
    if opening.writes_use(now) {
        opening.last_used = now;
        let session = &reader.session;
        ports.sessions.keep(session, opening.clone()).await?;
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
    let dashboards = &ports.dashboards;
    let (dashboard, version) = (&opening.dashboard, Some(&opening.version));
    let stored = dashboards.published(reader, dashboard, version).await?;
    let capabilities =
        |caller: Caller| async move { ports.capabilities.of(&reader.person, &caller).await };
    let capabilities = as_reader(ports, &reader.session, capabilities).await?;
    let catalog = ports
        .catalogs
        .catalog(&reader.person, reader.language)
        .await?;
    let unavailable = || {
        Failure::retry_after(
            RetryAfterErrorCode::ADM_NEIGHBOR_UNAVAILABLE,
            RetryAfterSeconds::at_least_one(1),
        )
    };
    let catalog = catalog.ok_or_else(unavailable)?;
    let definition = stored.definition.as_ref().clone();
    let definition = ports.delivery.dashboard(Some(&catalog), definition);
    let asked = request.view.state.as_deref();
    let as_of = asked.and_then(|view| view.as_of.clone());
    let applied = applied(&definition, &stored.version, asked, as_of.as_ref())?;
    let shown = ShownPanels::of(&definition, &applied.view, request.screen);
    let planned = Planned {
        definition,
        request,
        view: applied.view,
        catalog,
        session: opening.description,
    };
    let plan = with_streams_apart(ports.planner.plan(&planned.input()));
    let compares = planned.request.compare_to.is_some();
    let refused = |names: &AskNames| refusal(ports, &shown, compares, names);
    let refusals: Vec<Option<ViewingFailure>> = names.iter().map(refused).collect();
    let mut plans = plan.asks.clone().into_iter();
    let asks = (0..)
        .zip(names)
        .zip(refusals)
        .map(|((position, names), refusal)| {
            let planned = plans.next().map(progress_of);
            let progress = match (refusal, planned) {
                (None, Some(progress)) => progress,
                (Some(refusal), _) => Progress::Known(Known::Failed(refusal)),
                // A plan without this ask is not one.
                (None, None) => Progress::Known(Known::Failed(Failure::internal().into())),
            };
            let r#type = names.panel.as_ref().and_then(|panel| shown.type_of(panel));
            let r#type = r#type.and_then(PanelResultFallbackType::from_text);
            AskCourse::new(AskPosition(position), names, progress, r#type)
        });
    let asks = asks.collect();
    let context = CallContext {
        ports: ports.clone(),
        reader: reader.clone(),
        open: opening.open,
        live: entered.opening,
        capabilities,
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
