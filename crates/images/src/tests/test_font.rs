//! Invented company typefaces for the tests: the tables the checks read, written by hand and
//! wrapped in a WOFF2 container whose Brotli stream is stored.

use super::brotli_stored::compress_stored;

/// The characters of DSG-4.11, without the digits.
pub(crate) fn required_characters() -> Vec<char> {
    let mut characters: Vec<char> = ('A'..='Z').chain('a'..='z').collect();
    characters.extend("ÁÉÍÓÚÜÑáéíóúüñ¿¡".chars());
    characters.extend(['\u{2212}', '\u{2026}', '\u{00A0}', '\u{202F}']);
    characters
}

/// The line metrics of a table: ascender, descender and line gap.
#[derive(Clone, Copy)]
pub(crate) struct Metrics {
    pub(crate) ascender: i16,
    pub(crate) descender: i16,
    pub(crate) line_gap: i16,
}

/// Inter's line metrics (DSG-4.11).
pub(crate) const INTER_METRICS: Metrics = Metrics {
    ascender: 1984,
    descender: -494,
    line_gap: 0,
};

/// The `OS/2` table of an invented typeface.
#[derive(Clone, Copy)]
pub(crate) enum Os2Table {
    /// No `OS/2` table.
    Absent,
    /// Its typographic metrics, and whether bit 7 of `fsSelection` is set.
    Present {
        typographic: Metrics,
        use_typographic: bool,
    },
}

/// The description of an invented typeface.
#[derive(Clone)]
pub(crate) struct TestFont {
    pub(crate) characters: Vec<char>,
    pub(crate) digit_advances: [u16; 10],
    pub(crate) tabular_feature: bool,
    pub(crate) horizontal_header: Metrics,
    pub(crate) os2: Os2Table,
    pub(crate) units_per_em: u16,
    pub(crate) transformed_metrics: bool,
}

impl TestFont {
    /// A typeface that holds everything DSG-4.11 asks, with digits of one advance, no `tnum`
    /// feature and Inter's line metrics.
    pub(crate) fn complete() -> Self {
        Self {
            characters: required_characters().into_iter().chain('0'..='9').collect(),
            digit_advances: [1200; 10],
            tabular_feature: false,
            horizontal_header: INTER_METRICS,
            os2: Os2Table::Present {
                typographic: INTER_METRICS,
                use_typographic: false,
            },
            units_per_em: 2048,
            transformed_metrics: false,
        }
    }

    /// The same typeface without `character`.
    pub(crate) fn without(mut self, character: char) -> Self {
        self.characters.retain(|kept| *kept != character);
        self
    }

    /// The mapped characters with their advances (a digit's from `digit_advances`), in the
    /// order of their code points: the
    /// glyph of the n-th is n + 1.
    fn glyphs(&self) -> Vec<(char, u16)> {
        let mut glyphs: Vec<(char, u16)> = self
            .characters
            .iter()
            .map(|character| {
                let digit = character
                    .to_digit(10)
                    .and_then(|digit| usize::try_from(digit).ok());
                (
                    *character,
                    digit.map_or(600, |digit| self.digit_advances[digit]),
                )
            })
            .collect();
        glyphs.sort_by_key(|(character, _)| *character);
        glyphs
    }

    /// The tables of the typeface, by tag.
    pub(crate) fn tables(&self) -> Vec<([u8; 4], Vec<u8>)> {
        let glyphs = self.glyphs();
        let mut tables = vec![
            (*b"cmap", character_map(&glyphs)),
            (*b"head", font_header(self.units_per_em)),
            (
                *b"hhea",
                horizontal_header(self.horizontal_header, glyphs.len() + 1),
            ),
            (*b"hmtx", horizontal_metrics(&glyphs)),
        ];
        if let Os2Table::Present {
            typographic,
            use_typographic,
        } = self.os2
        {
            tables.push((*b"OS/2", os2(typographic, use_typographic)));
        }
        if self.tabular_feature {
            tables.push((*b"GSUB", glyph_substitution_with_tnum()));
        }
        tables
    }

    /// The typeface as a WOFF2 file.
    pub(crate) fn woff2(&self) -> Vec<u8> {
        let glyphs = self.glyphs();
        let entries: Vec<Woff2Entry> = self
            .tables()
            .into_iter()
            .map(|(tag, data)| {
                if self.transformed_metrics && &tag == b"hmtx" {
                    Woff2Entry {
                        tag,
                        flags: 3 | (1 << 6),
                        original_length: data.len(),
                        stored: transformed_metrics(&glyphs),
                    }
                } else {
                    let flags = known_tag_index(tag).unwrap_or(63);
                    Woff2Entry {
                        tag,
                        flags,
                        original_length: data.len(),
                        stored: data,
                    }
                }
            })
            .collect();
        woff2(&entries)
    }
}

/// One table of a WOFF2 directory, with its stored bytes.
pub(crate) struct Woff2Entry {
    pub(crate) tag: [u8; 4],
    pub(crate) flags: u8,
    pub(crate) original_length: usize,
    pub(crate) stored: Vec<u8>,
}

fn known_tag_index(tag: [u8; 4]) -> Option<u8> {
    let known: [&[u8; 4]; 7] = [
        b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2",
    ];
    if &tag == b"GSUB" {
        return Some(28);
    }
    if &tag == b"glyf" {
        return Some(10);
    }
    known
        .iter()
        .position(|known_tag| **known_tag == tag)
        .map(|index| u8::try_from(index).unwrap())
}

pub(crate) fn base128(value: usize) -> Vec<u8> {
    let mut groups = vec![u8::try_from(value & 0x7F).unwrap()];
    let mut rest = value >> 7;
    while rest > 0 {
        groups.push(u8::try_from(rest & 0x7F).unwrap() | 0x80);
        rest >>= 7;
    }
    groups.reverse();
    groups
}

/// A WOFF2 file of `entries`, in their order, with a stored Brotli stream.
pub(crate) fn woff2(entries: &[Woff2Entry]) -> Vec<u8> {
    let mut directory = Vec::new();
    let mut stream = Vec::new();
    for entry in entries {
        directory.push(entry.flags);
        if entry.flags & 0x3F == 63 {
            directory.extend_from_slice(&entry.tag);
        }
        directory.extend(base128(entry.original_length));
        let is_glyph = &entry.tag == b"glyf" || &entry.tag == b"loca";
        let version = entry.flags >> 6;
        if (is_glyph && version == 0) || (!is_glyph && version != 0) {
            directory.extend(base128(entry.stored.len()));
        }
        stream.extend_from_slice(&entry.stored);
    }
    let compressed = compress_stored(&stream);
    let total_length = 48 + directory.len() + compressed.len();
    let mut file = Vec::new();
    file.extend_from_slice(b"wOF2");
    file.extend_from_slice(&0x0001_0000_u32.to_be_bytes());
    file.extend_from_slice(&u32::try_from(total_length).unwrap().to_be_bytes());
    file.extend_from_slice(&u16::try_from(entries.len()).unwrap().to_be_bytes());
    file.extend_from_slice(&[0, 0]);
    file.extend_from_slice(&u32::try_from(stream.len() + 12).unwrap().to_be_bytes());
    file.extend_from_slice(&u32::try_from(compressed.len()).unwrap().to_be_bytes());
    file.extend_from_slice(&[0, 1, 0, 0]);
    file.extend_from_slice(&[0; 20]);
    file.extend(directory);
    file.extend(compressed);
    file
}

fn character_map(glyphs: &[(char, u16)]) -> Vec<u8> {
    let mut table = Vec::new();
    table.extend_from_slice(&[0, 0, 0, 1]);
    table.extend_from_slice(&[0, 3, 0, 10]);
    table.extend_from_slice(&12_u32.to_be_bytes());
    let length = 16 + 12 * glyphs.len();
    table.extend_from_slice(&[0, 12, 0, 0]);
    table.extend_from_slice(&u32::try_from(length).unwrap().to_be_bytes());
    table.extend_from_slice(&0_u32.to_be_bytes());
    table.extend_from_slice(&u32::try_from(glyphs.len()).unwrap().to_be_bytes());
    for (index, (character, _)) in glyphs.iter().enumerate() {
        let code_point = u32::from(*character);
        table.extend_from_slice(&code_point.to_be_bytes());
        table.extend_from_slice(&code_point.to_be_bytes());
        table.extend_from_slice(&u32::try_from(index + 1).unwrap().to_be_bytes());
    }
    table
}

fn font_header(units_per_em: u16) -> Vec<u8> {
    let mut table = vec![0; 54];
    table[0..4].copy_from_slice(&0x0001_0000_u32.to_be_bytes());
    table[12..16].copy_from_slice(&0x5F0F_3CF5_u32.to_be_bytes());
    table[18..20].copy_from_slice(&units_per_em.to_be_bytes());
    table
}

fn horizontal_header(metrics: Metrics, glyph_count: usize) -> Vec<u8> {
    let mut table = vec![0; 36];
    table[0..4].copy_from_slice(&0x0001_0000_u32.to_be_bytes());
    table[4..6].copy_from_slice(&metrics.ascender.to_be_bytes());
    table[6..8].copy_from_slice(&metrics.descender.to_be_bytes());
    table[8..10].copy_from_slice(&metrics.line_gap.to_be_bytes());
    table[34..36].copy_from_slice(&u16::try_from(glyph_count).unwrap().to_be_bytes());
    table
}

fn horizontal_metrics(glyphs: &[(char, u16)]) -> Vec<u8> {
    let mut table = Vec::new();
    for advance in std::iter::once(500).chain(glyphs.iter().map(|(_, advance)| *advance)) {
        table.extend_from_slice(&advance.to_be_bytes());
        table.extend_from_slice(&0_i16.to_be_bytes());
    }
    table
}

/// The `hmtx` transform of WOFF2 (version 1): both side bearing arrays left out.
fn transformed_metrics(glyphs: &[(char, u16)]) -> Vec<u8> {
    let mut table = vec![0b11];
    for advance in std::iter::once(500).chain(glyphs.iter().map(|(_, advance)| *advance)) {
        table.extend_from_slice(&advance.to_be_bytes());
    }
    table
}

fn os2(metrics: Metrics, use_typographic: bool) -> Vec<u8> {
    let mut table = vec![0; 96];
    table[0..2].copy_from_slice(&4_u16.to_be_bytes());
    let selection: u16 = if use_typographic {
        0x0080 | 0x0040
    } else {
        0x0040
    };
    table[62..64].copy_from_slice(&selection.to_be_bytes());
    table[68..70].copy_from_slice(&metrics.ascender.to_be_bytes());
    table[70..72].copy_from_slice(&metrics.descender.to_be_bytes());
    table[72..74].copy_from_slice(&metrics.line_gap.to_be_bytes());
    table
}

/// A `GSUB` table whose feature list holds one `tnum` feature without lookups.
fn glyph_substitution_with_tnum() -> Vec<u8> {
    let mut table = Vec::new();
    table.extend_from_slice(&[0, 1, 0, 0]);
    table.extend_from_slice(&10_u16.to_be_bytes());
    table.extend_from_slice(&12_u16.to_be_bytes());
    table.extend_from_slice(&24_u16.to_be_bytes());
    table.extend_from_slice(&0_u16.to_be_bytes());
    table.extend_from_slice(&1_u16.to_be_bytes());
    table.extend_from_slice(b"tnum");
    table.extend_from_slice(&8_u16.to_be_bytes());
    table.extend_from_slice(&[0, 0, 0, 0]);
    table.extend_from_slice(&0_u16.to_be_bytes());
    table
}
