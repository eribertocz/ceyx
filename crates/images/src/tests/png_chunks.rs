//! The chunks of a PNG file, read and added by the tests.

const SIGNATURE_LENGTH: usize = 8;

/// The CRC-32 of a chunk (ISO 3309), as PNG defines it.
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

/// The types of the chunks of `png`, in order.
pub(crate) fn chunk_types(png: &[u8]) -> Vec<String> {
    let mut types = Vec::new();
    let mut offset = SIGNATURE_LENGTH;
    while offset + 8 <= png.len() {
        let length = u32::from_be_bytes(png[offset..offset + 4].try_into().unwrap());
        let length = usize::try_from(length).unwrap();
        types.push(String::from_utf8(png[offset + 4..offset + 8].to_vec()).unwrap());
        offset += 12 + length;
    }
    types
}

/// `png` with a chunk of `chunk_type` and `data` added after its header chunk.
pub(crate) fn with_chunk_after_header(png: &[u8], chunk_type: [u8; 4], data: &[u8]) -> Vec<u8> {
    let header_end = SIGNATURE_LENGTH + 12 + 13;
    let mut chunk = Vec::new();
    chunk.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
    let mut typed = chunk_type.to_vec();
    typed.extend_from_slice(data);
    chunk.extend_from_slice(&typed);
    chunk.extend_from_slice(&crc32(&typed).to_be_bytes());
    let mut result = png[..header_end].to_vec();
    result.extend_from_slice(&chunk);
    result.extend_from_slice(&png[header_end..]);
    result
}
