//! The routes of Administration of 0.3.0, under `/api/v1/admin` (CON-67, ADM-3).
//!
//! [`AdminRoutes`] serves the closed list of CON-67.1 and no other route: the people
//! (`ceyx.admin_person`, a page of 50), the sessions of another person and ending one, forgetting
//! a person, the personal folders (`ceyx.admin_personal_folder`), Health (`ceyx.health`),
//! verifying the chains of a range of days (`ceyx.activity_verification`) and downloading its
//! records. Each route needs its action (`people`, `library_admin`, `operate` or `activity`,
//! ROL-2.5): a person without it is refused with `CYX_ADM_NOT_ADMINISTRATOR` (ADM-3.1), and a
//! refused act is recorded (ADM-1.2). A `{person}` or a `{session}` that does not exist answers
//! 404 `CYX_HTTP_ROUTE_NOT_FOUND`, the same as a person of someone else (PRI-8, CON-67.8). Every
//! answer is `Cache-Control: no-store`, as every answer of `/api`.
//!
//! What the routes need of the sessions of the server ([`AdminSessions`]) and what Health reads
//! of it ([`HealthPorts`]) are the composition root's. Nothing here logs an identifier, a name,
//! a token or a record.

mod asker;
mod days;
mod download;
mod folders;
mod forget;
mod groups;
mod health;
mod path;
mod people;
mod query;
mod refusal;
mod routes;
mod sessions;
mod verify;

pub use asker::{AdminAsker, AdminFuture, AdminSessions, LiveSession};
pub use groups::NamedGroups;
pub use health::{
    AccipiterObserved, DamageFound, HealthFuture, HealthPorts, Observed, ProviderObserved,
    ServerAlive,
};
pub use routes::AdminRoutes;

#[cfg(test)]
pub(crate) mod tests;
