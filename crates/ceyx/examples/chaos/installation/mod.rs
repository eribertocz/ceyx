//! An installation of Ceyx for the programs that measure it and break it (PRF-8, PRF-9): real
//! servers, each a process of its own that runs `ceyx serve`, and a browser that signs invented
//! people in and asks what a person asks.
//!
//! A program is one executable with two roles ([`itself`]): it runs again as `ceyx`, with the
//! commands and the server of the composition root, a clock the program moves and an identity
//! provider in the process. So a server is killed as a machine that stops, and everything else
//! of it is what an installation runs.

pub(crate) mod configuration;
pub(crate) mod json;
pub(crate) mod provider;
pub(crate) mod role;
pub(crate) mod session;
pub(crate) mod shifted_clock;

// What needs a running server is left out of the tests of the programs, with the server itself:
// the tests of the server would run a second time in each.
#[cfg(not(test))]
pub(crate) mod browser;
#[cfg(not(test))]
pub(crate) mod itself;
#[cfg(not(test))]
pub(crate) mod process;
#[cfg(not(test))]
#[path = "../../../src/server/mod.rs"]
mod server;
#[cfg(not(test))]
mod serving;

/// The issuer of the invented people; `.invalid` is never served.
pub(crate) const ISSUER: &str = "https://login.example.invalid";

/// The client identifier of Ceyx at the provider.
pub(crate) const CLIENT_ID: &str = "ceyx-measured";

/// The host of the servers, which their invented certificate names.
pub(crate) const HOST: &str = "localhost";
