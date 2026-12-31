//! The check of a version as a person receives it (CON-6.10, CON-16.7): the one report
//! `POST /entries/{entry}/check` answers and `publish` decides by.

use std::borrow::Cow;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{CheckReportDocument, Identity};
use ceyx_delivery::{Catalog, Deliver, Delivery};
use ceyx_edits::{
    CheckDefinition, CheckInput, CheckScope, Version, as_dashboard, of_library_panel,
};
use ceyx_library::version::{Definition, PublishCheck};

/// The check of the server, its reports as a person receives them.
#[derive(Clone, Copy)]
pub(super) struct DeliveredCheck<'a>(pub(super) &'a dyn CheckDefinition);

impl DeliveredCheck<'_> {
    /// The report of `scope` of the version `identity` of `entry`, which holds `definition`, after
    /// Delivery with `catalog` (CON-6.10). A library panel is checked as the only panel of a
    /// dashboard (CON-16.7).
    ///
    /// # Errors
    ///
    /// `CYX_CHECK_SCOPE_UNKNOWN` when the version has no such tab or panel (CON-6.6).
    pub(super) fn report(
        self,
        entry: &Identifier,
        (identity, definition): (&Identity, &Definition),
        scope: CheckScope<'_>,
        catalog: Option<&Catalog>,
    ) -> Result<CheckReportDocument, Failure> {
        let dashboard = match definition {
            Definition::Dashboard(dashboard) => Cow::Borrowed(dashboard.as_ref()),
            // The tab it is placed in to be checked is not one of its own.
            Definition::Panel(_) if matches!(scope, CheckScope::Tab(_)) => {
                return Err(Failure::new(ErrorCode::CHECK_SCOPE_UNKNOWN));
            }
            Definition::Panel(panel) => Cow::Owned(as_dashboard(entry, panel)?),
        };
        let report = self.0.check(&CheckInput {
            dashboard: entry,
            version: Version {
                identity,
                definition: &dashboard,
            },
            scope,
            catalog,
        })?;
        let report = Delivery.check_report(catalog, &dashboard, report);
        Ok(match definition {
            Definition::Dashboard(_) => report,
            Definition::Panel(_) => of_library_panel(report),
        })
    }
}

impl PublishCheck for DeliveredCheck<'_> {
    fn publishable(
        &self,
        entry: &Identifier,
        version: (&Identity, &Definition),
        catalog: Option<&Catalog>,
    ) -> Result<bool, Failure> {
        let report = self.report(entry, version, CheckScope::Whole, catalog)?;
        Ok(report.publishable)
    }
}
