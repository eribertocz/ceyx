//! The step `brand.store` of `ceyx serve` (ADM-7.13, ADM-10.1, STO-2.1): the files the step
//! `brand` read, read again through Images, each logo written again without metadata
//! (ADM-10.2), stored as content.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_images::{check_typeface_file, clean_logo};
use ceyx_storage::sequence::write_content;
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

/// The files of the brand of `configuration`, as they are stored: each logo written again by
/// Images, each typeface file as it is, in the order of their keys.
///
/// # Errors
///
/// `CYX_ADM_BRAND_LOGO` or `CYX_DSG_TYPEFACE_REFUSED` when a file can no longer be read or no
/// longer passes its check since the step `brand`.
fn brand_files(configuration: &Configuration) -> Result<Vec<Vec<u8>>, Failure> {
    let mut files = Vec::new();
    for key in LOGO_KEYS.iter().filter_map(|key| KeyPath::parse(key)) {
        if let Some(path) = configuration.path(&key) {
            let bytes =
                read_bounded(path).ok_or_else(|| Failure::new(ErrorCode::ADM_BRAND_LOGO))?;
            files.push(clean_logo(&bytes)?.file().to_vec());
        }
    }
    let typefaces = KeyPath::parse(TYPEFACE_KEY)
        .and_then(|key| configuration.list(&key).map(<[Value]>::to_vec))
        .unwrap_or_default();
    for item in typefaces {
        if let Value::Path(path) = item {
            let bytes =
                read_bounded(&path).ok_or_else(|| Failure::new(ErrorCode::DSG_TYPEFACE_REFUSED))?;
            check_typeface_file(&bytes)?;
            files.push(bytes);
        }
    }
    Ok(files)
}

/// The step `brand.store`: every file of the brand of `configuration` written to `store` as
/// content.
///
/// # Errors
///
/// The failures of [`brand_files`]; the failure of the store.
pub(super) async fn store_brand(
    configuration: &Configuration,
    store: &dyn ObjectStore,
) -> Result<(), Failure> {
    for file in brand_files(configuration)? {
        write_content(store, file, FIRST_GENERATION).await?;
    }
    Ok(())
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
