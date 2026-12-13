//! A Brotli stream (RFC 7932) made only of uncompressed meta-blocks, so that the tests can
//! write a WOFF2 file without a compressor.

/// The bits of a stream, least significant first.
struct BitWriter {
    bytes: Vec<u8>,
    used_bits: u32,
}

impl BitWriter {
    fn write(&mut self, value: u32, count: u32) {
        for index in 0..count {
            if self.used_bits == 0 {
                self.bytes.push(0);
            }
            let bit = u8::try_from((value >> index) & 1).unwrap();
            *self.bytes.last_mut().unwrap() |= bit << self.used_bits;
            self.used_bits = (self.used_bits + 1) % 8;
        }
    }

    fn align(&mut self) {
        self.used_bits = 0;
    }
}

/// `data` as a Brotli stream: a window of 16 bits, meta-blocks of at most 65 536 stored
/// bytes, and an empty last meta-block.
pub(crate) fn compress_stored(data: &[u8]) -> Vec<u8> {
    let mut writer = BitWriter {
        bytes: Vec::new(),
        used_bits: 0,
    };
    writer.write(0, 1);
    for block in data.chunks(65_536) {
        writer.write(0, 1);
        writer.write(0, 2);
        writer.write(u32::try_from(block.len() - 1).unwrap(), 16);
        writer.write(1, 1);
        writer.align();
        writer.bytes.extend_from_slice(block);
    }
    writer.write(1, 1);
    writer.write(1, 1);
    writer.bytes
}
