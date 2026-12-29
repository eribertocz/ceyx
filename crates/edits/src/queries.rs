//! The queries a definition plans, which the planner gives through a port.

use ceyx_contracts::document::Identifier;
use ceyx_delivery::Catalog;

use crate::summary::Version;

/// The SHA-256 of a planned query: two queries are the same when it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct QueryIdentity(pub [u8; 32]);

/// Plans the queries of a panel in the default view, without a session and without asking anything:
/// the check counts them (CON-6.9) and the change summary compares them (CON-7.3). The composition
/// root wires it to the planner.
pub trait PanelQueries: Send + Sync {
    /// The queries the panel `panel` of `version` plans with `catalog`, each once, in their order;
    /// none for a panel that plans none or that the version does not have.
    fn of_panel(
        &self,
        version: Version<'_>,
        panel: &Identifier,
        catalog: Option<&Catalog>,
    ) -> Vec<QueryIdentity>;
}
