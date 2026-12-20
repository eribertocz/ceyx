//! The blocks of a PEM text (RFC 7468) and their base64 (RFC 4648), read without
//! cryptography: Configuration reads the form of the TLS files and of the client key
//! (CFG-2.14, CFG-3.25).

/// The start of the line that opens a block.
const BEGIN: &[u8] = b"-----BEGIN ";
/// The start of the line that closes a block.
const END: &[u8] = b"-----END ";
/// The end of the lines that open and close a block.
const DASHES: &[u8] = b"-----";

/// One block of a PEM text: its label and the bytes its base64 writes. The bytes may be those
/// of a private key, so the block is never printed (ENG-3.10).
pub(super) struct Block {
    /// The label, between `BEGIN ` and the dashes.
    label: Vec<u8>,
    /// The bytes the base64 of the block writes.
    content: Vec<u8>,
}

impl Block {
    /// Whether the label of the block is `label`.
    pub(super) fn is_labeled(&self, label: &[u8]) -> bool {
        self.label == label
    }

    /// The bytes the base64 of the block writes.
    pub(super) fn content(&self) -> &[u8] {
        &self.content
    }

    /// The bytes the base64 of the block writes, taken from it.
    pub(super) fn into_content(self) -> Vec<u8> {
        self.content
    }
}

/// The blocks of the PEM text `text`, in their order, or `None` when a block is not closed by
/// the line of its label, a line of dashes is out of place or the base64 of a block is not
/// valid. Text outside the blocks is ignored; each line may end with `\r`.
pub(super) fn blocks(text: &[u8]) -> Option<Vec<Block>> {
    let mut blocks = Vec::new();
    let mut open: Option<(Vec<u8>, Vec<u8>)> = None;
    for line in text.split(|byte| *byte == b'\n') {
        let line = line.trim_ascii_end();
        match open.take() {
            None => {
                if line.starts_with(END) {
                    return None;
                }
                open = opening_label(line).map(|label| (label.to_vec(), Vec::new()));
            }
            Some((label, mut base64)) => {
                if line.starts_with(DASHES) {
                    if !closes(line, &label) {
                        return None;
                    }
                    let content = decode_base64(&base64)?;
                    blocks.push(Block { label, content });
                } else {
                    base64.extend(line.iter().filter(|byte| !byte.is_ascii_whitespace()));
                    open = Some((label, base64));
                }
            }
        }
    }
    open.is_none().then_some(blocks)
}

/// The label of `line` when it opens a block, `-----BEGIN <label>-----` with a label that is
/// not empty.
fn opening_label(line: &[u8]) -> Option<&[u8]> {
    let label = line.strip_prefix(BEGIN)?.strip_suffix(DASHES)?;
    (!label.is_empty() && !label.contains(&b'-')).then_some(label)
}

/// Whether `line` is `-----END <label>-----`.
fn closes(line: &[u8], label: &[u8]) -> bool {
    line.strip_prefix(END)
        .and_then(|rest| rest.strip_suffix(DASHES))
        .is_some_and(|written| written == label)
}

/// The bytes of the base64 `text` (RFC 4648, section 4): groups of four characters of the
/// standard alphabet, `=` only to pad the last group, and the unused bits zero; `None`
/// otherwise or when `text` is empty.
fn decode_base64(text: &[u8]) -> Option<Vec<u8>> {
    if text.is_empty() || !text.len().is_multiple_of(4) {
        return None;
    }
    let groups = text.len() / 4;
    let mut bytes = Vec::with_capacity(groups * 3);
    for (index, group) in text.chunks_exact(4).enumerate() {
        let padding = group.iter().rev().take_while(|byte| **byte == b'=').count();
        if padding > 2 || (padding > 0 && index + 1 != groups) {
            return None;
        }
        let mut bits: u32 = 0;
        for byte in &group[..4 - padding] {
            bits = (bits << 6) | u32::from(sextet(*byte)?);
        }
        bits <<= 6 * padding;
        let written = bits.to_be_bytes();
        let kept = 3 - padding;
        if written[1 + kept..].iter().any(|unused| *unused != 0) {
            return None;
        }
        bytes.extend_from_slice(&written[1..=kept]);
    }
    Some(bytes)
}

/// The six bits of the base64 character `byte`, or `None` when it is not of the alphabet.
fn sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}
