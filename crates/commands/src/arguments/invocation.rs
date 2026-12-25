//! A command whose arguments are valid, with what it needs (ADM-7.1, ADM-7.5).

use std::path::PathBuf;

use crate::calendar::Day;

/// Whether a command that writes was given `--confirm` (ADM-7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirmation {
    /// No `--confirm`: the command shows what it would do and writes nothing.
    Unconfirmed,
    /// `--confirm`: the command acts.
    Confirmed,
}

/// What `ceyx storage check` is asked to repair (ADM-7.4, ADM-7.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RepairRequest {
    /// No `--repair`: the step `storage.repair` does not apply.
    None,
    /// `--repair` without `--confirm`: the step shows what it would do and deletes nothing.
    Unconfirmed,
    /// `--repair --confirm`: the step deletes what the check listed.
    Confirmed,
}

/// The days `ceyx activity verify` is asked for, both included, `from` never after `to`
/// (ADM-7.5, ADM-7.15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AskedDays {
    /// The first day, `--from`: without it, the first day with a digest.
    pub(crate) from: Option<Day>,
    /// The last day, `--to`: without it, the last closed day.
    pub(crate) to: Option<Day>,
}

/// A command whose arguments are valid, with what it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Invocation {
    /// `ceyx serve`: the path of the configuration (ADM-7.13).
    Serve {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
    },
    /// `ceyx check`: the path of the configuration, and whether `--print` was given.
    Check {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// Whether the effective configuration follows the last line.
        print: bool,
    },
    /// `ceyx schema`: no option, no configuration (ADM-7.7).
    Schema,
    /// `ceyx version`: no option, no configuration (REL-4.1).
    Version,
    /// `ceyx probe`: the path of the configuration, if there is one (REL-4.2).
    Probe {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`; `None` without either.
        configuration: Option<PathBuf>,
    },
    /// `ceyx storage check`: the path of the configuration and what to repair (ADM-7.9).
    StorageCheck {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// What `--repair` and `--confirm` ask.
        repair: RepairRequest,
    },
    /// `ceyx storage rollback`: the path of the configuration (ADM-7.10). It refuses with or
    /// without `--confirm` in this version, so whether it was given is not kept.
    StorageRollback {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
    },
    /// `ceyx backup`: the path of the configuration and of the archive (ADM-7.11).
    Backup {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// The path of the archive: `--archive`, or the archive in the folder of `--to`.
        archive: PathBuf,
    },
    /// `ceyx backup verify`: the path of the archive (REL-4.4).
    BackupVerify {
        /// The path of the archive: `--archive`, or the archive in the folder of `--from`.
        archive: PathBuf,
    },
    /// `ceyx restore`: the paths of the configuration and of the archive, and whether it acts
    /// (ADM-7.12).
    Restore {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// The path of the archive: `--archive`, or the archive in the folder of `--from`.
        archive: PathBuf,
        /// Whether `--confirm` was given.
        confirmation: Confirmation,
    },
    /// `ceyx storage clean`: the path of the configuration (ADM-7.16).
    StorageClean {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
    },
    /// `ceyx activity verify`: the path of the configuration and the days (ADM-7.15).
    ActivityVerify {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// The days asked, `--from` and `--to`.
        days: AskedDays,
    },
}
