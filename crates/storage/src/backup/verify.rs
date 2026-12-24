//! Verifying the whole of an archive, an object at a time, before anything is written (STO-11.10,
//! STO-11.17, STO-11.18).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::Path;

use ceyx_archive::{ArchiveWriter, Entry};
use ceyx_crypto::sha256;

use super::names::{Kept, kept_of};
use super::objects::ArchiveObjects;
use super::same_bytes::SameBytes;
use super::{ArchiveCounts, ArchiveFailure};
use crate::layout::read_layout_sequence;
use crate::sequence::{
    ContentName, SequenceName, Step, StepNumber, first_gap, named_contents, step_in,
};
use crate::store::{ObjectName, unavailable};

/// An archive verified (STO-11.10): what a restore writes, in its order. It holds the names of the
/// objects, and reads each from the file when it is written (STO-11.17).
#[derive(Debug)]
pub struct VerifiedArchive {
    /// The objects of the archive.
    pub(super) objects: ArchiveObjects,
    /// The content objects, in the order of their names.
    pub(super) contents: BTreeMap<ObjectName, ContentName>,
    /// The sequences in the order of their names, each with the numbers of its steps.
    pub(super) sequences: BTreeMap<SequenceName, BTreeSet<StepNumber>>,
}

impl VerifiedArchive {
    /// What a restore of the archive writes (ADM-7.4).
    #[must_use]
    pub fn counts(&self) -> ArchiveCounts {
        ArchiveCounts {
            contents: self.contents.len(),
            steps: self.sequences.values().map(BTreeSet::len).sum(),
        }
    }
}

/// Reads the archive of `path` whole and verifies it (STO-11.10, STO-11.18). It refuses a file
/// that is not a ZIP file or is damaged; an entry compressed, encrypted or a directory; two
/// entries of one name; a name that is neither a content object nor a step of a kept sequence
/// (STO-11.16); a step over 5 000 000 bytes (CON-37.6) or a content over 64 000 000 bytes, before
/// it is read further. Then every content against its name (STO-3.1), every step against its
/// checksum and its number (CON-37.3), every sequence without a gap from its start (STO-11.13), every content a
/// step names present, and the layout sequence (STO-11.15). Each object is read, checked and let go
/// (STO-11.17). Nothing is written.
///
/// # Errors
///
/// `CYX_STO_ARCHIVE_INVALID` for each refusal, with the name of the entry when one is the
/// cause; `CYX_STO_UNAVAILABLE` when the file cannot be opened or read.
pub async fn verify_archive(path: &Path) -> Result<VerifiedArchive, ArchiveFailure> {
    let mut objects = ArchiveObjects::open(path)?;
    let mut found = Found::default();
    for index in 0..objects.count()? {
        let entry = objects.entry(index)?;
        found.note(&mut objects, index, &entry);
    }
    if let Some(name) = &found.not_kept {
        return Err(ArchiveFailure::invalid(Some(name)));
    }
    if let Some(damaged) = found.damaged.first() {
        return Err(ArchiveFailure::invalid(Some(damaged.as_str())));
    }
    for (sequence, numbers) in &found.sequences {
        verify_sequence(&objects, &found.contents, sequence, numbers).await?;
    }
    if read_layout_sequence(&objects).await.is_err() {
        return Err(ArchiveFailure::invalid(None));
    }
    Ok(VerifiedArchive {
        objects,
        contents: found.contents,
        sequences: found.sequences,
    })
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
    let mut again = ArchiveWriter::new(&mut same);
    for name in verified.objects.names() {
        let bytes = verified.objects.bytes(name)?;
        again
            .add(name.as_str(), &bytes)
            .map_err(|_| unavailable_failure())?;
    }
    again.finish().map_err(|_| unavailable_failure())?;
    if same.finish().map_err(|_| unavailable_failure())? {
        Ok(counts)
    } else {
        Err(ArchiveFailure::invalid(None))
    }
}

/// What the entries of an archive are, each read once in the order of the file.
#[derive(Default)]
struct Found {
    /// The content objects.
    contents: BTreeMap<ObjectName, ContentName>,
    /// The steps, by sequence.
    sequences: BTreeMap<SequenceName, BTreeSet<StepNumber>>,
    /// The content objects that do not match their name (STO-3.1).
    damaged: BTreeSet<ObjectName>,
    /// The first name that is neither a content nor a step of a kept sequence (STO-11.16).
    not_kept: Option<String>,
}

impl Found {
    /// Notes `entry`, the one numbered `index` of `objects`. Only its name is kept.
    fn note(&mut self, objects: &mut ArchiveObjects, index: usize, entry: &Entry) {
        let Some((name, kept)) = kept_of(&entry.name) else {
            self.not_kept.get_or_insert_with(|| entry.name.clone());
            return;
        };
        match kept {
            Kept::Content(content) => {
                if sha256(&entry.bytes) != content.digest() {
                    self.damaged.insert(name.clone());
                }
                self.contents.insert(name.clone(), content);
            }
            Kept::Step(sequence, number) => {
                self.sequences.entry(sequence).or_default().insert(number);
            }
        }
        objects.name(name, index);
    }
}

/// Verifies the steps `numbers` of `sequence`, one at a time: the numbers from its start without a
/// gap, each step checked (CON-37.3), and the content it names among `contents`.
///
/// # Errors
///
/// `CYX_STO_ARCHIVE_INVALID` with the name of the first step that is not so.
async fn verify_sequence(
    objects: &ArchiveObjects,
    contents: &BTreeMap<ObjectName, ContentName>,
    sequence: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
) -> Result<(), ArchiveFailure> {
    let last = match numbers.last() {
        Some(number) => step_of(objects, sequence, *number)?.1,
        None => None,
    };
    let every: Vec<StepNumber> = numbers.iter().copied().collect();
    let gap = first_gap(sequence, &every, last.as_ref());
    for number in numbers {
        let (object, step) = step_of(objects, sequence, *number)?;
        let invalid = || ArchiveFailure::invalid(Some(object.as_str()));
        if gap.is_some_and(|gap| gap < *number) {
            return Err(invalid());
        }
        let step = step.ok_or_else(invalid)?;
        for content in named_contents(objects, &step)
            .await
            .map_err(ArchiveFailure::unnamed)?
        {
            let named = content.object_name().map_err(ArchiveFailure::unnamed)?;
            if !contents.contains_key(&named) {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

/// The object of step `number` of `sequence`, and the step it holds, `None` when it is damaged.
fn step_of(
    objects: &ArchiveObjects,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<(ObjectName, Option<Step>), ArchiveFailure> {
    let object = sequence
        .step_object(number)
        .map_err(ArchiveFailure::unnamed)?;
    let bytes = objects.bytes(&object)?;
    let step = step_in(&bytes, sequence, number);
    Ok((object, step))
}
