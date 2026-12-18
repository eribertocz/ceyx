//! The step `brand.store` of `ceyx serve` (ADM-7.13, ADM-10.1, STO-2.1): the files the step
//! `brand` read, read again through Images, each logo written again without metadata
//! (ADM-10.2), stored as content and named in the resources sequence (STO-2.3, CON-47).

use std::fs::File;
use std::io::Read;
use std::path::Path;

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::sha256;
use ceyx_images::{check_typeface_file, clean_logo};
use ceyx_storage::resources::{BrandResources, read_resources, write_resources};
use ceyx_storage::sequence::{ContentName, StepWriter, write_content};
use ceyx_storage::store::ObjectStore;

/// The table of the brand (CFG-9.3).
pub(super) const BRAND: &str = "brand";

/// The keys of the logo files, light and dark (ADM-10.2).
const LOGO_KEYS: [&str; 2] = ["brand.logo_light", "brand.logo_dark"];

/// The key of the typeface files (ADM-10.5).
const TYPEFACE_KEY: &str = "brand.typeface";

/// The most bytes read of a file: one more than the largest file of the brand, a typeface
/// file of 1 MiB, so that a larger file is still refused by Images.
const MOST_READ_BYTES: u64 = 1_048_576 + 1;

/// The generation of the content of a brand file (STO-3.1).
const FIRST_GENERATION: u32 = 0;

/// The files of the brand, as they are stored: each logo written again by Images, absent when
/// the configuration names none, and the typeface files as they are, in the order of
/// `brand.typeface`.
struct BrandFiles {
    /// The logo for light themes.
    logo_light: Option<Vec<u8>>,
    /// The logo for dark themes.
    logo_dark: Option<Vec<u8>>,
    /// The typeface files.
    typefaces: Vec<Vec<u8>>,
}

/// The logo of key `key` of `configuration`, written again by Images, or `None` when the
/// configuration names no such file.
///
/// # Errors
///
/// `CYX_ADM_BRAND_LOGO` when the file can no longer be read or no longer passes its check.
fn logo(configuration: &Configuration, key: &str) -> Result<Option<Vec<u8>>, Failure> {
    let Some(path) =
        KeyPath::parse(key).and_then(|key| configuration.path(&key).map(Path::to_path_buf))
    else {
        return Ok(None);
    };
    let bytes = read_bounded(&path).ok_or_else(|| Failure::new(ErrorCode::ADM_BRAND_LOGO))?;
    Ok(Some(clean_logo(&bytes)?.file().to_vec()))
}

/// The files of the brand of `configuration`, as they are stored.
///
/// # Errors
///
/// `CYX_ADM_BRAND_LOGO` or `CYX_DSG_TYPEFACE_REFUSED` when a file can no longer be read or no
/// longer passes its check since the step `brand`.
fn brand_files(configuration: &Configuration) -> Result<BrandFiles, Failure> {
    let [light_key, dark_key] = LOGO_KEYS;
    let logo_light = logo(configuration, light_key)?;
    let logo_dark = logo(configuration, dark_key)?;
    let listed = KeyPath::parse(TYPEFACE_KEY)
        .and_then(|key| configuration.list(&key).map(<[Value]>::to_vec))
        .unwrap_or_default();
    let mut typefaces = Vec::new();
    for item in listed {
        if let Value::Path(path) = item {
            let bytes =
                read_bounded(&path).ok_or_else(|| Failure::new(ErrorCode::DSG_TYPEFACE_REFUSED))?;
            check_typeface_file(&bytes)?;
            typefaces.push(bytes);
        }
    }
    Ok(BrandFiles {
        logo_light,
        logo_dark,
        typefaces,
    })
}

/// The content name of `bytes`, written to `store` as content unless `last`, the brand of the
/// last step of the resources sequence, already names it (ADM-7.13).
///
/// # Errors
///
/// The failure of the store.
async fn stored(
    store: &dyn ObjectStore,
    last: &BrandResources,
    bytes: Vec<u8>,
) -> Result<ContentName, Failure> {
    let name = ContentName::new(sha256(&bytes), FIRST_GENERATION)?;
    if last.holds(&name) {
        return Ok(name);
    }
    write_content(store, bytes, FIRST_GENERATION).await
}

/// The step `brand.store`: every file of the brand of `configuration` written as content by
/// `writer`, but those the last step of the resources sequence names, then the list named in
/// a step of that sequence when it differs from the last step's (ADM-7.13, CON-47.1).
///
/// # Errors
///
/// The failures of [`brand_files`]; `CYX_STO_CORRUPT` when the resources sequence is damaged;
/// the failure of the store.
pub(super) async fn store_brand(
    configuration: &Configuration,
    writer: &StepWriter<'_>,
) -> Result<(), Failure> {
    let files = brand_files(configuration)?;
    let read = read_resources(writer.store).await?;
    let last = read.brand().cloned().unwrap_or_default();
    let mut brand = BrandResources::default();
    if let Some(bytes) = files.logo_light {
        brand.logo_light = Some(stored(writer.store, &last, bytes).await?);
    }
    if let Some(bytes) = files.logo_dark {
        brand.logo_dark = Some(stored(writer.store, &last, bytes).await?);
    }
    for bytes in files.typefaces {
        brand
            .typefaces
            .push(stored(writer.store, &last, bytes).await?);
    }
    write_resources(writer, read, &brand).await
}

/// The bytes of the file at `path`, at most [`MOST_READ_BYTES`], or `None` when it cannot be
/// opened or read.
fn read_bounded(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MOST_READ_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}
