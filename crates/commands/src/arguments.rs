//! Reading the arguments of a command (ADM-7.1, ADM-7.5).

mod invocation;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

use crate::calendar::Day;

pub(crate) use invocation::{AskedDays, Confirmation, Invocation, RepairRequest};

/// The environment variable that names the configuration when `--config` is not given
/// (CFG-1.1).
const CONFIGURATION_VARIABLE: &str = "CEYX_CONFIG";

/// An option of ADM-7.5 that a command of this version reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OptionName {
    /// `--config`, followed by the path of the configuration.
    Config,
    /// `--print`, alone (CFG-1.6).
    Print,
    /// `--repair`, alone (STO-11.1).
    Repair,
    /// `--confirm`, alone (ADM-7.4).
    Confirm,
    /// `--archive`, followed by the path of the archive (STO-11.4, STO-11.10).
    Archive,
    /// `--from`, followed by the first day (ADM-7.15).
    From,
    /// `--to`, followed by the last day (ADM-7.15).
    To,
}

impl OptionName {
    /// The option as it is written.
    const fn text(self) -> &'static str {
        match self {
            Self::Config => "--config",
            Self::Print => "--print",
            Self::Repair => "--repair",
            Self::Confirm => "--confirm",
            Self::Archive => "--archive",
            Self::From => "--from",
            Self::To => "--to",
        }
    }

    /// Whether the next argument is the value of the option.
    const fn takes_value(self) -> bool {
        match self {
            Self::Config | Self::Archive | Self::From | Self::To => true,
            Self::Print | Self::Repair | Self::Confirm => false,
        }
    }
}

/// A command of the table of this version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommandName {
    /// `ceyx serve` (ADM-7.13).
    Serve,
    /// `ceyx check` (ADM-2.3).
    Check,
    /// `ceyx schema` (ADM-7.7).
    Schema,
    /// `ceyx storage check` (ADM-7.9).
    StorageCheck,
    /// `ceyx storage rollback` (ADM-7.10).
    StorageRollback,
    /// `ceyx backup` (ADM-7.11).
    Backup,
    /// `ceyx restore` (ADM-7.12).
    Restore,
    /// `ceyx storage clean` (ADM-7.16).
    StorageClean,
    /// `ceyx activity verify` (ADM-7.15).
    ActivityVerify,
}

/// One row of the table of commands: its words, its name and the options it reads.
struct CommandEntry {
    /// The words of the command, as written in ADM-7.1.
    words: &'static [&'static str],
    /// The command.
    name: CommandName,
    /// The options of ADM-7.5 the command reads.
    options: &'static [OptionName],
}

/// The table of commands of this version: the commands of ADM-7.1 it runs. A command of
/// ADM-7.1 enters this closed list with the issue that brings it.
const COMMANDS: &[CommandEntry] = &[
    CommandEntry {
        words: &["serve"],
        name: CommandName::Serve,
        options: &[OptionName::Config],
    },
    CommandEntry {
        words: &["check"],
        name: CommandName::Check,
        options: &[OptionName::Config, OptionName::Print],
    },
    CommandEntry {
        words: &["schema"],
        name: CommandName::Schema,
        options: &[],
    },
    CommandEntry {
        words: &["storage", "check"],
        name: CommandName::StorageCheck,
        options: &[OptionName::Config, OptionName::Repair, OptionName::Confirm],
    },
    CommandEntry {
        words: &["storage", "rollback"],
        name: CommandName::StorageRollback,
        options: &[OptionName::Config, OptionName::Confirm],
    },
    CommandEntry {
        words: &["backup"],
        name: CommandName::Backup,
        options: &[OptionName::Config, OptionName::Archive],
    },
    CommandEntry {
        words: &["restore"],
        name: CommandName::Restore,
        options: &[OptionName::Config, OptionName::Archive, OptionName::Confirm],
    },
    CommandEntry {
        words: &["storage", "clean"],
        name: CommandName::StorageClean,
        options: &[OptionName::Config],
    },
    CommandEntry {
        words: &["activity", "verify"],
        name: CommandName::ActivityVerify,
        options: &[OptionName::Config, OptionName::From, OptionName::To],
    },
];

/// The options written after the words of a command, each with its value when it takes one.
type Options = BTreeMap<OptionName, Option<String>>;

/// The arguments are not those of ADM-7.5: `CYX_ADM_ARGUMENTS_INVALID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArgumentsInvalid;

/// Reads `arguments`, the arguments after the program name, with `environment` for
/// `CEYX_CONFIG`.
///
/// # Errors
///
/// [`ArgumentsInvalid`] for every refusal of ADM-7.5 and for an argument that is not Unicode.
pub(crate) fn read_arguments(
    arguments: impl IntoIterator<Item = OsString>,
    environment: impl Fn(&'static str) -> Option<OsString>,
) -> Result<Invocation, ArgumentsInvalid> {
    let arguments = arguments
        .into_iter()
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ArgumentsInvalid)?;
    let entry = command_of(&arguments).ok_or(ArgumentsInvalid)?;
    let options = read_options(entry, arguments.get(entry.words.len()..).unwrap_or(&[]))?;
    if entry.name == CommandName::Schema {
        return Ok(Invocation::Schema);
    }
    invocation_of(
        entry.name,
        &options,
        configuration_path(&options, environment)?,
    )
}

/// The command `name` with `options`, on the configuration at `configuration`.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when a required option is missing, a day is not one, or two options do
/// not go together.
fn invocation_of(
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
fn configuration_path(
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

/// The row of the table whose words begin `arguments`, the longest when several do.
fn command_of(arguments: &[String]) -> Option<&'static CommandEntry> {
    COMMANDS
        .iter()
        .filter(|entry| {
            entry.words.len() <= arguments.len()
                && entry
                    .words
                    .iter()
                    .zip(arguments)
                    .all(|(word, argument)| word == argument)
        })
        .max_by_key(|entry| entry.words.len())
}

/// The options `written` after the words of the command of `entry`, each with its value when
/// it takes one.
///
/// # Errors
///
/// [`ArgumentsInvalid`] for an option the command does not read, one written twice, or a
/// value missing.
fn read_options(entry: &CommandEntry, written: &[String]) -> Result<Options, ArgumentsInvalid> {
    let mut options = BTreeMap::new();
    let mut rest = written.iter();
    while let Some(argument) = rest.next() {
        let option = entry
            .options
            .iter()
            .copied()
            .find(|option| option.text() == argument)
            .ok_or(ArgumentsInvalid)?;
        let value = if option.takes_value() {
            Some(rest.next().ok_or(ArgumentsInvalid)?.clone())
        } else {
            None
        };
        if options.insert(option, value).is_some() {
            return Err(ArgumentsInvalid);
        }
    }
    Ok(options)
}
