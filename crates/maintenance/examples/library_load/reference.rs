//! The start of the reference beside that of the new program (STO-12.7, PRF-8.3): on the same
//! machine, installation, snapshot and delay, so that a slow machine is told from a slow program.
//!
//! The reference is this same measurement built over the code of the commit the records name; its
//! path is in `CEYX_LOAD_REFERENCE`. It is asked for one start, `start <prefix> <installation>
//! <snapshot>`, and answers one line. Its time is told beside that of the new one: the bound
//! judges the new program alone.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::ContentName;

use crate::report::Row;
use crate::run::Run;
use crate::start_row::time_start;

/// The variable that holds the path of the reference, as the job `records` gives it.
pub(crate) const REFERENCE: &str = "CEYX_LOAD_REFERENCE";

/// The first argument that asks for one start.
const START: &str = "start";

/// The name of the row.
const ROW: &str = "STO-12.7 beside the reference";

/// How long a start took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StartTime {
    /// Until the server was ready.
    pub(crate) ready: Duration,
    /// The time the processor gave it, where the operating system says it.
    pub(crate) processor: Option<Duration>,
}

impl StartTime {
    /// It, for a reader.
    pub(crate) fn told(self) -> String {
        let processor = self.processor.map_or_else(
            || "an unknown time".to_owned(),
            |time| format!("{:.1} s", time.as_secs_f64()),
        );
        format!(
            "{:.1} s, with {processor} of the processor",
            self.ready.as_secs_f64()
        )
    }

    /// The line the reference answers with: milliseconds.
    pub(crate) fn line(self) -> String {
        let processor = self
            .processor
            .map_or_else(|| "-".to_owned(), |time| time.as_millis().to_string());
        format!("{START} {} {processor}", self.ready.as_millis())
    }

    /// The time in `answer`, what the reference printed; `None` when it is no such line.
    pub(crate) fn of_answer(answer: &str) -> Option<Self> {
        let mut words = answer.split_whitespace();
        let (START, ready, processor, None) =
            (words.next()?, words.next()?, words.next()?, words.next())
        else {
            return None;
        };
        let milliseconds = |text: &str| text.parse().ok().map(Duration::from_millis);
        Some(Self {
            ready: milliseconds(ready)?,
            processor: match processor {
                "-" => None,
                time => Some(milliseconds(time)?),
            },
        })
    }
}

/// The reference, and where the run is.
#[derive(Clone, Debug)]
pub(crate) struct Reference {
    /// The path of its executable.
    pub(crate) program: PathBuf,
    /// The prefix of the run in the bucket.
    pub(crate) prefix: String,
}

/// One start asked of this program by the one that measures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AskedStart {
    /// The prefix of its run in the bucket.
    pub(crate) prefix: String,
    /// The installation.
    installation: String,
    /// The snapshot.
    snapshot: ContentName,
}

impl AskedStart {
    /// The start that `arguments`, those of the program, ask for; `None` when they ask for none.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] for arguments that are not those of a start.
    pub(crate) fn of(arguments: &[String]) -> Result<Option<Self>, Failure> {
        match arguments {
            [] => Ok(None),
            [start, prefix, installation, snapshot] if start == START => Ok(Some(Self {
                prefix: prefix.clone(),
                installation: installation.clone(),
                snapshot: content_name(snapshot).ok_or_else(Failure::internal)?,
            })),
            _ => Err(Failure::internal()),
        }
    }

    /// Makes it on `run`: how long it took.
    ///
    /// # Errors
    ///
    /// The failure of the start.
    pub(crate) async fn make(&self, run: &Run) -> Result<StartTime, Failure> {
        let installation = run.installation(&self.installation);
        let started = time_start(run, &installation, Some(&self.snapshot)).await?;
        Ok(started.time)
    }
}

/// The content whose object is named `text`, `content/<64 hexadecimal digits>/<generation>`.
fn content_name(text: &str) -> Option<ContentName> {
    let (digits, generation) = text.strip_prefix("content/")?.split_once('/')?;
    let mut digest = [0_u8; 32];
    if digits.len() != 2 * digest.len() {
        return None;
    }
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(2 * index..2 * index + 2)?, 16).ok()?;
    }
    ContentName::new(digest, generation.parse().ok()?).ok()
}

/// The row of one start of the reference of `run` on `installation` from `snapshot`, beside
/// `new`, that of the new program. A reference that does not start fails the row, which compares
/// nothing then; a run without one says so.
pub(crate) async fn beside_the_reference(
    run: &Run,
    installation: &str,
    snapshot: &ContentName,
    new: StartTime,
) -> Row {
    let Some(reference) = run.reference.clone() else {
        let measured = format!("no reference: {REFERENCE} is not set");
        return Row::new(ROW, measured, Vec::new());
    };
    match start_of(reference, installation, snapshot).await {
        Some(old) => {
            let ratio = new.ready.as_secs_f64() / old.ready.as_secs_f64();
            let measured = format!(
                "new {}; reference {}; new / reference {ratio:.3}",
                new.told(),
                old.told()
            );
            Row::new(ROW, measured, Vec::new())
        }
        None => Row::new(
            ROW,
            "not measured".to_owned(),
            vec!["the reference starts".to_owned()],
        ),
    }
}

/// How long one start of `reference` took, on `installation` from `snapshot`; `None` when it gave
/// no time.
async fn start_of(
    reference: Reference,
    installation: &str,
    snapshot: &ContentName,
) -> Option<StartTime> {
    let snapshot = snapshot.object_name().ok()?;
    let mut command = Command::new(reference.program);
    command
        .args([START, &reference.prefix, installation, snapshot.as_str()])
        .env_remove(REFERENCE)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit());
    let output = tokio::task::spawn_blocking(move || command.output()).await;
    let output = output.ok()?.ok()?;
    if !output.status.success() {
        return None;
    }
    StartTime::of_answer(&String::from_utf8(output.stdout).ok()?)
}
