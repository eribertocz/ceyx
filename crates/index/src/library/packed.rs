//! The state of an entry in little memory (STO-5.7): every text of its `ceyx.entry_state` one
//! after the other in one text, and one list of numbers that says where each ends.
//!
//! The document is read strictly once, when the state enters the index; what is packed gives the
//! same document back without reading it again, so a list builds each entry in little time
//! (STO-12.5).

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContract, EntryStateCreated, EntryStateDocument, EntryStateDraft, EntryStateEndorsed,
    EntryStateKind, EntryStatePublished, EntryStateSearch, EntryStateSearchCatalogItem,
    EntryStateTrash, EntryStateUsesItem, Identity, Instant,
};

use super::packing::{PRESENT, Packer, Unpacker};

/// The place of the name among the texts packed first.
const NAME: usize = 3;

/// The place of the instant of the last change among them.
const CHANGED: usize = 5;

/// The state of an entry, packed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PackedEntry {
    /// Its texts, one after the other, in the order they are packed.
    pub(super) text: Box<str>,
    /// In the same order: per text where it ends, per list its length, per object whether it is
    /// present, and the generations of the contents.
    pub(super) shape: Box<[u32]>,
    /// The SHA-256 of its canonical bytes.
    pub(super) identity: [u8; 32],
}

impl PackedEntry {
    /// Packs `document`, whose canonical bytes have the SHA-256 `identity`. `search` is last, so
    /// that a reader that needs none of it stops there.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when it does not fit, which the limits of its contract exclude
    /// (CON-48.5).
    pub(super) fn pack(document: &EntryStateDocument, identity: [u8; 32]) -> Result<Self, Failure> {
        let mut packer = Packer::default();
        packer.text(&document.contract_version);
        packer.text(document.id.as_str());
        packer.text(document.kind.as_str());
        packer.text(&document.name);
        packer.text(document.folder.as_str());
        packer.text(document.changed.as_str());
        packer.text(document.created.at.as_str());
        packer.person(&document.created.by);
        packer.content(&document.first_version);
        packer.optional(document.description.as_ref(), |packer, text| {
            packer.text(text);
        });
        packer.optional(document.tags.as_ref(), |packer, tags| {
            packer.list(tags, |packer, tag| packer.text(tag));
        });
        packer.optional(document.uses.as_ref(), |packer, uses| {
            packer.list(uses, |packer, panel| {
                packer.text(panel.id.as_str());
                packer.text(panel.version.as_str());
            });
        });
        packer.optional(document.published.as_ref(), pack_published);
        packer.optional(document.draft.as_ref(), pack_draft);
        packer.optional(document.trash.as_ref(), pack_trash);
        packer.optional(document.endorsed.as_ref(), |packer, endorsed| {
            packer.shape.push(PRESENT);
            packer.text(endorsed.at.as_str());
            packer.person(&endorsed.by);
        });
        packer.optional(document.search.as_ref(), pack_search);
        if packer.too_large {
            return Err(Failure::internal());
        }
        Ok(Self {
            text: packer.text.into_boxed_str(),
            shape: packer.shape.into_boxed_slice(),
            identity,
        })
    }

    /// The document packed, whole.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when it is not as [`PackedEntry::pack`] left it.
    pub(super) fn document(&self) -> Result<EntryStateDocument, Failure> {
        let mut unpacker = self.unpacker();
        let mut document = unpack_all_but_search(&mut unpacker)?;
        document.search = unpacker.object(unpack_search)?;
        Ok(document)
    }

    /// The document packed, without its `search`, which is not delivered (CON-48.3).
    ///
    /// # Errors
    ///
    /// As [`PackedEntry::document`].
    pub(super) fn document_without_search(&self) -> Result<EntryStateDocument, Failure> {
        unpack_all_but_search(&mut self.unpacker())
    }

    /// The name of the entry.
    pub(super) fn name(&self) -> &str {
        self.text_at(NAME)
    }

    /// The instant of its last change.
    pub(super) fn changed(&self) -> &str {
        self.text_at(CHANGED)
    }

    /// The text at the place `at` of `shape`, where only texts are packed before it.
    fn text_at(&self, at: usize) -> &str {
        let end = |at: usize| {
            let end = self.shape.get(at).copied();
            end.and_then(|end| usize::try_from(end).ok())
        };
        let start = at.checked_sub(1).and_then(end).unwrap_or_default();
        end(at)
            .and_then(|end| self.text.get(start..end))
            .unwrap_or_default()
    }

    /// The bytes it takes besides itself, counted for the memory of the index.
    pub(super) const fn bytes(&self) -> usize {
        self.text.len() + std::mem::size_of_val(&*self.shape)
    }

    /// What gives the document back from its first field.
    fn unpacker(&self) -> Unpacker<'_> {
        Unpacker {
            text: &self.text,
            at: 0,
            shape: self.shape.iter(),
        }
    }
}

/// Packs `published`.
fn pack_published(packer: &mut Packer, published: &EntryStatePublished) {
    packer.shape.push(PRESENT);
    packer.text(published.at.as_str());
    packer.person(&published.by);
    packer.content(&published.content);
    packer.optional(published.note.as_ref(), |packer, note| packer.text(note));
}

/// Packs `draft`. The number of the step it comes after is larger than the numbers of `shape`, so
/// it is packed as a text.
fn pack_draft(packer: &mut Packer, draft: &EntryStateDraft) {
    packer.shape.push(PRESENT);
    packer.text(&draft.after.get().to_string());
    packer.text(draft.at.as_str());
    packer.person(&draft.by);
    packer.content(&draft.content);
}

/// Packs `trash`.
fn pack_trash(packer: &mut Packer, trash: &EntryStateTrash) {
    packer.shape.push(PRESENT);
    packer.person(&trash.by);
    packer.text(trash.from.as_str());
    packer.text(trash.since.as_str());
    packer.text(trash.until.as_str());
    packer.optional(trash.with.as_ref(), |packer, with| {
        packer.text(with.as_str());
    });
}

/// Packs `search`.
fn pack_search(packer: &mut Packer, search: &EntryStateSearch) {
    packer.shape.push(PRESENT);
    packer.optional(search.catalog.as_ref(), |packer, catalog| {
        packer.list(catalog, |packer, item| {
            packer.text(&item.reference);
            packer.optional(item.id.as_ref(), |packer, id| packer.text(id));
        });
    });
    packer.optional(search.texts.as_ref(), |packer, texts| {
        packer.list(texts, |packer, text| packer.text(text));
    });
}

/// The `draft` `unpacker` gives.
fn unpack_draft(unpacker: &mut Unpacker<'_>) -> Result<EntryStateDraft, Failure> {
    Ok(EntryStateDraft {
        after: unpacker.parsed(|after| after.parse().ok().and_then(SafeInteger::new))?,
        at: unpacker.parsed(Instant::parse)?,
        by: unpacker.person()?,
        content: unpacker.content()?,
    })
}

/// The document `unpacker` gives, its `search` left packed.
fn unpack_all_but_search(unpacker: &mut Unpacker<'_>) -> Result<EntryStateDocument, Failure> {
    Ok(EntryStateDocument {
        contract: EntryStateContract::CeyxEntryState,
        contract_version: unpacker.text()?.to_owned(),
        id: unpacker.parsed(Identifier::parse)?,
        kind: unpacker.parsed(EntryStateKind::from_text)?,
        name: unpacker.text()?.to_owned(),
        folder: unpacker.parsed(Identifier::parse)?,
        changed: unpacker.parsed(Instant::parse)?,
        created: EntryStateCreated {
            at: unpacker.parsed(Instant::parse)?,
            by: unpacker.person()?,
        },
        first_version: unpacker.content()?,
        description: unpacker.optional_text()?.map(str::to_owned),
        tags: unpacker.list(|unpacker| unpacker.text().map(str::to_owned))?,
        uses: unpacker.list(|unpacker| {
            Ok(EntryStateUsesItem {
                id: unpacker.parsed(Identifier::parse)?,
                version: unpacker.parsed(Identity::parse)?,
            })
        })?,
        published: unpacker.object(|unpacker| {
            Ok(EntryStatePublished {
                at: unpacker.parsed(Instant::parse)?,
                by: unpacker.person()?,
                content: unpacker.content()?,
                note: unpacker.optional_text()?.map(str::to_owned),
            })
        })?,
        draft: unpacker.object(unpack_draft)?,
        trash: unpacker.object(|unpacker| {
            Ok(EntryStateTrash {
                by: unpacker.person()?,
                from: unpacker.parsed(Identifier::parse)?,
                since: unpacker.parsed(Instant::parse)?,
                until: unpacker.parsed(Instant::parse)?,
                with: unpacker
                    .optional_text()?
                    .map(|with| Identifier::parse(with).ok_or_else(Failure::internal))
                    .transpose()?,
            })
        })?,
        endorsed: unpacker.object(|unpacker| {
            Ok(EntryStateEndorsed {
                at: unpacker.parsed(Instant::parse)?,
                by: unpacker.person()?,
            })
        })?,
        search: None,
    })
}

/// The `search` `unpacker` gives.
fn unpack_search(unpacker: &mut Unpacker<'_>) -> Result<EntryStateSearch, Failure> {
    Ok(EntryStateSearch {
        catalog: unpacker.list(|unpacker| {
            Ok(EntryStateSearchCatalogItem {
                reference: unpacker.text()?.to_owned(),
                id: unpacker.optional_text()?.map(str::to_owned),
            })
        })?,
        texts: unpacker.list(|unpacker| unpacker.text().map(str::to_owned))?,
    })
}
