//! A dashboard as its reader receives it: the version they may view, after Delivery with their catalog
//! (CON-1.25), and what Accipiter allows them.

use std::sync::Arc;

use ceyx_accipiter_client::{Caller, Catalog, PersonCapabilities};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::{DashboardDocument, Identity};

use crate::failure::ViewingFailure;
use crate::pass::as_reader;
use crate::port::Reader;
use crate::ports::ViewingPorts;

/// A version of a dashboard, for its reader.
pub(crate) struct ReadDashboard {
    /// Which version.
    pub(crate) version: Identity,
    /// Its definition, after Delivery.
    pub(crate) definition: DashboardDocument,
    /// What Accipiter allows the reader.
    pub(crate) capabilities: Arc<PersonCapabilities>,
    /// The catalog of the reader, `None` when they have none now.
    pub(crate) catalog: Option<Arc<Catalog>>,
}

impl ReadDashboard {
    /// The version `version` of `dashboard`, or the published one, for `reader`.
    ///
    /// # Errors
    ///
    /// `CYX_LIB_NOT_FOUND` when they may not view it; the failure of Accipiter or of storage.
    pub(crate) async fn of(
        ports: &ViewingPorts,
        reader: &Reader,
        (dashboard, version): (&Identifier, Option<&Identity>),
    ) -> Result<Self, ViewingFailure> {
        let stored = ports.dashboards.published(reader, dashboard, version);
        let stored = stored.await?;
        let allowed =
            |caller: Caller| async move { ports.capabilities.of(&reader.person, &caller).await };
        let capabilities = as_reader(ports, &reader.session, allowed).await?;
        let catalog = ports.catalogs.catalog(&reader.person, reader.language);
        let catalog = catalog.await?;
        let definition = stored.definition.as_ref().clone();
        Ok(Self {
            version: stored.version,
            definition: ports.delivery.dashboard(catalog.as_deref(), definition),
            capabilities,
            catalog,
        })
    }
}
