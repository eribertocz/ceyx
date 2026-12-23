//! The step `storage.layout` (ADM-2.3, ADM-7.10, ADM-7.11, ADM-7.18, STO-11.15): the layout
//! sequence read, nothing written.

use ceyx_contracts::error::Failure;
use ceyx_storage::layout::{KnownLayout, LayoutRead, read_layout_sequence};
use ceyx_storage::store::ObjectStore;

use crate::lines::{Lines, OutputBroken, Step};

/// The layout this version writes (STO-11.15).
pub(crate) const WRITTEN_LAYOUT: u32 = 1;

/// Reads the layout sequence of `store`, writing nothing: the number of its layout, or `None`
/// for a new store, which has no step.
///
/// # Errors
///
/// `CYX_STO_LAYOUT_NEWER` when the state names a layout this version does not know; the
/// failures of the reading of the sequence, unchanged.
pub(crate) async fn read_layout(store: &dyn ObjectStore) -> Result<Option<u32>, Failure> {
    match read_layout_sequence(store).await? {
        LayoutRead::NoStep => Ok(None),
        LayoutRead::Known(KnownLayout::One) => Ok(Some(1)),
    }
}

/// The line of `storage.layout` that passed, of `ceyx check` before an upgrade (ADM-7.18):
/// `ok storage.layout`, followed by `changes`, the layout `held` by the store and `written`, the
/// one the version writes, when the store holds an older one.
///
/// # Errors
///
/// [`OutputBroken`] when the line cannot be written.
pub(crate) fn print_layout(
    held: Option<u32>,
    written: u32,
    lines: &mut Lines<'_>,
) -> Result<(), OutputBroken> {
    match held {
        Some(held) if held < written => lines.layout_changes(held, written),
        _ => lines.ok(Step::StorageLayout),
    }
}
