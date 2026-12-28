//! What a plan is made from.

use ceyx_accipiter_client::Catalog;
use ceyx_contracts::generated::{
    DashboardDocument, OpeningSession, PanelRequestDocument, ViewStateDocument,
};

/// Everything a plan depends on: the same input gives the same bytes (ENG-4.1). It holds no clock:
/// "today" and the time zone are those of the session (CON-9.7, PRI-12).
#[derive(Clone, Copy, Debug)]
pub struct PlanInput<'a> {
    /// The definition, after Delivery for the person (ROL-4.1).
    pub definition: &'a DashboardDocument,
    /// The request: its asks, its screen and what it compares with (CON-9.8).
    pub request: &'a PanelRequestDocument,
    /// The view state that applies, in `complete` form (CON-8.2).
    pub view: &'a ViewStateDocument,
    /// The catalog of the person.
    pub catalog: &'a Catalog,
    /// The session of the opening (CON-9.12).
    pub session: &'a OpeningSession,
    /// The session of the moment to compare with, with `compare_to` (CON-10.12).
    pub then: Option<&'a OpeningSession>,
}
