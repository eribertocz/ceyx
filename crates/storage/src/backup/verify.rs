//! Verifying an archive whole before anything is written (STO-11.10, STO-11.18).

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use ceyx_archive::{ArchiveError, Entry, read_archive, write_archive};

use super::names::{Kept, MOST_CONTENT_BYTES, kept_of, limit_of};
use super::objects::ArchiveObjects;
use super::same_bytes::SameBytes;
use super::{ArchiveCounts, ArchiveFailure};
use crate::layout::read_layout_sequence;
use crate::sequence::{
    ContentName, SequenceName, StepNumber, StepRead, first_gap, named_contents, read_content,
    read_step,
};
use crate::store::{ObjectName, unavailable};

/// An archive read whole and verified (STO-11.10): what a restore writes, in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedArchive {
    /// Every object of the archive.
    pub(super) objects: ArchiveObjects,
    /// The content objects, in the order of their names.
    pub(super) contents: Vec<(ObjectName, ContentName)>,
    /// The steps: the sequences in the order of their names, the steps of each in the order of
    /// their numbers.
    pub(super) steps: Vec<ObjectName>,
}

impl VerifiedArchive {
    /// What a restore of the archive writes (ADM-7.4).
    #[must_use]
    pub const fn counts(&self) -> ArchiveCounts {
        ArchiveCounts {
            contents: self.contents.len(),
            steps: self.steps.len(),
        }
    }
}

/// Reads the archive of `path` whole and verifies it (STO-11.10, STO-11.18). It refuses a file
/// that is not a ZIP file or is damaged; an entry compressed, encrypted or a directory; two
/// entries of one name; a name that is neither a content object nor a step of a kept sequence
/// (STO-11.16); a step over 5 000 000 bytes (CON-37.6) or a content over 64 000 000 bytes, before
/// it is read further. Then every content against its name (STO-3.1), every step against its
/// checksum and its number (CON-37.3), every sequence without a gap from its start (STO-11.13), every content a
/// step names present, and the layout sequence (STO-11.15). Nothing is written.
///
/// # Errors
///
/// `CYX_STO_ARCHIVE_INVALID` for each refusal, with the name of the entry when one is the
/// cause; `CYX_STO_UNAVAILABLE` when the file cannot be opened or read.
pub async fn verify_archive(path: &Path) -> Result<VerifiedArchive, ArchiveFailure> {
    let file = File::open(path).map_err(|_| ArchiveFailure::unnamed(unavailable()))?;
    let entries = read_archive(BufReader::new(file), limit_of).map_err(|error| match error {
        ArchiveError::Refused { entry, .. } => ArchiveFailure::invalid(entry.as_deref()),
        ArchiveError::InputOutput => ArchiveFailure::unnamed(unavailable()),
    })?;
    verify_entries(entries).await
}

/// Verifies the backup of `path` as [`verify_archive`] does, and besides that no byte of the file
/// is another than `ceyx backup` wrote (REL-4.4): the same objects give the same bytes
/// (STO-11.16), so what they give is compared with the file, piece by piece. A restore reads some fields of a ZIP
/// file nowhere, so it alone would not tell that one of them changed.
///
/// # Errors
///
/// Those of [`verify_archive`]; `CYX_STO_ARCHIVE_INVALID`, without an entry, when a byte differs.
pub async fn verify_backup(path: &Path) -> Result<ArchiveCounts, ArchiveFailure> {
    let verified = verify_archive(path).await?;
    let counts = verified.counts();
    let unavailable_failure = || ArchiveFailure::unnamed(unavailable());
    let held = File::open(path).map_err(|_| unavailable_failure())?;
    let mut same = SameBytes::new(held);
    write_archive(&mut same, &verified.objects.into_entries())
        .map_err(|_| unavailable_failure())?;
    if same.finish().map_err(|_| unavailable_failure())? {
        Ok(counts)
    } else {
        Err(ArchiveFailure::invalid(None))
    }
}

/// Verifies `entries`, read whole, as [`verify_archive`] says, after the reading of the file.
async fn verify_entries(entries: Vec<Entry>) -> Result<VerifiedArchive, ArchiveFailure> {
    let mut objects = ArchiveObjects::default();
    let mut contents = BTreeMap::new();
    let mut sequences: BTreeMap<SequenceName, Vec<StepNumber>> = BTreeMap::new();
    for entry in entries {
        let (name, kept) =
            kept_of(&entry.name).ok_or_else(|| ArchiveFailure::invalid(Some(&entry.name)))?;
        match kept {
            Kept::Content(content) => {
                contents.insert(name.clone(), content);
            }
            Kept::Step(sequence, number) => sequences.entry(sequence).or_default().push(number),
        }
        objects.insert(name, entry.bytes);
    }
    for (object, content) in &contents {
        if read_content(&objects, content, MOST_CONTENT_BYTES)
            .await
            .is_err()
        {
            return Err(ArchiveFailure::invalid(Some(object.as_str())));
        }
    }
    let mut steps = Vec::new();
    for (sequence, numbers) in &mut sequences {
        numbers.sort_unstable();
        steps.extend(verify_sequence(&objects, &contents, sequence, numbers).await?);
    }
    if read_layout_sequence(&objects).await.is_err() {
        return Err(ArchiveFailure::invalid(None));
    }
    Ok(VerifiedArchive {
        objects,
        contents: contents.into_iter().collect(),
        steps,
    })
}

/// The objects of the steps `numbers`, in increasing order, of `sequence`, each verified: the
/// numbers from its start without a gap, each step checked (CON-37.3), and the content it names among
/// `contents`.
async fn verify_sequence(
    objects: &ArchiveObjects,
    contents: &BTreeMap<ObjectName, ContentName>,
    sequence: &SequenceName,
    numbers: &[StepNumber],
) -> Result<Vec<ObjectName>, ArchiveFailure> {
    let mut steps = Vec::with_capacity(numbers.len());
    let last = match numbers.last() {
        Some(number) => read_step(objects, sequence, *number).await.ok(),
        None => None,
    };
    let last = match &last {
        Some(StepRead::Found(step)) => Some(step),
        _ => None,
    };
    let gap = first_gap(sequence, numbers, last);
    for number in numbers {
        let object = sequence
            .step_object(*number)
            .map_err(ArchiveFailure::unnamed)?;
        let invalid = || ArchiveFailure::invalid(Some(object.as_str()));
        if gap.is_some_and(|gap| gap < *number) {
            return Err(invalid());
        }
        let Ok(StepRead::Found(step)) = read_step(objects, sequence, *number).await else {
            return Err(invalid());
        };
        for content in named_contents(objects, &step)
            .await
            .map_err(ArchiveFailure::unnamed)?
        {
            let named = content.object_name().map_err(ArchiveFailure::unnamed)?;
            if !contents.contains_key(&named) {
                return Err(invalid());
            }
        }
        steps.push(object);
    }
    Ok(steps)
}
