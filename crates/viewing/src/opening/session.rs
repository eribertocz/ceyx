//! The session of Accipiter behind an opening: opened on a whole minute, and opened again on the same
//! publication when it ended (CON-9.10, CON-9.15, PRF-6.18).

use ceyx_accipiter_client::{
    CallFailure, Caller, OpenedSession, PersonCapabilities, SessionMoment, SessionOpening,
};
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Instant, OpeningSessionKind, PanelResultNotCurrentReason, ViewStateAsOf,
};
use ceyx_sign_in::session::StoredOpening;

use crate::ports::{REFERENCE_TIME_STEP, ViewingPorts};

/// The codes by which Accipiter says that a session, or what it pinned, is no more (CON-10.13).
const ENDED: [&str; 4] = [
    "ACC_SES_EXPIRED",
    "ACC_SES_MODEL_WITHDRAWN",
    "ACC_SES_PINNED_STATE_GONE",
    "ACC_SES_PUBLICATION_WITHDRAWN",
];

/// The codes by which Accipiter says that it cannot read a publication any more.
const GONE: [&str; 3] = [
    "ACC_SES_PINNED_STATE_GONE",
    "ACC_SES_PUBLICATION_NOT_AVAILABLE",
    "ACC_SES_PUBLICATION_WITHDRAWN",
];

/// The codes by which it says that the model of today cannot.
const MODEL_CHANGED: [&str; 2] = ["ACC_SES_MODEL_INCOMPATIBLE", "ACC_SES_MODEL_WITHDRAWN"];

/// An opening can no longer be answered at its own moment (CON-10.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NotCurrent(pub(crate) PanelResultNotCurrentReason);

/// What came of opening a session again.
pub(crate) enum Reopened {
    /// The opening goes on, on this session: the same publication, model and "today".
    Again(Box<StoredOpening>),
    /// It cannot.
    NotCurrent(NotCurrent),
}

/// The code of `failure`, when it is an error of Accipiter.
fn code_of(failure: &CallFailure) -> Option<&str> {
    match failure {
        CallFailure::Neighbor(error) => Some(error.upstream.code.as_str()),
        CallFailure::Call(_) => None,
    }
}

/// Whether `failure` says that the session, or what it pinned, is no more.
pub(crate) fn ends_a_session(failure: &CallFailure) -> bool {
    code_of(failure).is_some_and(|code| ENDED.contains(&code))
}

/// `now` cut down to the whole step of PRF-6.18, in UTC.
fn whole_step(now: WallTime) -> WallTime {
    let step = i128::try_from(REFERENCE_TIME_STEP.as_nanos()).unwrap_or(1);
    let nanoseconds = now.unix_nanoseconds();
    WallTime::from_unix_nanoseconds(nanoseconds - nanoseconds.rem_euclid(step))
}

/// Opens the session of an opening for `caller`: on the current publication, its "today" on a whole
/// minute, or at the past moment `as_of` with the "today" it names, or that same instant (DSH-7.7). It
/// is asked for the longest life `capabilities` allow.
///
/// # Errors
///
/// The failure of the call.
pub(crate) async fn open_session(
    ports: &ViewingPorts,
    (caller, capabilities): (&Caller, &PersonCapabilities),
    as_of: Option<&ViewStateAsOf>,
) -> Result<OpenedSession, CallFailure> {
    let moment = |reference_time: Instant| SessionMoment {
        reference_time,
        time_zone: None,
        life: Some(capabilities.longest_session),
    };
    let opening = match as_of {
        Some(as_of) => {
            let today = as_of.reference_time.clone();
            SessionOpening::At {
                at: as_of.instant.clone(),
                moment: moment(today.unwrap_or_else(|| as_of.instant.clone())),
            }
        }
        None => {
            let now = whole_step(ports.clock.wall_time()).rfc3339();
            let now = now.and_then(|text| Instant::parse(&text));
            SessionOpening::Current(moment(
                now.ok_or_else(|| CallFailure::Call(Failure::internal()))?,
            ))
        }
    };
    let called = ports.accipiter.open_session(caller, &opening).await;
    called.outcome
}

/// Opens the session of `opening` again for `caller`, on the same publication, "today" and time zone.
///
/// # Errors
///
/// The failure of the call, when it says nothing of the publication or of the model.
pub(crate) async fn reopened(
    ports: &ViewingPorts,
    (caller, capabilities): (&Caller, &PersonCapabilities),
    opening: &StoredOpening,
) -> Result<Reopened, CallFailure> {
    let of = &opening.description;
    let asked = SessionOpening::Of {
        publication: of.publication.clone(),
        moment: SessionMoment {
            reference_time: of.reference_time.clone(),
            time_zone: Some(of.time_zone.clone()),
            life: Some(capabilities.longest_session),
        },
    };
    let not_current = |reason| Ok(Reopened::NotCurrent(NotCurrent(reason)));
    let opened = match ports.accipiter.open_session(caller, &asked).await.outcome {
        Ok(opened) => opened,
        Err(failure) => {
            return match code_of(&failure) {
                Some(code) if GONE.contains(&code) => {
                    not_current(PanelResultNotCurrentReason::PublicationGone)
                }
                Some(code) if MODEL_CHANGED.contains(&code) => {
                    not_current(PanelResultNotCurrentReason::ModelChanged)
                }
                _ => Err(failure),
            };
        }
    };
    // An opening that was of a past moment goes on there.
    let became_past = opened.description.kind == OpeningSessionKind::Past
        && of.kind == OpeningSessionKind::Current;
    if became_past {
        return not_current(PanelResultNotCurrentReason::PastOnly);
    }
    if opened.description.publication != of.publication {
        return not_current(PanelResultNotCurrentReason::PublicationGone);
    }
    if opened.model != opening.model {
        return not_current(PanelResultNotCurrentReason::ModelChanged);
    }
    Ok(Reopened::Again(Box::new(StoredOpening {
        ticket: opened.ticket,
        session: opened.identifier,
        description: opened.description,
        ..opening.clone()
    })))
}
