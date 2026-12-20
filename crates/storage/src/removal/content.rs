//! Content named in a new step, never under a condemned name (STO-9.6, STO-3.1), and the content
//! name as a body writes it (`sha256` and `generation`).

use std::fmt::Write as _;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::Failure;

use crate::sequence::{ContentName, write_content};
use crate::store::ObjectStore;

/// The last generation of a content name (STO-3.1).
const LAST_GENERATION: u32 = 999_999;

/// What the writer's index holds of the condemned names of content (STO-9.5, STO-9.6). The
/// caller gives it; storage only asks.
pub trait CondemnedContent: Send + Sync {
    /// Whether `name` is condemned.
    ///
    /// # Errors
    ///
    /// The failure the index answers when it cannot say, such as a round that is not complete
    /// within 10 seconds (STO-5.10, STO-9.6); nothing is then written.
    fn is_condemned(&self, name: &ContentName) -> Result<bool, Failure>;
}

/// Writes `bytes` as content under the first generation, from 0, whose name is not condemned,
/// and answers the name a new step may give it (STO-9.6, STO-3.1).
///
/// # Errors
///
/// The failure of `condemned`; [`Failure::internal`] when every generation up to 999 999 is
/// condemned; otherwise the failures of [`write_content`].
pub async fn save_content(
    store: &dyn ObjectStore,
    bytes: Vec<u8>,
    condemned: &dyn CondemnedContent,
) -> Result<ContentName, Failure> {
    let digest = ceyx_crypto::sha256(&bytes);
    let mut generation = 0;
    while condemned.is_condemned(&ContentName::new(digest, generation)?)? {
        if generation == LAST_GENERATION {
            return Err(Failure::internal());
        }
        generation += 1;
    }
    write_content(store, bytes, generation).await
}

/// The value of the lowercase hexadecimal digit `digit`.
const fn hexadecimal(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

/// The content name a body writes as `sha256` and `generation`, or `None`.
pub(crate) fn content_name_of(sha256: &str, generation: SafeInteger) -> Option<ContentName> {
    let digits = sha256.as_bytes();
    if digits.len() != 64 {
        return None;
    }
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte =
            hexadecimal(*digits.get(index * 2)?)? * 16 + hexadecimal(*digits.get(index * 2 + 1)?)?;
    }
    let generation = u32::try_from(generation.get()).ok()?;
    ContentName::new(digest, generation).ok()
}

/// The 64 lowercase hexadecimal digits of `bytes`.
pub(crate) fn hexadecimal_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// `name` as a body writes it: its `sha256` and its `generation`.
///
/// # Errors
///
/// [`Failure::internal`] when the generation is not a safe integer, which its range excludes.
pub(crate) fn written_parts(name: &ContentName) -> Result<(String, SafeInteger), Failure> {
    let generation =
        SafeInteger::new(i64::from(name.generation())).ok_or_else(Failure::internal)?;
    Ok((hexadecimal_text(&name.digest()), generation))
}
