//! Whether an entry holds a name it claimed: its state, read from storage, has that folder and
//! that name, out of the trash bin (STO-3.12 step 1, CON-16.3, CON-16.14).

use ceyx_contracts::document::Identifier;
use ceyx_storage::claim::{ClaimHolders, ClaimKind, ClaimName};
use ceyx_storage::store::{ObjectStore, StoreFuture};
use ceyx_storage::tree::NameForm;

use super::state::read_entry;

/// The entries as the claims of their names read them.
pub(crate) struct EntryHolders<'a> {
    /// The store.
    pub(crate) store: &'a dyn ObjectStore,
    /// The form of CNV-4.2 of names.
    pub(crate) forms: &'a dyn NameForm,
}

/// The kind of claim of the kind `kind` of `ceyx.entry_state`, `None` for another.
pub(super) fn kind_of(kind: &str) -> Option<ClaimKind> {
    match kind {
        "dashboard" => Some(ClaimKind::Dashboard),
        "pattern" => Some(ClaimKind::Pattern),
        "library_panel" => Some(ClaimKind::LibraryPanel),
        _ => None,
    }
}

impl ClaimHolders for EntryHolders<'_> {
    fn holds<'a>(&'a self, item: &'a Identifier, claim: &'a ClaimName) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let Some(stored) = read_entry(self.store, item).await? else {
                return Ok(false);
            };
            let state = &stored.state;
            let Some(kind) = kind_of(state.kind.as_str()) else {
                return Ok(false);
            };
            let held = ClaimName::new(&state.folder, kind, &self.forms.form(&state.name))?;
            Ok(state.trash.is_none() && held == *claim)
        })
    }
}
