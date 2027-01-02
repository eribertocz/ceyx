//! An error of Accipiter, read and given the class of Ceyx (ERR-3).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorClass, RetryAfterSeconds};
use ceyx_contracts::generated::{ErrorUpstream, ErrorUpstreamClass, ErrorUpstreamDiagnosticsItem};

use crate::document::{field, integer, list, of_contract, text};
use crate::failure::NeighborError;

/// Accipiter's brake on tokens it refused: nothing is sent until its time passes (SGN-5.7).
pub(crate) const TOO_MANY_FAILURES: &str = "ACC_IDN_TOO_MANY_FAILURES";

/// The wait of a failure that states none: 30 seconds, that of Accipiter's own class
/// `unavailable` (Accipiter ERR-2.4).
pub(crate) const UNSTATED_WAIT: RetryAfterSeconds = RetryAfterSeconds::at_least_one(30);

/// The code of Menura for a name that is unknown or not authorized: it never says which.
const NAME_NOT_FOUND: &str = "E_NAME_NOT_FOUND";

/// The codes that are never tried again here: those that wait in the queue of PRF-6.15 and those
/// whose own text says how long the person waits (PRF-5.1, ADM-4.2, CON-13.11).
const NEVER_RETRIED: [&str; 5] = [
    "ACC_LIM_CONCURRENCY",
    "ACC_LIM_RATE",
    "ACC_LIM_QUOTA",
    "ACC_JOB_USER_QUOTA",
    TOO_MANY_FAILURES,
];

/// The codes whose class is too coarse, with the class of Ceyx (ERR-3.5). The rest of its codes
/// have the class of ERR-3.4.
const CLASSES_BY_CODE: [(&str, ErrorClass); 5] = [
    ("ACC_SES_MODEL_INCOMPATIBLE", ErrorClass::ModelChanged),
    ("ACC_JOB_PERMISSIONS_CHANGED", ErrorClass::NotAllowed),
    ("ACC_JOB_USER_QUOTA", ErrorClass::TooManyRequests),
    ("ACC_LIM_QUOTA", ErrorClass::TooManyRequests),
    (TOO_MANY_FAILURES, ErrorClass::Unavailable),
];

/// The error `body` holds, an `accipiter.error`, or `None` when it is not one. The wait is that of
/// the document, or `header`, the value of `Retry-After`.
pub(crate) fn read_problem(body: &[u8], header: Option<&[u8]>) -> Option<NeighborError> {
    let document = of_contract(body, "accipiter.error")?;
    let class = text(&document, "class")?;
    let diagnostics = match field(&document, "diagnostics") {
        None => None,
        Some(_) => Some(
            list(&document, "diagnostics")?
                .iter()
                .map(diagnostic)
                .collect::<Option<_>>()?,
        ),
    };
    let upstream = ErrorUpstream {
        // A class of a later version than those Ceyx knows is an unexpected failure.
        class: ErrorUpstreamClass::from_text(class).unwrap_or(ErrorUpstreamClass::Internal),
        code: text(&document, "code")?.to_owned(),
        diagnostics,
        location: text(&document, "location").map(str::to_owned),
        request_id: text(&document, "request_id")?.to_owned(),
    };
    let stated = integer(&document, "retry_after_seconds").or_else(|| {
        let header = std::str::from_utf8(header?).ok()?;
        header.trim().parse().ok()
    });
    let class = class_of(&upstream);
    Some(NeighborError {
        class,
        retry_after: stated
            .and_then(|seconds| u32::try_from(seconds).ok())
            .and_then(RetryAfterSeconds::new),
        defective_query: upstream.class == ErrorUpstreamClass::InvalidQuery
            && class == ErrorClass::Internal,
        upstream,
        message: text(&document, "message").unwrap_or_default().to_owned(),
    })
}

/// A diagnostic of a refused query, as Menura gave it.
fn diagnostic(node: &Node) -> Option<ErrorUpstreamDiagnosticsItem> {
    Some(ErrorUpstreamDiagnosticsItem {
        code: text(node, "code")?.to_owned(),
        location: text(node, "location").map(str::to_owned),
        message: text(node, "message")?.to_owned(),
    })
}

/// The class of Ceyx of `error`: that of its code (ERR-3.5), or else that of its class (ERR-3.4).
fn class_of(error: &ErrorUpstream) -> ErrorClass {
    let by_code = CLASSES_BY_CODE.iter().find(|(code, _)| *code == error.code);
    if let Some((_, class)) = by_code {
        return *class;
    }
    match error.class {
        ErrorUpstreamClass::Unauthenticated => ErrorClass::NotSignedIn,
        ErrorUpstreamClass::Forbidden => ErrorClass::NotAllowed,
        ErrorUpstreamClass::NotFound | ErrorUpstreamClass::Gone => ErrorClass::NotFound,
        ErrorUpstreamClass::InvalidQuery if error.code == NAME_NOT_FOUND => {
            ErrorClass::ModelChanged
        }
        ErrorUpstreamClass::ResultLimit | ErrorUpstreamClass::TooLarge => ErrorClass::Limit,
        ErrorUpstreamClass::RateLimited => ErrorClass::TooManyRequests,
        ErrorUpstreamClass::Cancelled => ErrorClass::Cancelled,
        ErrorUpstreamClass::Timeout => ErrorClass::Timeout,
        ErrorUpstreamClass::Unavailable => ErrorClass::Unavailable,
        ErrorUpstreamClass::NotImplemented => ErrorClass::NotYetAvailable,
        ErrorUpstreamClass::InvalidQuery
        | ErrorUpstreamClass::Conflict
        | ErrorUpstreamClass::Internal
        | ErrorUpstreamClass::InvalidRequest => ErrorClass::Internal,
    }
}

/// The wait Accipiter stated before `error` may be tried again; `None` when it is not tried again
/// here (PRF-5.1, ADM-4.2).
pub(crate) fn wait_before_retry(error: &NeighborError) -> Option<RetryAfterSeconds> {
    let may_pass = matches!(
        error.upstream.class,
        ErrorUpstreamClass::RateLimited | ErrorUpstreamClass::Unavailable
    );
    let is_retried = may_pass && !NEVER_RETRIED.contains(&error.upstream.code.as_str());
    error.retry_after.filter(|_| is_retried)
}
