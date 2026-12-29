//! The check of a definition.

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::CheckReportDocument;
use ceyx_delivery::Catalog;

use crate::summary::Version;

/// What is checked (CON-6.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckScope<'a> {
    /// The whole dashboard: the only scope whose report may be `publishable`.
    Whole,
    /// One tab.
    Tab(&'a Identifier),
    /// One panel.
    Panel(&'a Identifier),
}

/// Everything a report depends on: the same input gives the same findings (CON-6.2).
#[derive(Clone, Copy, Debug)]
pub struct CheckInput<'a> {
    /// The dashboard.
    pub dashboard: &'a Identifier,
    /// The version checked.
    pub version: Version<'a>,
    /// What of it is checked.
    pub scope: CheckScope<'a>,
    /// The catalog of the person; `None` when they have none now.
    pub catalog: Option<&'a Catalog>,
}

/// Checks a version of a dashboard (CON-6).
pub trait CheckDefinition: Send + Sync {
    /// The report of `input`.
    ///
    /// # Errors
    ///
    /// `CYX_CHECK_SCOPE_UNKNOWN` when the version has no such tab or panel (CON-6.6).
    fn check(&self, input: &CheckInput<'_>) -> Result<CheckReportDocument, Failure>;
}
