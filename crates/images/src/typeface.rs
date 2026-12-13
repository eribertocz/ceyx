//! ADM-10.5, DSG-4.11: one file of the company typeface, WOFF2 of at most 1 MiB, accepted
//! only with tabular figures and the characters Ceyx needs, with the `size-adjust` that
//! matches Inter's line metrics.

mod byte_reader;
mod line_metrics;
mod requirements;
mod woff2;

use ceyx_contracts::error::{ErrorCode, Failure};
use read_fonts::tables::cmap::Cmap;
use read_fonts::tables::gsub::Gsub;
use read_fonts::tables::head::Head;
use read_fonts::tables::hhea::Hhea;
use read_fonts::tables::hmtx::Hmtx;
use read_fonts::tables::os2::Os2;
use read_fonts::types::Tag;
use read_fonts::{FontData, FontRead};

use line_metrics::LineMetrics;
pub use line_metrics::SizeAdjust;
use woff2::{Stored, Table};

/// The most bytes a file of the company typeface has: 1 MiB (ADM-10.5).
const MOST_FILE_BYTES: usize = 1024 * 1024;

/// The tables the checks read.
const READ_TABLES: [Tag; 6] = [
    Tag::new(b"cmap"),
    Tag::new(b"head"),
    Tag::new(b"hhea"),
    Tag::new(b"hmtx"),
    Tag::new(b"OS/2"),
    Tag::new(b"GSUB"),
];

/// The file is not one WOFF2 typeface whose tables can be read.
pub(crate) struct NotReadable;

/// A file of the company typeface that passed DSG-4.11.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptedTypefaceFile {
    size_adjust: Option<SizeAdjust>,
}

impl AcceptedTypefaceFile {
    /// The `size-adjust` Ceyx sets for it, when its line metrics differ from Inter's by more
    /// than 5 %; none otherwise (DSG-4.11).
    #[must_use]
    pub const fn size_adjust(&self) -> Option<SizeAdjust> {
        self.size_adjust
    }
}

/// Checks one file of the company typeface (ADM-10.5, DSG-4.11): a WOFF2 file of one font, at
/// most 1 MiB, with tabular figures (a `tnum` feature in `GSUB`, or the ten digits of one
/// advance in `hmtx`) and `A`–`Z`, `a`–`z`, `Á É Í Ó Ú Ü Ñ á é í ó ú ü ñ ¿ ¡`, U+2212,
/// U+2026, U+00A0 and U+202F. Gives the `size-adjust` that matches Inter's line metrics.
///
/// # Errors
///
/// `CYX_DSG_TYPEFACE_REFUSED` when the file is larger than 1 MiB, is not a WOFF2 file of one
/// font whose tables `cmap`, `head`, `hhea` and `hmtx` can be read, or lacks tabular figures
/// or a required character.
pub fn check_typeface_file(file: &[u8]) -> Result<AcceptedTypefaceFile, Failure> {
    if file.len() > MOST_FILE_BYTES {
        return Err(refused());
    }
    let tables = woff2::read_tables(file, &READ_TABLES).map_err(|NotReadable| refused())?;
    check_tables(&tables)
        .map_err(|NotReadable| refused())?
        .ok_or_else(refused)
}

/// The file accepted, or `None` when it lacks tabular figures or a required character.
fn check_tables(tables: &[Table]) -> Result<Option<AcceptedTypefaceFile>, NotReadable> {
    let character_map =
        Cmap::read(required(tables, Tag::new(b"cmap"))?).map_err(|_| NotReadable)?;
    let head = Head::read(required(tables, Tag::new(b"head"))?).map_err(|_| NotReadable)?;
    let horizontal = Hhea::read(required(tables, Tag::new(b"hhea"))?).map_err(|_| NotReadable)?;
    let metric_count = horizontal.number_of_h_metrics();
    let metrics_table = find(tables, Tag::new(b"hmtx")).ok_or(NotReadable)?;
    let metrics_data = match metrics_table.stored {
        Stored::TransformedMetrics => {
            woff2::untransformed_metrics(&metrics_table.data, metric_count)?
        }
        Stored::Plain | Stored::TransformedGlyphs => metrics_table.data.clone(),
    };
    let metrics =
        Hmtx::read(FontData::new(&metrics_data), metric_count).map_err(|_| NotReadable)?;
    let os2 = optional(tables, Tag::new(b"OS/2"))
        .map(Os2::read)
        .transpose()
        .map_err(|_| NotReadable)?;
    let substitution = optional(tables, Tag::new(b"GSUB"))
        .map(Gsub::read)
        .transpose()
        .map_err(|_| NotReadable)?;
    let line_metrics = LineMetrics::read(&head, &horizontal, os2.as_ref())?;
    let tabular =
        requirements::has_tabular_figures(substitution.as_ref(), &character_map, &metrics)?;
    if !tabular || !requirements::holds_required_characters(&character_map) {
        return Ok(None);
    }
    Ok(Some(AcceptedTypefaceFile {
        size_adjust: line_metrics.size_adjust(),
    }))
}

/// The table of `tag`, if the file has it.
fn find(tables: &[Table], tag: Tag) -> Option<&Table> {
    tables.iter().find(|table| table.tag == tag)
}

/// The data of the plain table of `tag`, if the file has it.
fn optional(tables: &[Table], tag: Tag) -> Option<FontData<'_>> {
    find(tables, tag).map(|table| FontData::new(&table.data))
}

/// The data of the plain table of `tag`, which the file must have.
fn required(tables: &[Table], tag: Tag) -> Result<FontData<'_>, NotReadable> {
    optional(tables, tag).ok_or(NotReadable)
}

/// The failure of a company typeface outside DSG-4.11.
fn refused() -> Failure {
    Failure::new(ErrorCode::DSG_TYPEFACE_REFUSED)
}
