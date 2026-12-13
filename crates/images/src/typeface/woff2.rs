//! The WOFF2 container of a company typeface (W3C WOFF 2.0): its header, its table directory
//! and its Brotli stream, read to the declared size and at most 16 MiB (technology 9.3). Only
//! the tables the checks of DSG-4.11 ask for are kept; the others are read past.

use std::io::{self, Read};

use brotli_decompressor::Decompressor;
use read_fonts::types::Tag;

use super::NotReadable;
use super::byte_reader::ByteReader;

/// `wOF2`, the signature of the format.
const SIGNATURE: u32 = 0x774F_4632;

/// `ttcf`, the flavor of a font collection, which is not one typeface.
const COLLECTION_FLAVOR: u32 = 0x7474_6366;

/// The bytes of the header, before the table directory.
const HEADER_BYTES: usize = 48;

/// The most bytes the Brotli stream is read to (technology 9.3).
const MOST_STREAM_BYTES: u64 = 16 * 1024 * 1024;

/// The bytes of the decompression buffer.
const BUFFER_BYTES: usize = 4096;

/// The index of a table directory entry whose tag follows the flags.
const ARBITRARY_TAG: u8 = 63;

/// The tags a table directory entry names by index (WOFF 2.0, 5.1).
const KNOWN_TAGS: [&[u8; 4]; 63] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"cvt ", b"fpgm",
    b"glyf", b"loca", b"prep", b"CFF ", b"VORG", b"EBDT", b"EBLC", b"gasp", b"hdmx", b"kern",
    b"LTSH", b"PCLT", b"VDMX", b"vhea", b"vmtx", b"BASE", b"GDEF", b"GPOS", b"GSUB", b"EBSC",
    b"JSTF", b"MATH", b"CBDT", b"CBLC", b"COLR", b"CPAL", b"SVG ", b"sbix", b"acnt", b"avar",
    b"bdat", b"bloc", b"bsln", b"cvar", b"fdsc", b"feat", b"fmtx", b"fvar", b"gvar", b"hsty",
    b"just", b"lcar", b"mort", b"morx", b"opbd", b"prop", b"trak", b"Zapf", b"Silf", b"Glat",
    b"Gloc", b"Feat", b"Sill",
];

/// How a table is stored in the stream.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stored {
    /// As in the font.
    Plain,
    /// The `hmtx` transform: the advances without the side bearings.
    TransformedMetrics,
    /// The `glyf` and `loca` transform, which the checks never read.
    TransformedGlyphs,
}

/// One table of the font as the stream holds it.
pub(super) struct Table {
    /// Its tag.
    pub(super) tag: Tag,
    /// How it is stored.
    pub(super) stored: Stored,
    /// Its bytes in the stream.
    pub(super) data: Vec<u8>,
}

/// One entry of the table directory.
struct DirectoryEntry {
    tag: Tag,
    stored: Stored,
    length: u64,
}

/// The tables of `file` whose tag is in `wanted`, in the order of its directory.
///
/// # Errors
///
/// `NotReadable` when the file is not one WOFF2 typeface, or its stream does not hold the
/// tables its directory declares within 16 MiB.
pub(super) fn read_tables(file: &[u8], wanted: &[Tag]) -> Result<Vec<Table>, NotReadable> {
    let mut reader = ByteReader::new(file);
    let (table_count, compressed_length) = read_header(&mut reader)?;
    let mut entries = Vec::with_capacity(usize::from(table_count));
    for _ in 0..table_count {
        entries.push(read_entry(&mut reader)?);
    }
    let declared = entries
        .iter()
        .try_fold(0_u64, |sum, entry| sum.checked_add(entry.length));
    if declared.is_none_or(|declared| declared > MOST_STREAM_BYTES) {
        return Err(NotReadable);
    }
    let compressed = reader.take(usize::try_from(compressed_length).map_err(|_| NotReadable)?)?;
    let mut stream = Decompressor::new(compressed, BUFFER_BYTES);
    let mut tables = Vec::new();
    for entry in entries {
        let mut part = (&mut stream).take(entry.length);
        if wanted.contains(&entry.tag) {
            if tables.iter().any(|table: &Table| table.tag == entry.tag) {
                return Err(NotReadable);
            }
            let mut data = Vec::new();
            part.read_to_end(&mut data).map_err(|_| NotReadable)?;
            tables.push(Table {
                tag: entry.tag,
                stored: entry.stored,
                data,
            });
        } else {
            io::copy(&mut part, &mut io::sink()).map_err(|_| NotReadable)?;
        }
        if part.limit() != 0 {
            return Err(NotReadable);
        }
    }
    Ok(tables)
}

/// Reads the header: the number of tables and the length of the compressed stream.
fn read_header(reader: &mut ByteReader<'_>) -> Result<(u16, u32), NotReadable> {
    if reader.u32()? != SIGNATURE || reader.u32()? == COLLECTION_FLAVOR {
        return Err(NotReadable);
    }
    let _length = reader.u32()?;
    let table_count = reader.u16()?;
    let _reserved = reader.u16()?;
    let _sfnt_size = reader.u32()?;
    let compressed_length = reader.u32()?;
    reader.take(HEADER_BYTES - reader.position())?;
    if table_count == 0 {
        return Err(NotReadable);
    }
    Ok((table_count, compressed_length))
}

/// Reads one entry of the table directory.
fn read_entry(reader: &mut ByteReader<'_>) -> Result<DirectoryEntry, NotReadable> {
    let flags = reader.byte()?;
    let index = flags & 0x3F;
    let version = flags >> 6;
    let tag = if index == ARBITRARY_TAG {
        Tag::new(&reader.array::<4>()?)
    } else {
        Tag::new(KNOWN_TAGS[usize::from(index)])
    };
    let original_length = reader.base128()?;
    let is_glyph_table = tag == Tag::new(b"glyf") || tag == Tag::new(b"loca");
    let stored = match (is_glyph_table, version) {
        (true, 0) => Stored::TransformedGlyphs,
        (true, 3) | (false, 0) => Stored::Plain,
        (false, 1) if tag == Tag::new(b"hmtx") => Stored::TransformedMetrics,
        _ => return Err(NotReadable),
    };
    let length = if stored == Stored::Plain {
        original_length
    } else {
        reader.base128()?
    };
    Ok(DirectoryEntry {
        tag,
        stored,
        length: u64::from(length),
    })
}

/// The `hmtx` table of the `hmtx` transform `data` of a font of `metric_count` long metrics,
/// with its advances and side bearings of zero: the checks read only the advances.
///
/// # Errors
///
/// `NotReadable` when its flags are not those of the transform or it is shorter than its
/// advances.
pub(super) fn untransformed_metrics(
    data: &[u8],
    metric_count: u16,
) -> Result<Vec<u8>, NotReadable> {
    let mut reader = ByteReader::new(data);
    let flags = reader.byte()?;
    // Bits 0 and 1 tell which side bearing arrays are left out, at least one; the others are
    // reserved.
    if !matches!(flags, 1..=3) {
        return Err(NotReadable);
    }
    let mut table = Vec::with_capacity(4 * usize::from(metric_count));
    for _ in 0..metric_count {
        table.extend_from_slice(&reader.u16()?.to_be_bytes());
        table.extend_from_slice(&[0, 0]);
    }
    Ok(table)
}
