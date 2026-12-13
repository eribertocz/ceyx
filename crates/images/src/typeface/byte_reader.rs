//! A reader of the big-endian numbers of a WOFF2 header and table directory.

use super::NotReadable;

/// The bytes of a file, read from the start.
pub(super) struct ByteReader<'file> {
    bytes: &'file [u8],
    position: usize,
}

impl<'file> ByteReader<'file> {
    /// A reader at the start of `bytes`.
    pub(super) const fn new(bytes: &'file [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// The bytes already read.
    pub(super) const fn position(&self) -> usize {
        self.position
    }

    /// The next `count` bytes.
    pub(super) fn take(&mut self, count: usize) -> Result<&'file [u8], NotReadable> {
        let end = self.position.checked_add(count).ok_or(NotReadable)?;
        let taken = self.bytes.get(self.position..end).ok_or(NotReadable)?;
        self.position = end;
        Ok(taken)
    }

    /// The next byte.
    pub(super) fn byte(&mut self) -> Result<u8, NotReadable> {
        Ok(self.array::<1>()?[0])
    }

    /// The next 16-bit number.
    pub(super) fn u16(&mut self) -> Result<u16, NotReadable> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    /// The next 32-bit number.
    pub(super) fn u32(&mut self) -> Result<u32, NotReadable> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    /// The next `UIntBase128` of WOFF2: at most five bytes, no leading zero group, no
    /// overflow of 32 bits.
    pub(super) fn base128(&mut self) -> Result<u32, NotReadable> {
        let mut value: u32 = 0;
        for index in 0..5 {
            let byte = self.byte()?;
            if index == 0 && byte == 0x80 {
                return Err(NotReadable);
            }
            if value & 0xFE00_0000 != 0 {
                return Err(NotReadable);
            }
            value = (value << 7) | u32::from(byte & 0x7F);
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(NotReadable)
    }

    /// The next `N` bytes.
    pub(super) fn array<const N: usize>(&mut self) -> Result<[u8; N], NotReadable> {
        let mut array = [0; N];
        array.copy_from_slice(self.take(N)?);
        Ok(array)
    }
}
