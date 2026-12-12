//! The store a configuration names (CFG-5, STO-4.7, STO-4.17): a local folder, or object
//! storage with its location and its choice of credentials. Nothing is opened here.

use std::path::PathBuf;

use ceyx_configuration::{Configuration, Credentials, KeyPath};
use ceyx_contracts::error::Failure;

use super::s3_location::{Addressing, S3Location};
use super::token_service::TokenServiceAddress;

/// The word of `storage.addressing` for virtual-host style (CFG-5.4).
const VIRTUAL_HOST: &str = "virtual_host";

/// The word of `storage.addressing` for path style (CFG-5.4).
const PATH: &str = "path";

/// The store a configuration names, not opened yet.
#[derive(Debug)]
pub enum NamedStore {
    /// The local folder of `storage.folder` (CFG-5.1).
    Folder(PathBuf),
    /// The object storage of `storage.endpoint` (CFG-5.2 to CFG-5.5, CFG-5.14).
    ObjectStorage(ObjectStorage),
}

/// Object storage as a configuration names it: where its objects are and where its credentials
/// come from. Its `Debug` shows no secret: the configuration holds none here.
#[derive(Debug)]
pub struct ObjectStorage {
    /// The endpoint, bucket, prefix, region and addressing (STO-4.17).
    pub(super) location: S3Location,
    /// The source named by `storage.credentials` (CFG-5.5).
    pub(super) credentials: Credentials,
    /// The token service of the source `web_identity` (CFG-5.14).
    pub(super) token_service: TokenServiceAddress,
}

/// The store `configuration` names. `configuration` is checked by its registry (CFG-1.8), so
/// it names exactly one of a folder and an endpoint.
///
/// # Errors
///
/// `CYX_INTERNAL` when it names neither, or a value is missing or outside its form: the
/// registry checks them first.
pub fn named_store(configuration: &Configuration) -> Result<NamedStore, Failure> {
    if let Some(folder) = configuration.path(&storage_key("folder")?) {
        return Ok(NamedStore::Folder(folder.to_path_buf()));
    }
    let Some(endpoint) = configuration.address(&storage_key("endpoint")?) else {
        return Err(Failure::internal());
    };
    let text = |key: &str| {
        storage_key(key).and_then(|path| {
            configuration
                .text(&path)
                .map(str::to_owned)
                .ok_or_else(Failure::internal)
        })
    };
    let location = S3Location::new(
        endpoint,
        &text("bucket")?,
        &text("prefix")?,
        &text("region")?,
        addressing(configuration.choice(&storage_key("addressing")?))?,
    )?;
    let credentials = configuration
        .credentials(&storage_key("credentials")?)
        .cloned()
        .ok_or_else(Failure::internal)?;
    let token_service = configuration
        .address(&storage_key("token_service")?)
        .ok_or_else(Failure::internal)
        .and_then(TokenServiceAddress::new)?;
    Ok(NamedStore::ObjectStorage(ObjectStorage {
        location,
        credentials,
        token_service,
    }))
}

/// The key `storage.<key>`.
fn storage_key(key: &str) -> Result<KeyPath, Failure> {
    KeyPath::from_parts("storage", key).ok_or_else(Failure::internal)
}

/// The addressing of the word `word` (CFG-5.4).
fn addressing(word: Option<&str>) -> Result<Addressing, Failure> {
    match word {
        Some(PATH) => Ok(Addressing::Path),
        Some(VIRTUAL_HOST) => Ok(Addressing::VirtualHost),
        _ => Err(Failure::internal()),
    }
}
