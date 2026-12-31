//! The routes of folders, entries, lists and search (CON-27.1, CON-62 to CON-66, EXP-7.8).
//!
//! [`LibraryRoutes`] serves `GET /folders`, `GET /folders/{folder}`, `POST /folders`,
//! `POST /folders/{folder}/acts`, `GET /entries`, `POST /search`, `POST /entries`,
//! `GET /entries/{entry}`, `POST /entries/{entry}/acts`, `GET /entries/{entry}/versions`,
//! `GET /entries/{entry}/versions/{version}`, `GET /entries/{entry}/draft` and
//! `POST /entries/{entry}/check` for the person of the session ([`LibrarySessions`]). Each act is made on the state its body names (`on`), and `try` is a
//! boolean of the body, never a header (CON-26.6). Parameters are refused before any item is
//! read (CON-64.3); a request of a later version answers `CYX_NOT_YET_AVAILABLE` after the
//! session is checked and the body read, before the role (CON-62.5). What does not exist and
//! what may not be seen answer the same (PRI-8, ERR-1.5, CON-13.4). Lists and search come
//! from the index, paged by a cursor (CON-31); every other answer reads storage (STO-5.4).
//!
//! An act refused for want of a right is recorded before it is answered (CON-15.18).
//!
//! The composition root wires them into `ceyx serve` (row 22 of 0.3.0). Nothing here logs a
//! name, a text or an identifier of a person.

mod body;
mod check;
mod entries;
mod folders;
mod import;
mod parameters;
mod person;
mod publishing;
mod refusal;
mod refused;
mod routes;
mod versions;

pub use person::{ActedOn, LibraryPerson, LibrarySessions, OwnerFuture, PersonFuture};
pub use routes::LibraryRoutes;

#[cfg(test)]
mod tests;
