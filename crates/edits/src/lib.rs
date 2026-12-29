//! Edits (8.5, number 28): applies an edit to a draft, all or none, and gives its inverse; the check
//! report and the change summary (CON-5 to CON-7).
//!
//! - [`CheckDefinition`]: the check of a version, which publishing needs (CON-16.7).
//! - [`SummarizeChanges`]: the differences between two versions (CON-7), which the history shows
//!   (CON-16.6).
//! - [`PanelQueries`]: the port that says which queries a panel plans, which both need.
//!
//! Applying an edit is the port `ApplyEdit` of Storage, which already has its form. Neither trait
//! here knows a person: their documents go through Delivery before they leave (CON-1.25).

mod check;
mod queries;
mod summary;

pub use check::{CheckDefinition, CheckInput, CheckScope};
pub use queries::{PanelQueries, QueryIdentity};
pub use summary::{SummarizeChanges, Version};
