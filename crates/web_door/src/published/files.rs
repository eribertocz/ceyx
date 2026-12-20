//! The files under `/contracts/{version}/` and `/tokens/{version}/` (CON-27.4): those of the
//! folder `contracts/` of the repository at the release of this server, embedded when it is
//! built, each served as `application/json` with `no-cache` (CON-29.7).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{Caching, Reply, ReplyBody, Status};

include!(concat!(env!("OUT_DIR"), "/published_files.rs"));

/// The version of the release of this server, as `MAJOR.MINOR.PATCH` (CON-27.4).
const RELEASE: &str = env!("CARGO_PKG_VERSION");

/// The start of the paths of the published contracts.
const CONTRACTS_START: &str = "/contracts/";

/// The start of the paths of the published tokens.
const TOKENS_START: &str = "/tokens/";

/// The name of the one file under `/tokens/{version}/` (CON-23).
const TOKENS_NAME: &str = "ceyx.design_tokens.json";

/// The path of `target`, before any `?`.
fn path_of(target: &str) -> &str {
    target.split_once('?').map_or(target, |(path, _)| path)
}

/// What follows `start` and the version of this release in the path of `target`, or `None`
/// when the path names another version.
fn under_release<'target>(target: &'target str, start: &str) -> Option<&'target str> {
    path_of(target)
        .strip_prefix(start)?
        .strip_prefix(RELEASE)?
        .strip_prefix('/')
}

/// The answer of `GET /contracts/{version}/…` for `target`: the schema, example or file of the
/// test kit it names; `CYX_HTTP_ROUTE_NOT_FOUND` for another version or a path that names no
/// file (CON-27.4).
pub(crate) fn contracts_reply(target: &str) -> Reply {
    under_release(target, CONTRACTS_START)
        .and_then(|name| {
            CONTRACT_FILES
                .binary_search_by(|(file, _)| file.as_bytes().cmp(name.as_bytes()))
                .ok()
        })
        .and_then(|index| CONTRACT_FILES.get(index))
        .map_or_else(not_found, |(_, bytes)| file_reply(bytes))
}

/// The answer of `GET /tokens/{version}/…` for `target`: the design tokens (CON-23);
/// `CYX_HTTP_ROUTE_NOT_FOUND` for another version or another name (CON-27.4).
pub(crate) fn tokens_reply(target: &str) -> Reply {
    if under_release(target, TOKENS_START) == Some(TOKENS_NAME) {
        file_reply(TOKENS_FILE)
    } else {
        not_found()
    }
}

/// A published file: JSON, revalidated at every use (CON-29.7).
fn file_reply(bytes: &[u8]) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(bytes.to_vec())).with_caching(Caching::Revalidate)
}

/// The answer for a path that names no published file (CON-27.4).
fn not_found() -> Reply {
    Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
}
