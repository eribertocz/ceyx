//! The tests of the closed table of routes, against the tables of `spec/contracts/http.md`,
//! of the checks of a request with that table (CON-26.5, CON-26.7, CON-26.8), and of the
//! routes the web door serves itself: the browser application, `ceyx.installation` and the
//! files of the brand.

mod checks;
mod development;
mod exempt;
mod files;
mod groups;
mod installation;
mod limits;
mod published;
mod support;
mod table;
mod versions;
