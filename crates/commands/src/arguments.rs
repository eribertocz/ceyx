//! Reading the arguments of a command (ADM-7.1, ADM-7.5).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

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
        }
    }

    /// Whether the next argument is the value of the option.
    const fn takes_value(self) -> bool {
        match self {
            Self::Config | Self::Archive => true,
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
];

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
        /// The path of the archive, `--archive`.
        archive: PathBuf,
    },
    /// `ceyx restore`: the paths of the configuration and of the archive, and whether it acts
    /// (ADM-7.12).
    Restore {
        /// The path of the configuration: `--config`, else `CEYX_CONFIG`.
        configuration: PathBuf,
        /// The path of the archive, `--archive`.
        archive: PathBuf,
        /// Whether `--confirm` was given.
        confirmation: Confirmation,
    },
}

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
    match entry.name {
        CommandName::Serve => Ok(Invocation::Serve {
            configuration: configuration_path(&options, environment)?,
        }),
        CommandName::Check => Ok(Invocation::Check {
            configuration: configuration_path(&options, environment)?,
            print: options.contains_key(&OptionName::Print),
        }),
        CommandName::Schema => Ok(Invocation::Schema),
        CommandName::StorageCheck => {
            let repair = match (
                options.contains_key(&OptionName::Repair),
                options.contains_key(&OptionName::Confirm),
            ) {
                (false, false) => RepairRequest::None,
                (true, false) => RepairRequest::Unconfirmed,
                (true, true) => RepairRequest::Confirmed,
                (false, true) => return Err(ArgumentsInvalid),
            };
            Ok(Invocation::StorageCheck {
                configuration: configuration_path(&options, environment)?,
                repair,
            })
        }
        CommandName::StorageRollback => Ok(Invocation::StorageRollback {
            configuration: configuration_path(&options, environment)?,
        }),
        CommandName::Backup => Ok(Invocation::Backup {
            archive: archive_path(&options)?,
            configuration: configuration_path(&options, environment)?,
        }),
        CommandName::Restore => Ok(Invocation::Restore {
            archive: archive_path(&options)?,
            configuration: configuration_path(&options, environment)?,
            confirmation: if options.contains_key(&OptionName::Confirm) {
                Confirmation::Confirmed
            } else {
                Confirmation::Unconfirmed
            },
        }),
    }
}

/// The path of the archive: the value of `--archive` in `options`, a required option.
///
/// # Errors
///
/// [`ArgumentsInvalid`] when it is not given.
fn archive_path(
    options: &BTreeMap<OptionName, Option<String>>,
) -> Result<PathBuf, ArgumentsInvalid> {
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
    options: &BTreeMap<OptionName, Option<String>>,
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
fn read_options(
    entry: &CommandEntry,
    written: &[String],
) -> Result<BTreeMap<OptionName, Option<String>>, ArgumentsInvalid> {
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
