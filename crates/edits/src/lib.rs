//! Edits (8.5, number 28): applies an edit to a draft, all or none, and gives its inverse; the check
//! report and the change summary (CON-5 to CON-7).
//!
//! - [`CheckDefinition`], done by [`DefinitionCheck`]: the check of a version, which publishing needs
//!   (CON-16.7), and that of a library panel by [`as_dashboard`] and [`of_library_panel`].
//! - [`SummarizeChanges`]: the differences between two versions (CON-7), which the history shows
//!   (CON-16.6).
//! - [`PanelQueries`]: the port that says which queries a panel plans, which both need.
//!
//! Applying an edit is the port `ApplyEdit` of Storage, which already has its form; until an edit can
//! be saved it is done by [`NoEditYet`]. Neither trait
//! here knows a person: their documents go through Delivery before they leave (CON-1.25).

mod check;
mod edit;
mod queries;
mod summary;

pub use check::{
    CheckDefinition, CheckInput, CheckScope, DefinitionCheck, as_dashboard, of_library_panel,
};
pub use edit::NoEditYet;
pub use queries::{PanelQueries, QueryIdentity};
pub use summary::{SummarizeChanges, Version};

#[cfg(test)]
mod tests;
