//! The version a client speaks (CON-1.17): the version of the documents Ceyx writes for each
//! contract major a request may name (CON-29.4).

use ceyx_http_server::ContractMajor;

/// The version of the contracts of major 1 this release writes.
const MAJOR_ONE_VERSION: &str = "1.0.0";

/// The `contract_version` of a document answered to a client that speaks `major`. A request
/// that names no major, or a route outside `/api` and `/program`, is answered in
/// [`ContractMajor::NEWEST`] (CON-29.4).
#[must_use]
pub const fn document_version(major: ContractMajor) -> &'static str {
    match major {
        ContractMajor::One => MAJOR_ONE_VERSION,
    }
}
