//! What an answer of Viewing says when it fails (CON-13.9, CON-13.10, ERR-3).

use ceyx_accipiter_client::{CallFailure, NeighborError};
use ceyx_contracts::document::{JsonPointer, SafeInteger};
use ceyx_contracts::error::{ErrorClass, ErrorCode, Failure, RetryAfterSeconds};
use ceyx_contracts::generated::{
    ErrorClass as DocumentClass, ErrorContract, ErrorDocument, ErrorSource, ErrorUpstream, Uuid,
};

/// The version of `ceyx.error` written.
const ERROR_VERSION: &str = "1.0.0";

/// The start of the codes of Accipiter: any other is of Menura (CNV-2.2).
const ACCIPITER_PREFIX: &str = "ACC_";

/// Why a request of a route, an ask of a call or a query of one has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewingFailure {
    /// A failure of Ceyx.
    Ceyx(Failure),
    /// An error of a neighbor, never renamed (ERR-3.1).
    Neighbor {
        /// The error.
        error: Box<NeighborError>,
        /// The place of the definition its `location` came from, when it came from one (CON-13.9).
        place: Option<JsonPointer>,
        /// Whether the server already sent it again (PRF-5.5).
        is_retried: bool,
    },
    /// What a later version brings (CON-26.7).
    NotYet(&'static str),
}

impl From<Failure> for ViewingFailure {
    fn from(failure: Failure) -> Self {
        Self::Ceyx(failure)
    }
}

impl From<CallFailure> for ViewingFailure {
    fn from(failure: CallFailure) -> Self {
        Self::of_call(failure, false)
    }
}

impl ViewingFailure {
    /// The failure `failure` of a call that names no place of the definition.
    pub(crate) fn of_call(failure: CallFailure, is_retried: bool) -> Self {
        match failure {
            CallFailure::Call(failure) => Self::Ceyx(failure),
            CallFailure::Neighbor(error) => Self::Neighbor {
                error,
                place: None,
                is_retried,
            },
        }
    }

    /// `CYX_ADM_CALL_TIMEOUT`: the call reached its time (PRF-4.11).
    pub(crate) const fn timeout() -> Self {
        Self::Ceyx(Failure::new(ErrorCode::ADM_CALL_TIMEOUT))
    }

    /// The class of the failure.
    #[must_use]
    pub fn class(&self) -> ErrorClass {
        match self {
            Self::Ceyx(failure) => failure.class(),
            Self::Neighbor { error, .. } => error.class,
            Self::NotYet(_) => ErrorCode::NOT_YET_AVAILABLE.class(),
        }
    }

    /// The `ceyx.error` of the failure, in the request `request_id`.
    #[must_use]
    pub fn document(&self, request_id: &Uuid) -> ErrorDocument {
        match self {
            Self::Ceyx(failure) => of_ceyx(failure, request_id),
            Self::NotYet(version) => {
                let failure = Failure::new(ErrorCode::NOT_YET_AVAILABLE);
                ErrorDocument {
                    available_in: Some((*version).to_owned()),
                    ..of_ceyx(&failure, request_id)
                }
            }
            Self::Neighbor {
                error,
                place,
                is_retried,
            } => ErrorDocument {
                class: class_of(error.class),
                code: error.upstream.code.clone(),
                message: error.message.clone(),
                source: if error.upstream.code.starts_with(ACCIPITER_PREFIX) {
                    ErrorSource::Accipiter
                } else {
                    ErrorSource::Menura
                },
                retried: is_retried.then_some(true),
                retry_after_seconds: error.retry_after.and_then(seconds),
                upstream: Some(upstream_of(error, place.as_ref())),
                ..of_ceyx(&Failure::internal(), request_id)
            },
        }
    }
}

/// The `ceyx.error` of the failure `failure` of Ceyx.
fn of_ceyx(failure: &Failure, request_id: &Uuid) -> ErrorDocument {
    ErrorDocument {
        accepted: None,
        available_in: None,
        class: class_of(failure.class()),
        code: failure.code_text().to_owned(),
        contract: ErrorContract::CeyxError,
        contract_version: ERROR_VERSION.to_owned(),
        findings: None,
        findings_omitted: None,
        limit: None,
        location: None,
        message: failure.message().to_owned(),
        request_id: request_id.clone(),
        retried: None,
        retry_after_seconds: failure.retry_after_seconds().and_then(seconds),
        source: ErrorSource::Ceyx,
        upstream: None,
    }
}

/// The class of the contract for `class`.
fn class_of(class: ErrorClass) -> DocumentClass {
    DocumentClass::from_text(class.name()).unwrap_or(DocumentClass::Internal)
}

/// The seconds of `wait`.
fn seconds(wait: RetryAfterSeconds) -> Option<SafeInteger> {
    SafeInteger::new(i64::from(wait.get()))
}

/// What the person is told of the error itself: a pointer into a query names nothing they wrote, so
/// it is the place of the panel it came from, or left out; and a refusal for permissions says no name
/// (CON-13.9, ERR-3.3, PRI-8).
fn upstream_of(error: &NeighborError, place: Option<&JsonPointer>) -> ErrorUpstream {
    let mut upstream = error.upstream.clone();
    upstream.location = place.map(|place| place.as_str().to_owned());
    if error.class == ErrorClass::NotAllowed {
        upstream.location = None;
        upstream.diagnostics = None;
    }
    for diagnostic in upstream.diagnostics.iter_mut().flatten() {
        diagnostic.location = None;
    }
    upstream
}
