//! The person: `GET` and `PATCH /me`, and the person's sessions, `GET /me/sessions` and
//! `DELETE /me/sessions/{session}` (CON-19, CON-44, CON-46, SGN-4.6).
//!
//! [`MeRoutes`] serves the four routes for the person of the session of the request; a valid
//! session is all they ask, since every role a person signs in with holds `own_activity`
//! (ROL-2.5, CON-44.1).
//!
//! `GET /me` answers the person's own record (`ceyx.person`), with the step of its sequence as
//! its strong `ETag`, `"0"` before the first step; a person with no record reads the record
//! sign-in would write (CON-46.1, CON-46.5). A favorite or a pinned item that names nothing the
//! person may see is left out, and kept (CON-19.4, CON-46.7), as is a dashboard of `recent`, which opening it
//! writes (CON-19.7). The preferences follow the person, not the device:
//! every session of the person reads the same record (CON-19.8).
//!
//! `PATCH /me` reads `ceyx.person_change` strictly and answers its findings in the order of
//! CON-46.2. It takes only `preferences`, without what equals its default (CON-46.3),
//! `favorites` and `pinned`, each whole, followed by the stored ones the person may no longer
//! see (CON-46.6), and stores the record on the state `on` names,
//! without an activity record: a stale `on` answers `CYX_PERSON_STATE_CHANGED` and stores
//! nothing (CON-19.9, CON-46.4). It answers 200 with the record stored and its new `ETag`.
//!
//! `GET /me/sessions` answers the person's live sessions from every server, named by the index
//! (SGN-4.10), as `ceyx.sessions`: never an identifier, a token or a header (CON-44.1,
//! CON-44.2, CON-44.4). `DELETE /me/sessions/{session}` ends one of them on every server; any
//! other handle answers `CYX_HTTP_ROUTE_NOT_FOUND`, and ending the session that asks also
//! clears its cookie (CON-44.3).
//!
//! Nothing here logs or prints an identifier, a cookie or a token (SGN-1.3, ENG-3.10).

mod change;
mod defaults;
mod ending;
mod findings;
mod list;
mod record;
mod routes;
mod seen;

pub use routes::MeRoutes;

#[cfg(test)]
mod tests;
