//! The lines a command prints on standard output (ADM-7.6).

use std::io::Write;

use ceyx_configuration::Finding;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::store::ObjectName;

/// A step of a command, named as its lines name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// The arguments of the command (ADM-7.5).
    Arguments,
    /// The file against its schema (ADM-2.3).
    Configuration,
    /// Each secret readable (ADM-2.3).
    Secrets,
    /// The local folder (STO-4.10).
    StorageFolder,
    /// The proof of the store (STO-4.2).
    StorageProof,
    /// The clock of object storage (STO-4.5).
    StorageClock,
    /// The credentials of object storage obtained (STO-4.19).
    StorageCredentials,
    /// The content objects verified against their names (STO-11.13).
    StorageContents,
    /// The sequences read from step 1 (STO-11.13).
    StorageSequences,
    /// The repair of what the check listed (STO-11.14).
    StorageRepair,
    /// The schemas of this version (ADM-7.7).
    Schema,
}

impl Step {
    /// The name of the step in a line.
    const fn name(self) -> &'static str {
        match self {
            Self::Arguments => "arguments",
            Self::Configuration => "configuration",
            Self::Secrets => "secrets",
            Self::StorageFolder => "storage.folder",
            Self::StorageProof => "storage.proof",
            Self::StorageClock => "storage.clock",
            Self::StorageCredentials => "storage.credentials",
            Self::StorageContents => "storage.contents",
            Self::StorageSequences => "storage.sequences",
            Self::StorageRepair => "storage.repair",
            Self::Schema => "schema",
        }
    }
}

/// The last line of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LastLine {
    /// Every step passed.
    Passed,
    /// A step failed.
    Failed,
    /// The command could not run.
    NotRun,
}

impl LastLine {
    /// The text of the line.
    const fn text(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Failed => "failed",
            Self::NotRun => "not run",
        }
    }
}

/// Standard output cannot be written: the command stops at once (ADM-7.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OutputBroken;

/// The writer of the lines of one command. A line holds only step names, codes, places and
/// accepted texts: never a value of the configuration or a secret (ADM-6.3).
pub(crate) struct Lines<'output> {
    /// Standard output.
    output: &'output mut dyn Write,
}

impl<'output> Lines<'output> {
    /// The lines written to `output`.
    pub(crate) fn new(output: &'output mut dyn Write) -> Self {
        Self { output }
    }

    /// `ok <step>`.
    pub(crate) fn ok(&mut self, step: Step) -> Result<(), OutputBroken> {
        self.line(&format!("ok {}", step.name()))
    }

    /// `skip <step>`.
    pub(crate) fn skip(&mut self, step: Step) -> Result<(), OutputBroken> {
        self.line(&format!("skip {}", step.name()))
    }

    /// One `FAIL` line per finding of `step`, in the order of their places compared byte by
    /// byte, then of their codes.
    pub(crate) fn problems(
        &mut self,
        step: Step,
        findings: &[Finding],
    ) -> Result<(), OutputBroken> {
        let mut sorted: Vec<&Finding> = findings.iter().collect();
        sorted.sort_by(|first, second| {
            (first.place().as_bytes(), first.code().as_str().as_bytes())
                .cmp(&(second.place().as_bytes(), second.code().as_str().as_bytes()))
        });
        for finding in sorted {
            let mut line = format!("FAIL {} {}", step.name(), finding.code().as_str());
            if !finding.place().is_empty() {
                line.push(' ');
                line.push_str(finding.place());
            }
            if !finding.accepted().is_empty() {
                line.push_str(" accepted");
                for text in finding.accepted() {
                    line.push(' ');
                    line.push_str(text);
                }
            }
            self.line(&line)?;
        }
        Ok(())
    }

    /// The lines of a command whose arguments are refused: `FAIL arguments
    /// CYX_ADM_ARGUMENTS_INVALID`, then `not run`.
    pub(crate) fn arguments_invalid(&mut self) -> Result<(), OutputBroken> {
        self.line(&format!(
            "FAIL {} {}",
            Step::Arguments.name(),
            ErrorCode::ADM_ARGUMENTS_INVALID.as_str()
        ))?;
        self.last(LastLine::NotRun)
    }

    /// `FAIL <step> <code>`: the code of `failure` only, without a place or a text.
    pub(crate) fn failure(&mut self, step: Step, failure: &Failure) -> Result<(), OutputBroken> {
        self.line(&format!("FAIL {} {}", step.name(), failure.code_text()))
    }

    /// `FAIL <step> <code> <object>`: the code of `failure` and the name of the object of
    /// storage it concerns.
    pub(crate) fn failure_at(
        &mut self,
        step: Step,
        failure: &Failure,
        object: &ObjectName,
    ) -> Result<(), OutputBroken> {
        self.line(&format!(
            "FAIL {} {} {}",
            step.name(),
            failure.code_text(),
            object.as_str()
        ))
    }

    /// `FAIL <step> CYX_INTERNAL`: an unexpected failure of `step` (CON-13.7).
    pub(crate) fn internal(&mut self, step: Step) -> Result<(), OutputBroken> {
        self.line(&format!(
            "FAIL {} {}",
            step.name(),
            ErrorCode::INTERNAL.as_str()
        ))
    }

    /// The last line.
    pub(crate) fn last(&mut self, last: LastLine) -> Result<(), OutputBroken> {
        self.line(last.text())
    }

    /// `text` as it is, after the last line.
    pub(crate) fn text(&mut self, text: &str) -> Result<(), OutputBroken> {
        self.bytes(text.as_bytes())
    }

    /// `bytes` as they are.
    pub(crate) fn bytes(&mut self, bytes: &[u8]) -> Result<(), OutputBroken> {
        self.output.write_all(bytes).map_err(|_| OutputBroken)
    }

    /// Writes everything that is still held.
    pub(crate) fn flush(&mut self) -> Result<(), OutputBroken> {
        self.output.flush().map_err(|_| OutputBroken)
    }

    /// `line` and one line feed, in one write.
    fn line(&mut self, line: &str) -> Result<(), OutputBroken> {
        self.text(&format!("{line}\n"))
    }
}
