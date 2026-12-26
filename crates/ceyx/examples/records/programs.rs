//! The programs whose times are measured (PRF-8.3): the new one, which is this one, and the
//! reference, which is the one of the commit the records name, built as this one is. Each is
//! asked for a time of its own servers, or of its own code, in turns with the other: on the same
//! machine, store and data, so that what makes one slower makes the other slower too.
//!
//! This one starts the other, whatever its commit, in two ways that must stay as they are:
//! - as a server, with the variables of `installation::role` and the arguments `serve --config`;
//! - as `records day <file>`, which closes the day of the store the file names, once, and prints
//!   the line of `activity.day_close` ([`crate::day`]).

use std::io::Read;
use std::path::{Path, PathBuf};

/// What the name of a time of the reference starts with, before the name of its record.
const OF_THE_REFERENCE: &str = "reference.";

/// A program that is measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Program {
    /// This one, at its own path.
    New(PathBuf),
    /// The reference, at its path.
    Reference(PathBuf),
}

impl Program {
    /// The path of its executable.
    pub(crate) fn executable(&self) -> &Path {
        match self {
            Self::New(path) | Self::Reference(path) => path,
        }
    }

    /// The same program, copied to `folder`.
    fn copied_to(&self, folder: &Path) -> std::io::Result<Self> {
        let copied = |from: &Path, name: &str| {
            let to = folder.join(name);
            std::fs::copy(from, &to).map(|_| to)
        };
        Ok(match self {
            Self::New(path) => Self::New(copied(path, "new")?),
            Self::Reference(path) => Self::Reference(copied(path, "reference")?),
        })
    }

    /// What it is to a reader.
    fn title(&self) -> &'static str {
        match self {
            Self::New(_) => "the new program",
            Self::Reference(_) => "the reference",
        }
    }

    /// What the names of its times start with.
    pub(crate) fn prefix(&self) -> &'static str {
        match self {
            Self::New(_) => "",
            Self::Reference(_) => OF_THE_REFERENCE,
        }
    }
}

/// The programs to measure: the reference at `reference`, when there is one, and this one.
///
/// # Errors
///
/// A reference that is not there: nothing is measured then, for no time could be compared; or
/// the error of the operating system that hides the path of this one.
pub(crate) fn programs(reference: Option<PathBuf>) -> Result<Vec<Program>, String> {
    let new = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut programs = Vec::with_capacity(2);
    if let Some(path) = reference {
        if !path.is_file() {
            return Err("the reference is not there: no time can be compared".to_owned());
        }
        programs.push(Program::Reference(path));
    }
    programs.push(Program::New(new));
    Ok(programs)
}

/// `programs` as they are measured: a copy of each, all in the new folder `folder`, on the disk
/// and read whole. A file that a build has just left, or that was not read yet, starts slower than
/// one that was not touched for a while, whatever the program.
///
/// # Errors
///
/// The error of the operating system.
pub(crate) fn side_by_side(programs: Vec<Program>, folder: &Path) -> std::io::Result<Vec<Program>> {
    std::fs::create_dir_all(folder)?;
    let copies = programs.into_iter().map(|program| {
        let copied = program.copied_to(folder)?;
        // Windows writes to the disk only what a file open for writing holds.
        let written = std::fs::File::options()
            .write(true)
            .open(copied.executable())?;
        written.sync_all()?;
        Ok(copied)
    });
    let copies = copies.collect::<std::io::Result<Vec<Program>>>()?;
    for copy in &copies {
        read_whole(copy.executable())?;
    }
    Ok(copies)
}

/// Reads the file at `path` to its end, a part at a time.
fn read_whole(path: &Path) -> std::io::Result<()> {
    let mut file = std::fs::File::open(path)?;
    let mut part = vec![0; 1 << 20];
    while file.read(&mut part)? > 0 {}
    Ok(())
}

/// A measure of one program.
pub(crate) struct Turn<'a> {
    /// The program.
    pub(crate) program: &'a Program,
    /// How many measures were made before this one, of every program.
    pub(crate) number: usize,
}

/// `rounds` measures of each of `programs`, in turns: `measure` is called for each program once in
/// every round, and the one that is first in a round is the last in the next, so that neither
/// always comes after the other. The measures of each program, in the order of `programs`.
///
/// # Errors
///
/// The first error of `measure`.
pub(crate) async fn in_turns<Measure>(
    programs: &[Program],
    rounds: usize,
    mut measure: impl AsyncFnMut(Turn<'_>) -> Result<Measure, String>,
) -> Result<Vec<Vec<Measure>>, String> {
    let mut measures: Vec<Vec<Measure>> = Vec::new();
    measures.resize_with(programs.len(), || Vec::with_capacity(rounds));
    let mut number = 0;
    for round in 0..rounds {
        let mut turns: Vec<_> = programs.iter().zip(&mut measures).collect();
        if round % 2 == 1 {
            turns.reverse();
        }
        for (program, own) in turns {
            let answer = measure(Turn { program, number }).await;
            let of_which = |wrong| format!("{}: {wrong}", program.title());
            own.push(answer.map_err(of_which)?);
            number += 1;
        }
    }
    Ok(measures)
}
