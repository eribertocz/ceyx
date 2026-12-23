//! Reading the arguments of a command (ADM-7.1, ADM-7.5).

mod building;
mod invocation;

use std::collections::BTreeMap;
use std::ffi::OsString;

use building::{configuration_path, invocation_of};

pub(crate) use invocation::{AskedDays, Confirmation, Invocation, RepairRequest};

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
    /// `--from`, followed by the first day (ADM-7.15), or by the folder of a backup (REL-4.3).
    From,
    /// `--to`, followed by the last day (ADM-7.15), or by the folder of a backup (REL-4.3).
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
    /// `ceyx version` (REL-4.1).
    Version,
    /// `ceyx probe` (REL-4.2).
    Probe,
    /// `ceyx storage check` (ADM-7.9).
    StorageCheck,
    /// `ceyx storage rollback` (ADM-7.10).
    StorageRollback,
    /// `ceyx backup` (ADM-7.11).
    Backup,
    /// `ceyx backup verify` (REL-4.4).
    BackupVerify,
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
        words: &["version"],
        name: CommandName::Version,
        options: &[],
    },
    CommandEntry {
        words: &["probe"],
        name: CommandName::Probe,
        options: &[OptionName::Config],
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
        options: &[OptionName::Config, OptionName::Archive, OptionName::To],
    },
    CommandEntry {
        words: &["backup", "verify"],
        name: CommandName::BackupVerify,
        options: &[OptionName::Archive, OptionName::From],
    },
    CommandEntry {
        words: &["restore"],
        name: CommandName::Restore,
        options: &[
            OptionName::Config,
            OptionName::Archive,
            OptionName::From,
            OptionName::Confirm,
        ],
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
    invocation_of(
        entry.name,
        &options,
        configuration_path(&options, environment),
    )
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
