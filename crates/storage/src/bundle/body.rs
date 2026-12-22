//! The body of a step of `bundles`, a `ceyx.bundles` (CON-59), and the content that names the
//! files of one version, a `ceyx.bundle_files` (CON-60), read and written strictly.

use ceyx_contracts::document::{ContractName, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    BundleFilesContentName, BundleFilesContract, BundleFilesDocument, BundleFilesFilesItem,
    BundlesContentName, BundlesContract, BundlesDocument, BundlesVersionsItem, StepBody,
    read_bundle_files, read_bundles, write_bundle_files, write_bundles,
};

use super::{StoredFile, StoredVersion};
use crate::removal::strict::{ContractLimits, read_strict, state_document};
use crate::removal::{content_name_of, written_parts};
use crate::sequence::Step;
use crate::store::corrupt;

/// The one version of both contracts this server writes and reads.
const BODY_VERSION: &str = "1.0.0";

/// The limits of a `ceyx.bundles` (CON-59.3).
const BUNDLES_LIMITS: ContractLimits = ContractLimits {
    bytes: 64_000,
    depth: 4,
};

/// The limits of a `ceyx.bundle_files` (CON-60.3).
pub(super) const FILES_LIMITS: ContractLimits = ContractLimits {
    bytes: 32_000_000,
    depth: 4,
};

/// The most versions of a `ceyx.bundles` (CON-59.2).
pub(super) const MOST_VERSIONS: usize = 64;

/// The versions the state step `step` of `bundles` lists (CON-59).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the step is not a `state` holding a `ceyx.bundles`, or its versions
/// are not in increasing order, each once (CON-59.2).
pub(super) fn versions_of(step: &Step) -> Result<Vec<StoredVersion>, Failure> {
    let read = state_document(step, ContractName::Bundles, BUNDLES_LIMITS)?;
    let document = read_bundles(&read).map_err(|_| corrupt())?;
    let versions = document
        .versions
        .iter()
        .map(|item| {
            Ok(StoredVersion {
                version: super::parse_version(&item.version).ok_or_else(corrupt)?,
                files: content_name_of(&item.files.sha256, item.files.generation)
                    .ok_or_else(corrupt)?,
                last_seen: item.last_seen.clone(),
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let increasing = versions
        .windows(2)
        .all(|pair| pair[0].version < pair[1].version);
    if increasing {
        Ok(versions)
    } else {
        Err(corrupt())
    }
}

/// The body of a step of `bundles` listing `versions`, sorted by version (CON-59.2).
///
/// # Errors
///
/// [`Failure::internal`] when `versions` is empty, holds more than 64 versions or one twice, or
/// would not read back within the limits of CON-59.3: a defect of the caller.
pub(super) fn bundles_body(versions: &[StoredVersion]) -> Result<StepBody, Failure> {
    let mut sorted = versions.to_vec();
    sorted.sort_by_key(|stored| stored.version);
    let once = sorted
        .windows(2)
        .all(|pair| pair[0].version < pair[1].version);
    if sorted.is_empty() || sorted.len() > MOST_VERSIONS || !once {
        return Err(Failure::internal());
    }
    let versions = sorted
        .iter()
        .map(|stored| {
            let (sha256, generation) = written_parts(&stored.files)?;
            Ok(BundlesVersionsItem {
                files: BundlesContentName { generation, sha256 },
                last_seen: stored.last_seen.clone(),
                version: stored.version.to_string(),
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let tree = write_bundles(&BundlesDocument {
        contract: BundlesContract::CeyxBundles,
        contract_version: BODY_VERSION.to_owned(),
        versions,
    });
    let read = read_strict(
        &canonical_bytes(&tree),
        ContractName::Bundles,
        BUNDLES_LIMITS,
    )
    .ok_or_else(Failure::internal)?;
    read_bundles(&read).map_err(|_| Failure::internal())?;
    Ok(StepBody {
        contract: ContractName::Bundles.as_str().to_owned(),
        contract_version: BODY_VERSION.to_owned(),
        as_read: tree,
    })
}

/// The canonical bytes of the `ceyx.bundle_files` of `version` naming `files`, in byte order of
/// `path` (CON-60.2).
///
/// # Errors
///
/// [`Failure::internal`] when `files` is empty, holds more than 10 000 files or a path twice,
/// or would not read back within the limits of CON-60.3.
pub(super) fn files_bytes(
    version: super::Version,
    files: &[StoredFile],
) -> Result<Vec<u8>, Failure> {
    let mut sorted = files.to_vec();
    sorted.sort_by(|left, right| left.path.as_bytes().cmp(right.path.as_bytes()));
    let once = sorted.windows(2).all(|pair| pair[0].path != pair[1].path);
    if sorted.is_empty() || sorted.len() > super::MOST_FILES || !once {
        return Err(Failure::internal());
    }
    let files = sorted
        .iter()
        .map(|file| {
            let (sha256, generation) = written_parts(&file.content)?;
            Ok(BundleFilesFilesItem {
                content: BundleFilesContentName { generation, sha256 },
                path: file.path.clone(),
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let bytes = canonical_bytes(&write_bundle_files(&BundleFilesDocument {
        contract: BundleFilesContract::CeyxBundleFiles,
        contract_version: BODY_VERSION.to_owned(),
        files,
        version: version.to_string(),
    }));
    files_of(&bytes).map_err(|_| Failure::internal())?;
    Ok(bytes)
}

/// The version and the files the `ceyx.bundle_files` of `bytes` names (CON-60).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not a `ceyx.bundle_files` within its limits, or its paths are
/// out of byte order or one is there twice (CON-60.3).
pub(super) fn files_of(bytes: &[u8]) -> Result<(super::Version, Vec<StoredFile>), Failure> {
    let read = read_strict(bytes, ContractName::BundleFiles, FILES_LIMITS).ok_or_else(corrupt)?;
    let document = read_bundle_files(&read).map_err(|_| corrupt())?;
    let ordered = document
        .files
        .windows(2)
        .all(|pair| pair[0].path.as_bytes() < pair[1].path.as_bytes());
    if !ordered {
        return Err(corrupt());
    }
    let files = document
        .files
        .iter()
        .map(|item| {
            Ok(StoredFile {
                path: item.path.clone(),
                content: content_name_of(&item.content.sha256, item.content.generation)
                    .ok_or_else(corrupt)?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let version = super::parse_version(&document.version).ok_or_else(corrupt)?;
    Ok((version, files))
}
