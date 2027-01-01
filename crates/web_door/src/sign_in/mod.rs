//! The handlers of `GET /signin`, `GET /signin/return` and `GET /signin/return/{issuer}` (SGN-3,
//! SGN-3.18, CON-43.4, CON-45.1 to CON-45.5, REL-5.4, REL-5.5).
//!
//! [`SignInRoutes`] serves the three routes. `GET /signin` reads the place asked for from the query
//! parameter `place` (CON-45.1), answers a top-level navigation that arrives from another site
//! without the session cookie with the page of SGN-3.18 and nothing more (CON-45.2), and
//! otherwise starts an attempt and sends the person to the provider (302). `GET /signin/return`
//! accepts the provider's answer once, validates the ID token, reads the groups, works out the
//! role, keeps the person's record and creates the session, then answers the page of SGN-3.18,
//! which navigates to the kept path with the session cookie set. Every answer of the return
//! clears the attempt cookie (CON-45.4). Every failure of either route answers the page that
//! navigates to the screen of SGN-10.1 (CON-43.4), and one that is a refusal writes one log
//! line `sign_in_refused` that says why (CON-45.5, SGN-12.1); a scope of Accipiter that was not given
//! to a person who entered writes one line too (SGN-12.5).
//!
//! Every issuer entry ([`SignInEntry`]) signs people in at the same time (REL-5.1). A start names
//! its entry with the parameter `issuer`; with several entries, one that names none starts nothing
//! and answers the page that navigates to the sign-in screen (REL-5.4). The answer to an attempt is
//! accepted only at the return address of the entry the attempt keeps, before any call to a
//! provider (REL-5.5): nothing an answer or a page sends chooses an issuer.
//!
//! The page is answered with status 200, never a redirect status, so the first request that
//! carries the session cookie comes from Ceyx's own site (SGN-3.18, CON-45.3).
//!
//! Nothing here logs or prints a token, a code, a `state`, a cookie or a value of the
//! provider's answer (SGN-1.3, ENG-3.10).

mod arrival;
mod entries;
mod finish;
mod log;
mod page;
mod provider;
pub(crate) mod query;
mod routes;
mod start;

pub use entries::{IdentitySettings, SignInEntry};
pub use provider::{KnownProvider, ProviderHolder};
pub use routes::{RefusalCount, SignInRoutes};

#[cfg(test)]
mod tests;
