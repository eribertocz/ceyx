//! The command its name and its options make, with what it needs (ADM-7.5).

use std::ffi::OsString;
use std::path::PathBuf;

use super::invocation::{AskedDays, Confirmation, Invocation, RepairRequest};
use super::{ArgumentsInvalid, CommandName, OptionName, Options};
use crate::calendar::Day;

/// The environment variable that names the configuration when `--config` is not given
/// (CFG-1.1).
const CONFIGURATION_VARIABLE: &str = "CEYX_CONFIG";

/// The command `name` with `options`, on the configuration at `configuration`.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when a required option is missing, a day is not one, or two options do
/// not go together.
pub(super) fn invocation_of(
    name: CommandName,
    options: &Options,
    configuration: PathBuf,
) -> Result<Invocation, ArgumentsInvalid> {
    Ok(match name {
        CommandName::Serve => Invocation::Serve { configuration },
        CommandName::Check => Invocation::Check {
            configuration,
            print: options.contains_key(&OptionName::Print),
        },
        CommandName::Schema => Invocation::Schema,
        CommandName::StorageCheck => Invocation::StorageCheck {
            configuration,
            repair: repair_of(options)?,
        },
        CommandName::StorageRollback => Invocation::StorageRollback { configuration },
        CommandName::StorageClean => Invocation::StorageClean { configuration },
        CommandName::Backup => Invocation::Backup {
            archive: archive_path(options)?,
            configuration,
        },
        CommandName::Restore => Invocation::Restore {
            archive: archive_path(options)?,
            configuration,
            confirmation: if options.contains_key(&OptionName::Confirm) {
                Confirmation::Confirmed
            } else {
                Confirmation::Unconfirmed
            },
        },
        CommandName::ActivityVerify => Invocation::ActivityVerify {
            configuration,
            days: days_of(options)?,
        },
    })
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

/// The path of the archive: the value of `--archive` in `options`, a required option.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when it is not given.
fn archive_path(options: &Options) -> Result<PathBuf, ArgumentsInvalid> {
    options
        .get(&OptionName::Archive)
        .cloned()
        .flatten()
        .map(PathBuf::from)
        .ok_or(ArgumentsInvalid)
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
