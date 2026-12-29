//! What this Accipiter allows a person (`accipiter.capabilities`, CON-1.22).

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::time::Duration;

use ceyx_contracts::document::Node;

use crate::document::{field, integer, list, of_contract, text};

/// The times of the lane the queries of a person run in (PRF-4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneLimits {
    /// The longest a query may run.
    pub time_limit: Duration,
    /// The longest a query may wait in the queue of Accipiter.
    pub longest_wait: Duration,
}

/// The capabilities of Accipiter for one person: the version is the same for all, the functions and
/// the limits are the person's (ADM-4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonCapabilities {
    /// The version of Accipiter, `MAJOR.MINOR.PATCH`.
    pub version: String,
    /// The names of the functions the person has.
    pub functions: BTreeSet<String>,
    /// The most requests of the person at once (`concurrent_requests`, PRF-6.15).
    pub requests_at_once: NonZeroU32,
    /// The most requests of the person in a sliding minute (`requests_per_minute`, PRF-6.15).
    pub requests_per_minute: NonZeroU32,
    /// The times of the interactive lane.
    pub interactive: LaneLimits,
    /// The longest life a session may be asked for (CON-9.15).
    pub longest_session: Duration,
    /// The whole document as Accipiter gave it, with the members Ceyx does not know.
    pub as_read: Node,
}

/// The longest a query waits in the queue of Accipiter (PRF-4.4): its default for the lanes of
/// people and of programs. Accipiter publishes it in no document yet.
const LONGEST_WAIT: Duration = Duration::from_secs(10);

/// The capabilities `body` holds, an `accipiter.capabilities`; `None` when it is not one.
pub(crate) fn read_capabilities(body: &[u8]) -> Option<PersonCapabilities> {
    let document = of_contract(body, "accipiter.capabilities")?;
    let functions = list(&document, "functions")?
        .iter()
        .filter_map(|function| match function {
            Node::Text(name) => Some(name.clone()),
            _ => None,
        })
        .collect();
    let limits = field(&document, "limits")?;
    let count = |name: &str| {
        let count = u32::try_from(positive(limits, name)?).unwrap_or(u32::MAX);
        NonZeroU32::new(count)
    };
    Some(PersonCapabilities {
        version: text(&document, "accipiter_version")?.to_owned(),
        functions,
        requests_at_once: count("concurrent_requests")?,
        requests_per_minute: count("requests_per_minute")?,
        interactive: LaneLimits {
            time_limit: Duration::from_secs(positive(limits, "timeout_seconds")?),
            longest_wait: LONGEST_WAIT,
        },
        longest_session: Duration::from_secs(positive(&document, "max_session_seconds")?),
        as_read: document,
    })
}

/// The integer of the member `name` of `node`, when it is from 1.
fn positive(node: &Node, name: &str) -> Option<u64> {
    let integer = u64::try_from(integer(node, name)?).ok()?;
    (integer > 0).then_some(integer)
}
