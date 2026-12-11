//! Content objects, named by their identity (STO-3.1, STO-3.4).

use std::fmt::Write as _;

use ceyx_contracts::error::Failure;
use ceyx_crypto::sha256;

use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, corrupt, unavailable};

/// The largest generation of a content name (STO-3.1).
const LARGEST_GENERATION: u32 = 999_999;

/// The sends of one create at most: the first and two repeats (STO-3.8).
pub(super) const MOST_SENDS: u32 = 3;

/// The name of a content object (STO-3.1): the SHA-256 of its bytes and a generation, 0 to
/// 999 999. Its object is `content/<64 lowercase hexadecimal digits>/<generation>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentName {
    /// The SHA-256 of the bytes.
    digest: [u8; 32],
    /// The generation, 0 unless STO-9.6 raised it.
    generation: u32,
}

impl ContentName {
    /// The name of the content whose SHA-256 is `digest`, in `generation`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `generation` is above 999 999: a defect of the caller.
    pub fn new(digest: [u8; 32], generation: u32) -> Result<Self, Failure> {
        if generation > LARGEST_GENERATION {
            return Err(Failure::internal());
        }
        Ok(Self { digest, generation })
    }

    /// The SHA-256 of the content.
    #[must_use]
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }

    /// The generation of the content.
    #[must_use]
    pub const fn generation(&self) -> u32 {
        self.generation
    }

    /// The object name: `content/`, the 64 lowercase hexadecimal digits of the SHA-256, `/` and
    /// the generation in decimal without leading zeros (STO-3.1).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not an object name, which its form excludes.
    pub fn object_name(&self) -> Result<ObjectName, Failure> {
        let mut text = String::from("content/");
        for byte in self.digest {
            // Writing to a `String` cannot fail.
            let _ = write!(text, "{byte:02x}");
        }
        let _ = write!(text, "/{}", self.generation);
        ObjectName::new(&text)
    }
}

/// Writes `bytes` as a content object of `generation` and answers its name (STO-3.1). The
/// canonical form is the caller's business: the bytes are written as given. Content is written
/// before the step that names it (STO-3.4).
///
/// "Created" and "exists" are both a success. After an answer that is not clear the name is
/// read: present with the same bytes is a success; absent, the same bytes are sent again, at
/// most three sends in all (STO-3.8).
///
/// # Errors
///
/// [`Failure::internal`] when `generation` is above 999 999; `CYX_STO_CORRUPT` when the object
/// holds other bytes; `CYX_STO_UNAVAILABLE` when the third answer is still not clear, or the
/// failure of the store.
pub async fn write_content(
    store: &dyn ObjectStore,
    bytes: Vec<u8>,
    generation: u32,
) -> Result<ContentName, Failure> {
    let name = ContentName::new(sha256(&bytes), generation)?;
    let object = name.object_name()?;
    let length = u64::try_from(bytes.len()).map_err(|_| Failure::internal())?;
    for _ in 0..MOST_SENDS {
        match store.create(&object, bytes.clone()).await? {
            CreateOutcome::Created | CreateOutcome::Exists => return Ok(name),
            CreateOutcome::Unclear => match store.read(&object, length).await? {
                ReadOutcome::Found(found) if found == bytes => return Ok(name),
                ReadOutcome::Found(_) => return Err(corrupt()),
                ReadOutcome::Absent => {}
            },
        }
    }
    Err(unavailable())
}

/// Reads the content `name`, of at most `maximum_bytes` (STO-3.1): its bytes when their
/// SHA-256 is the name's, or [`ReadOutcome::Absent`].
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the SHA-256 differs or the object is larger than `maximum_bytes`
/// (STO-4.12); otherwise the failure of the store.
pub async fn read_content(
    store: &dyn ObjectStore,
    name: &ContentName,
    maximum_bytes: u64,
) -> Result<ReadOutcome, Failure> {
    match store.read(&name.object_name()?, maximum_bytes).await? {
        ReadOutcome::Found(bytes) if sha256(&bytes) == name.digest => Ok(ReadOutcome::Found(bytes)),
        ReadOutcome::Found(_) => Err(corrupt()),
        ReadOutcome::Absent => Ok(ReadOutcome::Absent),
    }
}
