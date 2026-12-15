//! The handler of `/capabilities`: the document for the identity that asks (CON-12).
//!
//! [`CapabilitiesHandler`] answers `GET /api/v1/capabilities` with `ceyx.capabilities` for the
//! role of the session that asks (CON-12.1, CON-12.2), with the fields of 0.2.0 (CON-12.5):
//! every field the contract requires, with the values the version that brings its function
//! gives it, so nothing it lists is refused by the server and nothing the server accepts is
//! missing from it (CON-12.4). It holds nothing of the model or of the business, no address of
//! another system and no name of a person (CON-12.3).
//!
//! The document of a role is computed once and kept until its `keep_until`, the configured
//! `limits.capabilities_keep` ahead (CON-12.3). Its identity (CON-1.5) is its strong `ETag`; a
//! request whose `If-None-Match` names it answers 304 with no body (CON-29.6). A document over
//! the limits of CON-12.9 is never sent.
//!
//! The session of the request is the composition root's: it gives the role of the session
//! through [`RoleOfRequest`], which refuses a request without a valid session.

mod document;
mod handler;
mod held;
mod values;

#[cfg(test)]
mod tests;

pub use handler::{CapabilitiesHandler, RoleFuture, RoleOfRequest};
pub use values::{CapabilitiesValues, NeighborVersions};
