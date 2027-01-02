//! Web door (8.5, number 33): the routes for the browser, the browser application and the health checks.
//!
//! It holds the closed table of routes ([`route_table`], CON-26.5): every route of CON-27 and
//! CON-28 with the version that brings it (CON-26.7), and the check of each ([`route_check`],
//! CON-29.2).
//!
//! From 0.2.0 the [`WebDoor`] is the handler of that table. It serves itself the routes that
//! need no other module: the browser application ([`Application`]: the entry document on
//! every screen path and the hashed static files, ADM-8.7), `ceyx.installation`
//! ([`InstallationValues`], CON-43.1) and the files of the brand ([`Brand`], CON-43.3). Every
//! other route goes to the handler the composition root gives for it
//! ([`WebDoor::with_handler`]).

pub mod activity;
pub mod admin;
pub mod capabilities;
pub mod cursor;
pub mod events;
pub mod health;
pub mod library;
pub mod me;
pub mod published;
pub mod sign_in;
pub mod sign_out;
pub mod viewing;

mod application;
mod brand;
mod contract_version;
mod door;
mod installation;
mod page;
mod route_check;
mod routes;

pub use application::Application;
pub use brand::Brand;
pub use contract_version::document_version;
pub use door::{DoorLimit, GateFuture, RequestGate, WebDoor};
pub use installation::InstallationValues;
pub use route_check::{RouteCheck, route_check};
pub use routes::route_table;

#[cfg(test)]
mod tests;
