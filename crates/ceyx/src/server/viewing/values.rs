//! What the configuration says of Accipiter, of the visits of a person and of their panel calls
//! (CFG-3.18, CFG-4, CFG-7.3, CFG-7.15), read once at start.

use ceyx_configuration::{Configuration, KeyPath};
use ceyx_contracts::error::Failure;

/// The brake when the configuration does not hold its key (CFG-3.18).
const DEFAULT_BRAKE: u32 = 10;

/// The recent dashboards when the configuration does not hold their key (CFG-7.15).
const DEFAULT_RECENTS: usize = 50;

/// The panel calls of a person at once when the configuration does not hold their key (CFG-7.3).
const DEFAULT_PANEL_CALLS: usize = 2;

/// The settings of Accipiter, of the visits and of the panel calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ViewingValues {
    /// The address of Accipiter, `None` for an installation that names none (REL-3.9).
    pub(crate) address: Option<String>,
    /// Its resource identifier, which the audience of a token names (SGN-5.2).
    pub(crate) resource: Option<String>,
    /// The version the configuration states (CFG-4.3).
    pub(crate) version: Option<String>,
    /// The refused tokens in 60 seconds after which the installation brakes (SGN-5.7).
    pub(crate) brake: u32,
    /// The most dashboards kept as recent for a person (CON-19.7).
    pub(crate) recents: usize,
    /// The most panel calls of a person in course at once on this server (ADM-5.1).
    pub(crate) panel_calls: usize,
}

/// The key `table.name`.
///
/// # Errors
///
/// `CYX_INTERNAL` when it is not a key.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

impl ViewingValues {
    /// The settings of `configuration`, checked.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a number is outside its bounds, which the configuration refuses before a
    /// server starts.
    pub(crate) fn read(configuration: &Configuration) -> Result<Self, Failure> {
        let address = configuration.address(&key("accipiter", "address")?);
        let text = |name| {
            Ok(configuration
                .text(&key("accipiter", name)?)
                .map(str::to_owned))
        };
        let brake = configuration.integer(&key("accipiter", "invalid_token_brake")?);
        let count = |name, default| -> Result<usize, Failure> {
            let given = configuration.integer(&key("limits", name)?);
            given.map_or(Ok(default), |count| {
                usize::try_from(count).map_err(|_| Failure::internal())
            })
        };
        Ok(Self {
            address: address.map(str::to_owned),
            resource: text("resource")?,
            version: text("version")?,
            brake: brake.map_or(Ok(DEFAULT_BRAKE), |brake| {
                u32::try_from(brake).map_err(|_| Failure::internal())
            })?,
            recents: count("recent_dashboards", DEFAULT_RECENTS)?,
            panel_calls: count("panel_calls", DEFAULT_PANEL_CALLS)?,
        })
    }
}
