//! The step `brand` of `ceyx check` (ADM-2.3, ADM-10.2, ADM-10.5): the files of the logo and
//! of the typeface read and checked by Images. The brand color is checked by the step
//! `configuration` (ADM-2.5), never here.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use ceyx_configuration::{Configuration, KeyPath, Value};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_images::{check_typeface_file, clean_logo};

use crate::lines::{Lines, OutputBroken, Problem, Step};

/// The table of the brand (CFG-9.3).
const BRAND: &str = "brand";

/// The keys of the logo files, light and dark (ADM-10.2).
const LOGO_KEYS: [&str; 2] = ["brand.logo_light", "brand.logo_dark"];

/// The key of the typeface files (ADM-10.5).
const TYPEFACE_KEY: &str = "brand.typeface";

/// The most bytes read of a file: one more than the largest file of the brand, a typeface
/// file of 1 MiB, so that a larger file is still refused by Images.
const MOST_READ_BYTES: u64 = 1_048_576 + 1;

/// Runs `brand` when `configuration` writes the table `brand`, and tells whether it passed;
/// prints nothing and passes when it does not (ADM-7.6). Every problem is reported, each at
/// the pointer of the key that names its file.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(super) fn brand(
    configuration: &Configuration,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    if !configuration.is_table_written(BRAND) {
        return Ok(true);
    }
    let mut problems = logo_problems(configuration);
    problems.extend(typeface_problems(configuration));
    if problems.is_empty() {
        return lines.ok(Step::Brand).map(|()| true);
    }
    lines.problem_lines(Step::Brand, problems).map(|()| false)
}

/// The problems of the logo files: `CYX_ADM_BRAND_LOGO` for a file that is missing, cannot be
/// read or fails ADM-10.2.
fn logo_problems(configuration: &Configuration) -> Vec<Problem> {
    LOGO_KEYS
        .iter()
        .filter_map(|key| KeyPath::parse(key))
        .filter_map(|key| {
            let path = configuration.path(&key)?;
            let outcome = read_bounded(path)
                .ok_or_else(|| Failure::new(ErrorCode::ADM_BRAND_LOGO))
                .and_then(|file| clean_logo(&file).map(|_| ()));
            problem(key.pointer(), outcome)
        })
        .collect()
}

/// The problems of the typeface files: `CYX_DSG_TYPEFACE_REFUSED` at `/brand/typeface/<index>`
/// for a file that is missing, cannot be read or fails DSG-4.11.
fn typeface_problems(configuration: &Configuration) -> Vec<Problem> {
    let Some(key) = KeyPath::parse(TYPEFACE_KEY) else {
        return Vec::new();
    };
    let Some(items) = configuration.list(&key) else {
        return Vec::new();
    };
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let Value::Path(path) = item else {
                return None;
            };
            let outcome = read_bounded(path)
                .ok_or_else(|| Failure::new(ErrorCode::DSG_TYPEFACE_REFUSED))
                .and_then(|file| check_typeface_file(&file).map(|_| ()));
            problem(format!("{}/{index}", key.pointer()), outcome)
        })
        .collect()
}

/// The problem at `place` of the failure of `outcome`, if it failed.
fn problem(place: String, outcome: Result<(), Failure>) -> Option<Problem> {
    outcome.err().map(|failure| Problem {
        code: failure.code_text(),
        place,
        accepted: Vec::new(),
    })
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
