//! The command its name and its options make, with what it needs (ADM-7.5, REL-4.3).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ceyx_storage::backup::archive_in;

use super::invocation::{AskedDays, Confirmation, Invocation, RepairRequest};
use super::{ArgumentsInvalid, CommandName, OptionName, Options};
use crate::calendar::Day;

/// The environment variable that names the configuration when `--config` is not given
/// (CFG-1.1).
const CONFIGURATION_VARIABLE: &str = "CEYX_CONFIG";

/// The command `name` with `options`, on the configuration at `configuration`, which the commands
/// that read none do without; `ceyx probe` fails by itself when there is none (REL-4.2).
///
/// # Errors
///
/// [`ArgumentsInvalid`] when a required option is missing, a day is not one, or two options do
/// not go together.
pub(super) fn invocation_of(
    name: CommandName,
    options: &Options,
    configuration: Result<PathBuf, ArgumentsInvalid>,
) -> Result<Invocation, ArgumentsInvalid> {
    Ok(match name {
        CommandName::Schema => Invocation::Schema,
        CommandName::Version => Invocation::Version,
        CommandName::Probe => Invocation::Probe {
            configuration: configuration.ok(),
        },
        CommandName::BackupVerify => Invocation::BackupVerify {
            archive: archive_path(options, OptionName::From)?,
        },
        CommandName::Serve => Invocation::Serve {
            configuration: configuration?,
        },
        CommandName::Check => Invocation::Check {
            configuration: configuration?,
            print: options.contains_key(&OptionName::Print),
        },
        CommandName::StorageCheck => Invocation::StorageCheck {
            configuration: configuration?,
            repair: repair_of(options)?,
        },
        CommandName::StorageRollback => Invocation::StorageRollback {
            configuration: configuration?,
        },
        CommandName::StorageClean => Invocation::StorageClean {
            configuration: configuration?,
        },
        CommandName::Backup => Invocation::Backup {
            archive: archive_path(options, OptionName::To)?,
            configuration: configuration?,
        },
        CommandName::Restore => Invocation::Restore {
            archive: archive_path(options, OptionName::From)?,
            configuration: configuration?,
            confirmation: confirmation_of(options),
        },
        CommandName::ActivityVerify => Invocation::ActivityVerify {
            configuration: configuration?,
            days: days_of(options)?,
        },
    })
}

/// Whether `--confirm` is in `options` (ADM-7.4).
fn confirmation_of(options: &Options) -> Confirmation {
    if options.contains_key(&OptionName::Confirm) {
        Confirmation::Confirmed
    } else {
        Confirmation::Unconfirmed
    }
}

/// What `--repair` and `--confirm` of `options` ask.
///
/// # Errors
///
/// [`ArgumentsInvalid`] for `--confirm` without `--repair`.
fn repair_of(options: &Options) -> Result<RepairRequest, ArgumentsInvalid> {
    match (
        options.contains_key(&OptionName::Repair),
        options.contains_key(&OptionName::Confirm),
    ) {
        (false, false) => Ok(RepairRequest::None),
        (true, false) => Ok(RepairRequest::Unconfirmed),
        (true, true) => Ok(RepairRequest::Confirmed),
        (false, true) => Err(ArgumentsInvalid),
    }
}

/// The days `--from` and `--to` of `options` ask.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when a day is not a date of the calendar, or `--to` is before `--from`.
fn days_of(options: &Options) -> Result<AskedDays, ArgumentsInvalid> {
    let day = |name| match options.get(&name).cloned().flatten() {
        Some(text) => Day::parse(&text).map(Some).ok_or(ArgumentsInvalid),
        None => Ok(None),
    };
    let days = AskedDays {
        from: day(OptionName::From)?,
        to: day(OptionName::To)?,
    };
    match (days.from, days.to) {
        (Some(from), Some(to)) if to < from => Err(ArgumentsInvalid),
        _ => Ok(days),
    }
}

/// The path of the archive that `options` name: the value of `--archive`, or the archive of a
/// backup in the folder that `folder_option` names (REL-4.3).
///
/// # Errors
///
/// [`ArgumentsInvalid`] when neither or both are given.
fn archive_path(options: &Options, folder_option: OptionName) -> Result<PathBuf, ArgumentsInvalid> {
    let value = |option| options.get(&option).cloned().flatten();
    match (value(OptionName::Archive), value(folder_option)) {
        (Some(archive), None) => Ok(PathBuf::from(archive)),
        (None, Some(folder)) => Ok(archive_in(Path::new(&folder))),
        _ => Err(ArgumentsInvalid),
    }
}

/// The path of the configuration: the value of `--config` in `options`, else `CEYX_CONFIG`
/// read through `environment`.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when neither is given.
pub(super) fn configuration_path(
    options: &Options,
    environment: impl Fn(&'static str) -> Option<OsString>,
) -> Result<PathBuf, ArgumentsInvalid> {
    options
        .get(&OptionName::Config)
        .cloned()
        .flatten()
        .map(OsString::from)
        .or_else(|| environment(CONFIGURATION_VARIABLE))
        .map(PathBuf::from)
        .ok_or(ArgumentsInvalid)
}
