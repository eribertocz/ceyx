//! The lines a command prints on standard output (ADM-7.6), as text or, for `ceyx serve`, each
//! as one record of the technical log (REL-4.7).

use std::io::Write;
use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_configuration::Finding;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::backup::ArchiveFailure;
use ceyx_storage::store::ObjectName;
use ceyx_telemetry::{RecordLevel, text_line};

use crate::status::ExitStatus;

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
    /// The layout of the store read (STO-11.15).
    StorageLayout,
    /// The rollback of the layout (STO-11.15).
    StorageRollback,
    /// The archive of a backup written (STO-11.17).
    BackupWrite,
    /// The archive of a restore read and verified (STO-11.18).
    ArchiveRead,
    /// The store of a restore found empty (STO-11.18).
    StorageEmpty,
    /// The archive of a restore written into the store (STO-11.18).
    RestoreWrite,
    /// The schemas of this version (ADM-7.7).
    Schema,
    /// The issuer reachable and its discovery valid (SGN-2.2, SGN-2.12).
    IdentityDiscovery,
    /// The files of the company brand (ADM-10.2, ADM-10.5).
    Brand,
    /// The version of Accipiter inside those tested (ADM-4.1, CIN-5.1).
    AccipiterVersion,
    /// Accipiter reachable (ADM-2.3).
    AccipiterReady,
    /// The files of the brand written as content and named in the resources sequence
    /// (ADM-7.13).
    BrandStore,
    /// The server's step in the registry (ADM-7.13, STO-5.9).
    ServerRegister,
    /// The address of the configuration opened (ADM-7.13).
    ServerListen,
    /// The turn of the cleaning work taken (ADM-7.16).
    CleanTurn,
    /// The condemning phase of cleaning (STO-9.5).
    CleanCondemn,
    /// The deleting phase of cleaning (STO-9.7).
    CleanDelete,
    /// The digest of each day of the range (ADM-7.15).
    ActivityDays,
    /// The chains the digests list (ADM-7.15).
    ActivityChains,
    /// The signatures of the digests (ADM-7.15).
    ActivitySignatures,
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
            Self::StorageLayout => "storage.layout",
            Self::StorageRollback => "storage.rollback",
            Self::BackupWrite => "backup.write",
            Self::ArchiveRead => "archive.read",
            Self::StorageEmpty => "storage.empty",
            Self::RestoreWrite => "restore.write",
            Self::Schema => "schema",
            Self::IdentityDiscovery => "identity.discovery",
            Self::Brand => "brand",
            Self::AccipiterVersion => "accipiter.version",
            Self::AccipiterReady => "accipiter.ready",
            Self::BrandStore => "brand.store",
            Self::ServerRegister => "server.register",
            Self::ServerListen => "server.listen",
            Self::CleanTurn => "clean.turn",
            Self::CleanCondemn => "clean.condemn",
            Self::CleanDelete => "clean.delete",
            Self::ActivityDays => "activity.days",
            Self::ActivityChains => "activity.chains",
            Self::ActivitySignatures => "activity.signatures",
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

/// One problem of a step: its code, its place (empty when it has none) and the texts it
/// accepts (empty when it gives none). It never holds a value of the configuration (ADM-6.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Problem {
    /// The code of the registry, `CYX_…`.
    pub(crate) code: &'static str,
    /// The place: a JSON Pointer of the configuration, or empty.
    pub(crate) place: String,
    /// The accepted texts, in their order.
    pub(crate) accepted: Vec<String>,
}

impl Problem {
    /// The problem of the finding `finding` of the configuration.
    fn of_finding(finding: &Finding) -> Self {
        Self {
            code: finding.code().as_str(),
            place: finding.place().to_owned(),
            accepted: finding.accepted().to_vec(),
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
    /// The clock of the records, for `ceyx serve`; `None` for lines of text.
    records: Option<Arc<dyn Clock>>,
}

impl<'output> Lines<'output> {
    /// The lines written to `output` as text.
    pub(crate) fn new(output: &'output mut dyn Write) -> Self {
        Self {
            output,
            records: None,
        }
    }

    /// The lines written to `output` as records of the technical log, their time read from
    /// `clock` (REL-4.7).
    pub(crate) fn records(output: &'output mut dyn Write, clock: Arc<dyn Clock>) -> Self {
        Self {
            output,
            records: Some(clock),
        }
    }

    /// `ok <step>`.
    pub(crate) fn ok(&mut self, step: Step) -> Result<(), OutputBroken> {
        self.line(&format!("ok {}", step.name()))
    }

    /// `ok storage.layout changes <held> <written>`: the layout of the store and the one this
    /// version writes, the one line that carries more after `ok` (ADM-7.18).
    pub(crate) fn layout_changes(&mut self, held: u32, written: u32) -> Result<(), OutputBroken> {
        let step = Step::StorageLayout.name();
        self.line(&format!("ok {step} changes {held} {written}"))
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
        let problems: Vec<Problem> = findings.iter().map(Problem::of_finding).collect();
        self.problem_lines(step, problems)
    }

    /// One `FAIL` line per problem of `step`, in the order of their places compared byte by
    /// byte, then of their codes.
    pub(crate) fn problem_lines(
        &mut self,
        step: Step,
        mut problems: Vec<Problem>,
    ) -> Result<(), OutputBroken> {
        problems.sort_by(|first, second| {
            (first.place.as_bytes(), first.code.as_bytes())
                .cmp(&(second.place.as_bytes(), second.code.as_bytes()))
        });
        for problem in problems {
            let mut line = format!("FAIL {} {}", step.name(), problem.code);
            if !problem.place.is_empty() {
                line.push(' ');
                line.push_str(&problem.place);
            }
            if !problem.accepted.is_empty() {
                line.push_str(" accepted");
                for text in &problem.accepted {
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

    /// `ok <step>` when `names` holds none, else `FAIL <step> <code> <object>` with the code of
    /// `failure` for each, in their order. Tells whether it printed `ok`.
    pub(crate) fn listed<'names>(
        &mut self,
        step: Step,
        failure: &Failure,
        names: impl IntoIterator<Item = &'names ObjectName>,
    ) -> Result<bool, OutputBroken> {
        let mut names = names.into_iter().peekable();
        if names.peek().is_none() {
            return self.ok(step).map(|()| true);
        }
        names.try_for_each(|name| self.failure_at(step, failure, name))?;
        Ok(false)
    }

    /// `FAIL <step> <code>` for the failure of a backup or a restore, followed by the name of
    /// its object or entry when it has one that is an object name (STO-4.11): a name an archive
    /// gave that is not one is never printed, so that a line holds ASCII only and no text of
    /// the archive (ADM-7.6).
    pub(crate) fn archive_failure(
        &mut self,
        step: Step,
        failure: &ArchiveFailure,
    ) -> Result<(), OutputBroken> {
        match failure
            .object
            .as_deref()
            .and_then(|object| ObjectName::new(object).ok())
        {
            Some(object) => self.failure_at(step, &failure.failure, &object),
            None => self.failure(step, &failure.failure),
        }
    }

    /// `FAIL <step> CYX_INTERNAL`: an unexpected failure of `step` (CON-13.7).
    pub(crate) fn internal(&mut self, step: Step) -> Result<(), OutputBroken> {
        self.line(&format!(
            "FAIL {} {}",
            step.name(),
            ErrorCode::INTERNAL.as_str()
        ))
    }

    /// The last line of a command that ran: `passed` when `passed`, else `failed`; answers its
    /// exit status (ADM-7.2).
    pub(crate) fn verdict(&mut self, passed: bool) -> Result<ExitStatus, OutputBroken> {
        if passed {
            self.last(LastLine::Passed).map(|()| ExitStatus::Passed)
        } else {
            self.last(LastLine::Failed).map(|()| ExitStatus::Failed)
        }
    }

    /// `FAIL <step> <code>` for `failure` of `failed`, then `skip <step>` for each step of
    /// `later`.
    pub(crate) fn fail_then_skip(
        &mut self,
        failed: Step,
        failure: &Failure,
        later: &[Step],
    ) -> Result<(), OutputBroken> {
        self.failure(failed, failure)?;
        later.iter().try_for_each(|step| self.skip(*step))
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

    /// `line` and one line feed, in one write: as text, or as a record of level `error` for a
    /// failure and `info` for the rest (REL-4.7).
    fn line(&mut self, line: &str) -> Result<(), OutputBroken> {
        let Some(clock) = &self.records else {
            return self.text(&format!("{line}\n"));
        };
        let level = if is_failure(line) {
            RecordLevel::Error
        } else {
            RecordLevel::Info
        };
        let record = text_line(clock.wall_time(), level, line);
        self.text(&format!("{record}\n"))
    }
}

/// Whether `line` says that a step or the command failed (REL-4.7).
fn is_failure(line: &str) -> bool {
    line.starts_with("FAIL ")
        || [LastLine::Failed, LastLine::NotRun]
            .iter()
            .any(|last| last.text() == line)
}
