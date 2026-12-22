//! The keys of the configuration the turns of Maintenance read (CFG-5.8, CFG-5.11, CFG-5.12,
//! CFG-5.15, CFG-6).

use std::time::Duration;

use ceyx_configuration::{Configuration, KeyPath};
use ceyx_contracts::error::Failure;

/// Who deletes what cleaning condemns (STO-9.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleaningBy {
    /// `server`: the servers take the turn, the default.
    Server,
    /// `command`: no server ever deletes; the operator runs `ceyx storage clean`.
    Command,
}

/// The settings of the turns of one server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaintenanceSettings {
    /// `storage.snapshot_every` (CFG-5.8).
    pub snapshot_every: Duration,
    /// `storage.snapshot_records` (CFG-5.8).
    pub snapshot_records: u64,
    /// `storage.removal_wait` (CFG-5.11).
    pub removal_wait: Duration,
    /// `storage.verify_every` (CFG-5.12).
    pub verify_every: Duration,
    /// `storage.cleaning_every` (CFG-5.15).
    pub cleaning_every: Duration,
    /// `storage.cleaning` (STO-9.9).
    pub cleaning: CleaningBy,
    /// `keep.activity`, in days (STO-8.5).
    pub keep_activity_days: u32,
    /// `keep.feeds_after_snapshot` (STO-5.5).
    pub keep_feeds: Duration,
    /// `keep.browser_bundles` (CFG-6.8).
    pub keep_bundles: Duration,
}

/// One day.
const DAY: Duration = Duration::from_hours(24);

/// The key `table.key`.
fn key(table: &str, name: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts(table, name).ok_or_else(Failure::internal)
}

/// The duration of `table.name` in `configuration`.
fn duration(configuration: &Configuration, table: &str, name: &str) -> Result<Duration, Failure> {
    configuration
        .duration(&key(table, name)?)
        .map(|duration| Duration::from_millis(duration.as_milliseconds()))
        .ok_or_else(Failure::internal)
}

impl MaintenanceSettings {
    /// The settings of `configuration`, read against the registry of this version.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a key whose default the registry always gives is missing.
    pub fn read(configuration: &Configuration) -> Result<Self, Failure> {
        let records = configuration
            .integer(&key("storage", "snapshot_records")?)
            .and_then(|records| u64::try_from(records).ok())
            .ok_or_else(Failure::internal)?;
        let cleaning = match configuration.choice(&key("storage", "cleaning")?) {
            Some("command") => CleaningBy::Command,
            Some("server") => CleaningBy::Server,
            _ => return Err(Failure::internal()),
        };
        let activity = duration(configuration, "keep", "activity")?;
        let keep_activity_days =
            u32::try_from(activity.as_secs() / DAY.as_secs()).map_err(|_| Failure::internal())?;
        Ok(Self {
            snapshot_every: duration(configuration, "storage", "snapshot_every")?,
            snapshot_records: records,
            removal_wait: duration(configuration, "storage", "removal_wait")?,
            verify_every: duration(configuration, "storage", "verify_every")?,
            cleaning_every: duration(configuration, "storage", "cleaning_every")?,
            cleaning,
            keep_activity_days,
            keep_feeds: duration(configuration, "keep", "feeds_after_snapshot")?,
            keep_bundles: duration(configuration, "keep", "browser_bundles")?,
        })
    }
}
