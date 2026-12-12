//! The step `storage.layout` (ADM-2.3, ADM-7.10, ADM-7.11, STO-11.15): the layout sequence
//! read, nothing written.

use ceyx_contracts::error::Failure;
use ceyx_storage::layout::{KnownLayout, LayoutRead, read_layout_sequence};
use ceyx_storage::store::ObjectStore;

/// Reads the layout sequence of `store`, writing nothing. A store without a step (a new store)
/// and a store of layout 1 pass.
///
/// # Errors
///
/// `CYX_STO_LAYOUT_NEWER` when the state names a layout this version does not know; the
/// failures of the reading of the sequence, unchanged.
pub(crate) async fn read_layout(store: &dyn ObjectStore) -> Result<(), Failure> {
    match read_layout_sequence(store).await? {
        LayoutRead::NoStep | LayoutRead::Known(KnownLayout::One) => Ok(()),
    }
}
