//! DSG-4.11, steps 1 and 2: tabular figures and the characters a company typeface must hold.

use read_fonts::tables::cmap::Cmap;
use read_fonts::tables::gsub::Gsub;
use read_fonts::tables::hmtx::Hmtx;
use read_fonts::types::{GlyphId, Tag};

use super::NotReadable;

/// The characters besides `A`–`Z` and `a`–`z` (DSG-4.11, DSG-9.1).
const OTHER_REQUIRED_CHARACTERS: [char; 20] = [
    'Á', 'É', 'Í', 'Ó', 'Ú', 'Ü', 'Ñ', 'á', 'é', 'í', 'ó', 'ú', 'ü', 'ñ', '¿', '¡', '\u{2212}',
    '\u{2026}', '\u{00A0}', '\u{202F}',
];

/// The glyph of `character`, if the font maps it to one other than `.notdef`.
fn glyph(character_map: &Cmap<'_>, character: char) -> Option<GlyphId> {
    character_map
        .map_codepoint(character)
        .filter(|glyph| *glyph != GlyphId::NOTDEF)
}

/// Whether the font maps every character DSG-4.11 asks for.
pub(super) fn holds_required_characters(character_map: &Cmap<'_>) -> bool {
    ('A'..='Z')
        .chain('a'..='z')
        .chain(OTHER_REQUIRED_CHARACTERS)
        .all(|character| glyph(character_map, character).is_some())
}

/// Whether the font has tabular figures: a `tnum` feature in `GSUB`, or the ten digits with
/// one advance width in `hmtx`.
///
/// # Errors
///
/// `NotReadable` when the feature list of `GSUB` cannot be read.
pub(super) fn has_tabular_figures(
    substitution: Option<&Gsub<'_>>,
    character_map: &Cmap<'_>,
    metrics: &Hmtx<'_>,
) -> Result<bool, NotReadable> {
    if let Some(substitution) = substitution {
        let features = substitution.feature_list().map_err(|_| NotReadable)?;
        let tabular = Tag::new(b"tnum");
        if features
            .feature_records()
            .iter()
            .any(|record| record.feature_tag() == tabular)
        {
            return Ok(true);
        }
    }
    let mut advances = ('0'..='9')
        .map(|digit| glyph(character_map, digit).and_then(|glyph| metrics.advance(glyph)));
    let first = advances.next().flatten();
    Ok(first.is_some() && advances.all(|advance| advance == first))
}
