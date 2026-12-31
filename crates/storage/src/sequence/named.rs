//! What a step names, and where a sequence starts (STO-11.13): the one reading of them that the
//! check, the repair, the backup and the restore share.
//!
//! A step names content only where its contract says so: `stored.snapshot` of `ceyx.edit`,
//! `first_version`, `published.content` and `draft.content` of `ceyx.entry_state`, `parts` of `ceyx.folder_tree`,
//! `snapshot` and `condemned` of `ceyx.work_step`, `parts` of `ceyx.activity_joined` and `files`
//! of `ceyx.bundles`; and what the content it names names in turn: `parts` of `ceyx.snapshot`
//! and `files` of `ceyx.bundle_files`. A body that does not read strictly names nothing: its
//! owner refuses it when it reads it. Nothing here logs a step, a body or a content.

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, ReadDocument,
    canonical_bytes, read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    read_activity_joined, read_bundle_files, read_bundles, read_edit, read_entry_state,
    read_folder_tree, read_snapshot, read_work_step,
};
use ceyx_text::normalization::is_nfc;

use crate::removal::end_reason_of;
use crate::sequence::{ContentName, SequenceName, Step, StepNumber, read_content};
use crate::store::{ObjectStore, ReadOutcome, corrupt};

/// The one version of the contracts read here.
const VERSION: &str = "1.0.0";

/// The most bytes of a step, and so of its body (CON-37.6).
const MOST_STEP_BYTES: u64 = 5_000_000;

/// The greatest depth of a step (CON-37.6).
const DEEPEST_STEP: u32 = 32;

/// The most bytes of a content that names others: a `ceyx.bundle_files` (CON-60), more than a
/// `ceyx.snapshot` (CON-54.5).
const MOST_NAMING_BYTES: u64 = 32_000_000;

/// The greatest depth of a content that names others (CON-54.5, CON-60).
const DEEPEST_NAMING: u32 = 4;

/// The prefix of an identity before its hexadecimal digits (CON-1.5).
const IDENTITY_PREFIX: &str = "sha256:";

/// The sequences whose first steps cleaning removes (STO-9.10).
const CLEANED_SEQUENCE: &str = "registry";

/// The prefixes of the sequences whose first steps cleaning removes (STO-9.10).
const CLEANED_PREFIXES: [&str; 2] = ["feeds/", "work/"];

/// The sequence whose steps go one by one (STO-9.10 item 5).
const BUNDLES: &str = "bundles";

/// The content `step` names, and what that content names in turn, each once, in the order they
/// are named.
///
/// # Errors
///
/// The failure of the store, other than a damaged content: what a content that is absent or
/// damaged would name is not known, and the step already names that content.
pub(crate) async fn named_contents(
    store: &dyn ObjectStore,
    step: &Step,
) -> Result<Vec<ContentName>, Failure> {
    let (own, inner) = named_by(step);
    let mut named = own;
    for (content, contract) in inner {
        match read_content(store, &content, MOST_NAMING_BYTES).await {
            Ok(ReadOutcome::Found(bytes)) => named.extend(named_in(&bytes, contract)),
            Ok(ReadOutcome::Absent) => {}
            Err(failure) if failure == corrupt() => {}
            Err(failure) => return Err(failure),
        }
    }
    let mut once = Vec::with_capacity(named.len());
    for content in named {
        if !once.contains(&content) {
            once.push(content);
        }
    }
    Ok(once)
}

/// The content the body of `step` names, and which of them name others, with their contract.
fn named_by(step: &Step) -> (Vec<ContentName>, Vec<(ContentName, ContractName)>) {
    let read = step.document().body.as_ref().and_then(|body| {
        let contract = ContractName::from_name(&body.contract)?;
        let bytes = canonical_bytes(&body.as_read);
        let read = read_as(&bytes, contract, MOST_STEP_BYTES, DEEPEST_STEP)?;
        Some((contract, read))
    });
    let Some((contract, read)) = read else {
        return (Vec::new(), Vec::new());
    };
    match contract {
        ContractName::Edit => (named_by_edit(&read).into_iter().collect(), Vec::new()),
        ContractName::EntryState => (named_by_entry(&read), Vec::new()),
        ContractName::FolderTree => (named_by_tree(&read), Vec::new()),
        ContractName::ActivityJoined => (named_by_joined(&read), Vec::new()),
        ContractName::WorkStep => named_by_work(&read),
        ContractName::Bundles => named_by_bundles(&read),
        _ => (Vec::new(), Vec::new()),
    }
}

/// The snapshot the `ceyx.edit` `read` names, if any (STO-6.1, CON-5.22).
fn named_by_edit(read: &ReadDocument) -> Option<ContentName> {
    let snapshot = read_edit(read).ok()?.stored?.snapshot?;
    let digits = snapshot.identity.as_str().strip_prefix(IDENTITY_PREFIX)?;
    content_of(digits, snapshot.generation.get())
}

/// The first version, the published content and the restored draft the `ceyx.entry_state` `read`
/// names (CON-48).
fn named_by_entry(read: &ReadDocument) -> Vec<ContentName> {
    let Ok(state) = read_entry_state(read) else {
        return Vec::new();
    };
    let published = state.published.as_ref().map(|published| &published.content);
    let draft = state.draft.as_ref().map(|draft| &draft.content);
    std::iter::once(&state.first_version)
        .chain(published)
        .chain(draft)
        .filter_map(|name| content_of(&name.sha256, name.generation.get()))
        .collect()
}

/// The parts the `ceyx.folder_tree` `read` names (CON-49).
fn named_by_tree(read: &ReadDocument) -> Vec<ContentName> {
    read_folder_tree(read)
        .map(|document| document.parts)
        .unwrap_or_default()
        .iter()
        .filter_map(|part| content_of(&part.content.sha256, part.content.generation.get()))
        .collect()
}

/// The parts of the day the `ceyx.activity_joined` `read` names.
fn named_by_joined(read: &ReadDocument) -> Vec<ContentName> {
    read_activity_joined(read)
        .map(|document| document.parts)
        .unwrap_or_default()
        .iter()
        .filter_map(|part| content_of(&part.sha256, part.generation.get()))
        .collect()
}

/// The snapshot, which names its parts, and the condemned list the `ceyx.work_step` `read` names.
fn named_by_work(read: &ReadDocument) -> (Vec<ContentName>, Vec<(ContentName, ContractName)>) {
    let Ok(document) = read_work_step(read) else {
        return (Vec::new(), Vec::new());
    };
    let snapshot = document
        .snapshot
        .and_then(|name| content_of(&name.sha256, name.generation.get()));
    let condemned = document
        .condemned
        .and_then(|name| content_of(&name.sha256, name.generation.get()));
    (
        snapshot.into_iter().chain(condemned).collect(),
        snapshot
            .map(|name| (name, ContractName::Snapshot))
            .into_iter()
            .collect(),
    )
}

/// The lists of files the `ceyx.bundles` `read` names, each of which names its files.
fn named_by_bundles(read: &ReadDocument) -> (Vec<ContentName>, Vec<(ContentName, ContractName)>) {
    let lists: Vec<ContentName> = read_bundles(read)
        .map(|document| document.versions)
        .unwrap_or_default()
        .iter()
        .filter_map(|version| content_of(&version.files.sha256, version.files.generation.get()))
        .collect();
    let naming = lists
        .iter()
        .map(|name| (*name, ContractName::BundleFiles))
        .collect();
    (lists, naming)
}

/// What the content `bytes` of `contract` names: the parts of a snapshot, or the files of a
/// browser application.
fn named_in(bytes: &[u8], contract: ContractName) -> Vec<ContentName> {
    let Some(read) = read_as(bytes, contract, MOST_NAMING_BYTES, DEEPEST_NAMING) else {
        return Vec::new();
    };
    if contract == ContractName::Snapshot {
        let parts = read_snapshot(&read).map(|document| document.parts);
        return parts
            .unwrap_or_default()
            .iter()
            .filter_map(|part| content_of(&part.content.sha256, part.content.generation.get()))
            .collect();
    }
    let files = read_bundle_files(&read).map(|document| document.files);
    files
        .unwrap_or_default()
        .iter()
        .filter_map(|file| content_of(&file.content.sha256, file.content.generation.get()))
        .collect()
}

/// `bytes` read strictly as `contract`, of at most `most` bytes and `deepest` levels, or `None`.
fn read_as(bytes: &[u8], contract: ContractName, most: u64, deepest: u32) -> Option<ReadDocument> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(most)?,
        depth: MaxDepth::new(deepest)?,
    };
    let versions = [ContractVersion::parse(VERSION)?];
    read_document(bytes, contract, &versions, limits, &is_nfc).ok()
}

/// The content of the SHA-256 written `digits` and of `generation`, or `None` when they are out
/// of the form their contract gives them.
fn content_of(digits: &str, generation: i64) -> Option<ContentName> {
    let mut digest = [0_u8; 32];
    if digits.len() != digest.len() * 2 {
        return None;
    }
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    ContentName::new(digest, u32::try_from(generation).ok()?).ok()
}

/// The first gap of `sequence`, whose listed steps are `numbers`, in increasing order (STO-11.13,
/// STO-9.10): the first number absent while a higher one is listed. Cleaning removes the first
/// steps of `registry`, of a feed, of a work sequence and of a sequence that ended (`last` holds
/// a `ceyx.end`), whose first listed step is their start; and the steps of `bundles` one by one,
/// which never has a gap. Every other sequence starts at step 1.
pub(crate) fn first_gap(
    sequence: &SequenceName,
    numbers: &[StepNumber],
    last: Option<&Step>,
) -> Option<StepNumber> {
    let name = sequence.as_str();
    if name == BUNDLES {
        return None;
    }
    let is_cleaned = name == CLEANED_SEQUENCE
        || CLEANED_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
        || last.is_some_and(|step| matches!(end_reason_of(step), Ok(Some(_))));
    let mut expected = if is_cleaned {
        numbers.first().copied()
    } else {
        Some(StepNumber::FIRST)
    };
    for number in numbers {
        if expected != Some(*number) {
            return expected;
        }
        expected = number.next();
    }
    None
}
