//! The `id` of a folder (CON-17.8): derived from its owner for a personal folder, new from the
//! randomness port for a shared one.

use ceyx_clock_and_randomness::{Clock, Randomness, new_identifier};
use ceyx_contracts::document::{DocumentIdentity, Identifier, Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_storage::tree::{FolderKind, FolderOwner, HeldTree};

/// The hexadecimal digits of the SHA-256 of the owner an `id` of a personal folder keeps.
const PERSONAL_DIGITS: usize = 62;

/// The digits it keeps when the derived `id` is held by another folder.
const SHORTER_DIGITS: usize = 58;

/// The numbers that follow the shorter digits, tried in order.
const SUFFIXES: std::ops::RangeInclusive<u16> = 1..=999;

/// The `id` derived from `owner` of their personal folder: `p_` and the first 62 lowercase
/// hexadecimal digits of the SHA-256 of the canonical form of `owner` (CON-16.23), the same
/// before and after the folder is stored (ROL-10.1, CON-17.8). The folder's `id` in a tree is
/// [`personal_folder_id_in`].
///
/// # Errors
///
/// [`Failure::internal`] when the `id` would not have the form of CON-1.6, which it has.
pub fn personal_folder_id(owner: &FolderOwner) -> Result<Identifier, Failure> {
    personal_identifier(owner, PERSONAL_DIGITS, None)
}

/// `p_`, the first `digits` hexadecimal digits of the SHA-256 of the canonical form of
/// `owner`, and `_` and `suffix` when given.
fn personal_identifier(
    owner: &FolderOwner,
    digits: usize,
    suffix: Option<u16>,
) -> Result<Identifier, Failure> {
    let node = Node::Object(vec![
        ("issuer".to_owned(), Node::Text(owner.issuer.clone())),
        ("subject".to_owned(), Node::Text(owner.subject.clone())),
    ]);
    let identity = DocumentIdentity::of(&canonical_bytes(&node), &ceyx_crypto::sha256);
    let digits = identity
        .as_str()
        .strip_prefix("sha256:")
        .and_then(|hexadecimal| hexadecimal.get(..digits))
        .ok_or_else(Failure::internal)?;
    let text = match suffix {
        None => format!("p_{digits}"),
        Some(suffix) => format!("p_{digits}_{suffix}"),
    };
    Identifier::parse(&text).ok_or_else(Failure::internal)
}

/// The `id` of the personal folder of `owner` in `tree` (CON-17.8): the `id` of their personal
/// folder when it is stored; otherwise [`personal_folder_id`], unless a folder that is not
/// theirs holds it (a folder reassigned keeps its `id`, ROL-10.5), and then `p_`, the first 58
/// of those digits, `_` and the first of 1 to 999 that gives an `id` not held in the tree.
///
/// # Errors
///
/// [`Failure::internal`] when the 999 are all held, which needs 999 reassigned folders of one
/// owner.
pub fn personal_folder_id_in(tree: &HeldTree, owner: &FolderOwner) -> Result<Identifier, Failure> {
    let stored = tree.folders().find(
        |folder| matches!(&folder.kind, FolderKind::Personal { owner: held, .. } if held == owner),
    );
    if let Some(folder) = stored {
        return Ok(folder.id.clone());
    }
    let derived = personal_folder_id(owner)?;
    if tree.folder(&derived).is_none() {
        return Ok(derived);
    }
    for suffix in SUFFIXES {
        let id = personal_identifier(owner, SHORTER_DIGITS, Some(suffix))?;
        if tree.folder(&id).is_none() {
            return Ok(id);
        }
    }
    Err(Failure::internal())
}

/// A new `id` of a shared folder: `f_` and the 32 lowercase hexadecimal digits of a new
/// identifier of the randomness port (CON-17.8, ENG-4.2).
///
/// # Errors
///
/// The failure of [`new_identifier`]; [`Failure::internal`] when the `id` would not have the
/// form of CON-1.6, which it has.
pub fn new_shared_folder_id(
    clock: &dyn Clock,
    randomness: &dyn Randomness,
) -> Result<Identifier, Failure> {
    let identifier = new_identifier(clock, randomness)?;
    Identifier::parse(&format!("f_{}", identifier.simple())).ok_or_else(Failure::internal)
}
