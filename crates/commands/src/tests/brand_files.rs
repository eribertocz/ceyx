//! Invented files of a company brand for the tests of the step `brand`: a PNG logo that passes
//! ADM-10.2 and a WOFF2 typeface file that passes DSG-4.11, written by hand so that the tests
//! need no image or font library (ENG-1.2).

/// The width of the logo, and the height of the square one, in pixels: at least 64 pixels
/// high (ADM-10.2).
const LOGO_SIDE: u32 = 64;

/// The CRC-32 of PNG (ISO 3309).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// The Adler-32 of zlib (RFC 1950).
fn adler32(bytes: &[u8]) -> u32 {
    let (mut low, mut high) = (1_u32, 0_u32);
    for byte in bytes {
        low = (low + u32::from(*byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    (high << 16) | low
}

/// The chunk of `chunk_type` holding `data`.
fn chunk(chunk_type: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut typed = chunk_type.to_vec();
    typed.extend_from_slice(data);
    let mut chunk = u32::try_from(data.len()).unwrap().to_be_bytes().to_vec();
    chunk.extend_from_slice(&typed);
    chunk.extend_from_slice(&crc32(&typed).to_be_bytes());
    chunk
}

/// A grey PNG of 64 × 64 pixels.
pub(super) fn logo_png() -> Vec<u8> {
    logo_png_of_height(LOGO_SIDE)
}

/// A grey PNG 64 pixels wide and `height` pixels high, its pixels in one stored deflate block.
pub(super) fn logo_png_of_height(height: u32) -> Vec<u8> {
    let row_bytes = usize::try_from(LOGO_SIDE).unwrap();
    let mut pixels = Vec::new();
    for _ in 0..height {
        pixels.push(0);
        pixels.extend(std::iter::repeat_n(128, row_bytes));
    }
    let length = u16::try_from(pixels.len()).unwrap();
    let mut compressed = vec![0x78, 0x01, 0x01];
    compressed.extend_from_slice(&length.to_le_bytes());
    compressed.extend_from_slice(&(!length).to_le_bytes());
    compressed.extend_from_slice(&pixels);
    compressed.extend_from_slice(&adler32(&pixels).to_be_bytes());
    let mut header = LOGO_SIDE.to_be_bytes().to_vec();
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(chunk(*b"IHDR", &header));
    png.extend(chunk(*b"IDAT", &compressed));
    png.extend(chunk(*b"IEND", &[]));
    png
}

/// The characters of DSG-4.11 with the ten digits, in the order of their code points.
fn characters() -> Vec<char> {
    let mut characters: Vec<char> = ('0'..='9').chain('A'..='Z').chain('a'..='z').collect();
    characters.extend("ÁÉÍÓÚÜÑáéíóúüñ¿¡".chars());
    characters.extend(['\u{2212}', '\u{2026}', '\u{00A0}', '\u{202F}']);
    characters.sort_unstable();
    characters
}

/// A `cmap` of one format 12 subtable: the n-th character maps to glyph n + 1.
fn character_map(characters: &[char]) -> Vec<u8> {
    let mut table = vec![0, 0, 0, 1, 0, 3, 0, 10];
    table.extend_from_slice(&12_u32.to_be_bytes());
    table.extend_from_slice(&[0, 12, 0, 0]);
    table.extend_from_slice(
        &u32::try_from(16 + 12 * characters.len())
            .unwrap()
            .to_be_bytes(),
    );
    table.extend_from_slice(&0_u32.to_be_bytes());
    table.extend_from_slice(&u32::try_from(characters.len()).unwrap().to_be_bytes());
    for (index, character) in characters.iter().enumerate() {
        let code_point = u32::from(*character);
        table.extend_from_slice(&code_point.to_be_bytes());
        table.extend_from_slice(&code_point.to_be_bytes());
        table.extend_from_slice(&u32::try_from(index + 1).unwrap().to_be_bytes());
    }
    table
}

/// A `head` of 2 048 units per em.
fn font_header() -> Vec<u8> {
    let mut table = vec![0; 54];
    table[0..4].copy_from_slice(&0x0001_0000_u32.to_be_bytes());
    table[12..16].copy_from_slice(&0x5F0F_3CF5_u32.to_be_bytes());
    table[18..20].copy_from_slice(&2_048_u16.to_be_bytes());
    table
}

/// An `hhea` of Inter's line metrics for `glyphs` glyphs.
fn horizontal_header(glyphs: usize) -> Vec<u8> {
    let mut table = vec![0; 36];
    table[0..4].copy_from_slice(&0x0001_0000_u32.to_be_bytes());
    table[4..6].copy_from_slice(&1_984_i16.to_be_bytes());
    table[6..8].copy_from_slice(&(-494_i16).to_be_bytes());
    table[34..36].copy_from_slice(&u16::try_from(glyphs).unwrap().to_be_bytes());
    table
}

/// An `hmtx` where every glyph has one advance, so the digits are tabular.
fn horizontal_metrics(glyphs: usize) -> Vec<u8> {
    let mut table = Vec::new();
    for _ in 0..glyphs {
        table.extend_from_slice(&1_200_u16.to_be_bytes());
        table.extend_from_slice(&0_i16.to_be_bytes());
    }
    table
}

/// `data` as a Brotli stream (RFC 7932) of stored meta-blocks of at most 65 536 bytes, with a
/// window of 16 bits and an empty last meta-block.
fn brotli_stored(data: &[u8]) -> Vec<u8> {
    let mut bits: Vec<bool> = vec![false];
    let mut stream = Vec::new();
    for block in data.chunks(65_536) {
        push(&mut bits, 0, 3);
        push(&mut bits, u32::try_from(block.len() - 1).unwrap(), 16);
        push(&mut bits, 1, 1);
        stream.extend(pack(&bits));
        stream.extend_from_slice(block);
        bits.clear();
    }
    push(&mut bits, 3, 2);
    stream.extend(pack(&bits));
    stream
}

/// `bits` followed by the `count` low bits of `value`, least significant first.
fn push(bits: &mut Vec<bool>, value: u32, count: u32) {
    bits.extend((0..count).map(|index| (value >> index) & 1 == 1));
}

/// `value` as a `UIntBase128` of WOFF2: groups of 7 bits, most significant first, without a
/// leading zero group.
fn base128(value: usize) -> Vec<u8> {
    let mut groups = vec![u8::try_from(value & 0x7F).unwrap()];
    let mut rest = value >> 7;
    while rest > 0 {
        groups.push(u8::try_from(rest & 0x7F).unwrap() | 0x80);
        rest >>= 7;
    }
    groups.reverse();
    groups
}

/// `bits` as bytes, least significant bit first, the last byte padded with zeros.
fn pack(bits: &[bool]) -> Vec<u8> {
    bits.chunks(8)
        .map(|byte| {
            byte.iter().enumerate().fold(0_u8, |packed, (index, bit)| {
                packed | (u8::from(*bit) << index)
            })
        })
        .collect()
}

/// A WOFF2 typeface file with `cmap`, `head`, `hhea` and `hmtx`, untransformed.
pub(super) fn typeface_woff2() -> Vec<u8> {
    let characters = characters();
    let glyphs = characters.len() + 1;
    let tables = [
        (0_u8, character_map(&characters)),
        (1, font_header()),
        (2, horizontal_header(glyphs)),
        (3, horizontal_metrics(glyphs)),
    ];
    let mut directory = Vec::new();
    let mut data = Vec::new();
    for (flags, table) in &tables {
        directory.push(*flags);
        directory.extend(base128(table.len()));
        data.extend_from_slice(table);
    }
    let compressed = brotli_stored(&data);
    let total = 48 + directory.len() + compressed.len();
    let mut file = b"wOF2".to_vec();
    file.extend_from_slice(&0x0001_0000_u32.to_be_bytes());
    file.extend_from_slice(&u32::try_from(total).unwrap().to_be_bytes());
    file.extend_from_slice(&u16::try_from(tables.len()).unwrap().to_be_bytes());
    file.extend_from_slice(&[0, 0]);
    file.extend_from_slice(&u32::try_from(data.len() + 12).unwrap().to_be_bytes());
    file.extend_from_slice(&u32::try_from(compressed.len()).unwrap().to_be_bytes());
    file.extend_from_slice(&[0, 1, 0, 0]);
    file.extend_from_slice(&[0; 20]);
    file.extend(directory);
    file.extend(compressed);
    file
}
