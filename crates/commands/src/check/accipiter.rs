//! The steps `accipiter.version` and `accipiter.ready` of `ceyx check` (ADM-2.3, ADM-4.1): the
//! configured version against those this Ceyx was tested with (CIN-5.1), and whether Accipiter can
//! be reached.

use std::sync::Arc;

use ceyx_accipiter_client::{Accipiter, AccipiterClient};
use ceyx_configuration::{Configuration, KeyPath};
use ceyx_contracts::error::{Failure, RetryAfterErrorCode};
use ceyx_http_client::HttpClient;

use super::compatibility::AccipiterVersions;
use crate::lines::{Lines, OutputBroken, Problem, Step};
use crate::reach::Reach;
use crate::runtime::on_current_thread;

/// The key of the version of Accipiter (CFG-4.3).
const VERSION_KEY: &str = "accipiter.version";

/// The key of its address (CFG-4.1).
const ADDRESS_KEY: &str = "accipiter.address";

/// Runs `accipiter.version` when `configuration` writes that key, and tells whether it passed;
/// prints nothing and passes when it does not (ADM-7.6).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(super) fn version(
    configuration: &Configuration,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let Some((place, version)) = place_and(VERSION_KEY, |key| configuration.text(key)) else {
        return Ok(true);
    };
    let (code, accepted) = match AccipiterVersions::tested() {
        Some(tested) if tested.hold(version) => {
            return lines.ok(Step::AccipiterVersion).map(|()| true);
        }
        Some(tested) => (
            RetryAfterErrorCode::ADM_ACCIPITER_UNSUPPORTED.as_str(),
            tested.accepted(),
        ),
        None => (Failure::internal().code_text(), Vec::new()),
    };
    let problem = Problem {
        code,
        place,
        accepted,
    };
    lines
        .problem_lines(Step::AccipiterVersion, vec![problem])
        .map(|()| false)
}

/// Runs `accipiter.ready` when `configuration` has the address of Accipiter, asking it through
/// `reach`, and tells whether it passed; prints nothing and passes when it has none.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(super) fn ready(
    configuration: &Configuration,
    reach: &Reach<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let Some((place, address)) = place_and(ADDRESS_KEY, |key| configuration.address(key)) else {
        return Ok(true);
    };
    let code = match reach.http() {
        Ok(http) if answers(address, &http, reach) => {
            return lines.ok(Step::AccipiterReady).map(|()| true);
        }
        Ok(_) => RetryAfterErrorCode::ADM_NEIGHBOR_UNAVAILABLE.as_str(),
        Err(failure) => failure.code_text(),
    };
    let problem = Problem {
        code,
        place,
        accepted: Vec::new(),
    };
    lines
        .problem_lines(Step::AccipiterReady, vec![problem])
        .map(|()| false)
}

/// Whether the Accipiter at `address`, asked through `http`, says that it is ready.
fn answers(address: &str, http: &HttpClient, reach: &Reach<'_, '_>) -> bool {
    let clock = Arc::clone(&reach.ports.clock);
    let randomness = Arc::clone(&reach.ports.randomness);
    let accipiter = AccipiterClient::new(address, http.clone(), clock, randomness);
    on_current_thread(accipiter.ready()).is_some_and(|called| called.outcome.is_ok())
}

/// The place of the key `key` and what `value_of` gives for it, when it gives something.
fn place_and<'text>(
    key: &str,
    value_of: impl Fn(&KeyPath) -> Option<&'text str>,
) -> Option<(String, &'text str)> {
    let key = KeyPath::parse(key)?;
    Some((key.pointer(), value_of(&key)?))
}
