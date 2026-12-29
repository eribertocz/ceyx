//! An entry as the index holds it (STO-5.2): its state, a `ceyx.entry_state`, packed, with what
//! the filters of a list and of search read of it at hand.

use std::sync::Arc;

use ceyx_contracts::document::{DocumentIdentity, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateDocument, EntryStateKind, EntryStateTrash, Identity, Instant,
};
use ceyx_storage::sequence::{ContentName, StepNumber};

use super::body::{StoredBody, corrupt};
use super::packed::PackedEntry;
use super::search::SearchTexts;
use super::sequences::IndexedState;

/// Where an entry is in its life (CON-48).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryState {
    /// Never published: only a draft.
    Unpublished,
    /// Published: its last published version.
    Published(ContentName),
    /// In the Trash bin, with its last published version if it had one.
    Trash(Option<ContentName>),
}

/// What the filters of a list and of search read of an entry (CON-16.4): what it is and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryHead {
    /// Its `id`.
    pub id: Identifier,
    /// Its kind.
    pub kind: EntryStateKind,
    /// Its folder.
    pub folder: Identifier,
    /// Whether it was published: its texts for search are then of the published version, and else
    /// of a draft (CON-48.4).
    pub published: bool,
    /// Where it is in the trash bin, as its state holds it (CON-48.2, CON-66.1).
    pub trash: Option<Box<EntryStateTrash>>,
}

/// An entry a list or search found, as the index held it then: from it a list delivers the whole
/// `ceyx.entry` (CON-64.1, CON-48.3). It is shared, so finding many costs little.
#[derive(Clone, Debug)]
pub struct FoundEntry(Arc<HeldEntry>);

impl FoundEntry {
    /// What the filters read of it.
    #[must_use]
    pub fn head(&self) -> &EntryHead {
        &self.0.head
    }

    /// Its name, the key of the order `name` (CON-16.4).
    #[must_use]
    pub fn name(&self) -> &str {
        self.0.packed.name()
    }

    /// The instant of its last change, the key of the order `changed` (CON-16.4).
    #[must_use]
    pub fn changed(&self) -> &str {
        self.0.packed.changed()
    }

    /// The identity of its state (CON-48.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when it is not one, which it is.
    pub fn identity(&self) -> Result<Identity, Failure> {
        let identity = DocumentIdentity::of(&[], &|_: &[u8]| self.0.packed.identity);
        Identity::parse(identity.as_str()).ok_or_else(Failure::internal)
    }

    /// Its state, without its `search`, which no person receives (CON-48.3).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the state does not unpack, which it does.
    pub fn state(&self) -> Result<EntryStateDocument, Failure> {
        self.0.packed.document_without_search()
    }
}

/// An entry as the index keeps it.
#[derive(Debug)]
pub(super) struct HeldEntry {
    /// What the filters read of it.
    pub(super) head: EntryHead,
    /// The last step of its sequence the index knows.
    pub(super) last_step: StepNumber,
    /// Its state, with its identity.
    packed: Arc<PackedEntry>,
    /// Its texts for search, in the search form.
    pub(super) texts: SearchTexts,
}

impl HeldEntry {
    /// The entry whose state is `state`, and the document read from it.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is not a `ceyx.entry_state`, or names a content badly.
    pub(super) fn read(state: &IndexedState) -> Result<(Self, EntryStateDocument), Failure> {
        let packed = state.body.packed().ok_or_else(corrupt)?;
        let document = packed.document()?;
        state_in(&document)?;
        let search = document.search.as_ref();
        let texts = SearchTexts::of(
            &document.name,
            document.description.as_deref(),
            document.tags.as_deref().unwrap_or_default(),
            search
                .and_then(|search| search.texts.as_deref())
                .unwrap_or_default(),
        );
        let entry = Self {
            head: EntryHead {
                id: document.id.clone(),
                kind: document.kind,
                folder: document.folder.clone(),
                published: document.published.is_some(),
                trash: document.trash.clone().map(Box::new),
            },
            last_step: state.number,
            packed: Arc::clone(packed),
            texts,
        };
        Ok((entry, document))
    }

    /// The document of its state, whole.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the state does not unpack, which it does.
    pub(super) fn document(&self) -> Result<EntryStateDocument, Failure> {
        self.packed.document()
    }

    /// Its last step and its state, as a snapshot holds them (CON-54.3).
    pub(super) fn state(&self) -> IndexedState {
        IndexedState {
            number: self.last_step,
            body: StoredBody::entry(Arc::clone(&self.packed)),
        }
    }

    /// The entry as a list finds it.
    pub(super) fn found(held: &Arc<Self>) -> FoundEntry {
        FoundEntry(Arc::clone(held))
    }

    /// The bytes it takes besides itself, counted for the memory of the index (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        self.head.id.as_str().len()
            + self.head.folder.as_str().len()
            + self.head.trash.as_ref().map_or(0, |trash| {
                std::mem::size_of::<EntryStateTrash>()
                    + trash.from.as_str().len()
                    + trash.with.as_ref().map_or(0, |with| with.as_str().len())
                    + trash.since.as_str().len()
                    + trash.until.as_str().len()
                    + trash.by.issuer.capacity()
                    + trash.by.subject.capacity()
            })
            + std::mem::size_of::<PackedEntry>()
            + self.packed.bytes()
            + self.texts.bytes()
    }
}

/// An entry as the index delivers it (STO-5.2): its name, folder, tags, state and last step, and
/// the catalog items it uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedEntry {
    /// Its `id`.
    pub id: Identifier,
    /// Its kind.
    pub kind: EntryStateKind,
    /// Its name.
    pub name: String,
    /// Its folder.
    pub folder: Identifier,
    /// Its tags, in their order.
    pub tags: Vec<String>,
    /// Where it is in its life.
    pub state: EntryState,
    /// The last step of its sequence the index knows.
    pub last_step: StepNumber,
    /// The references of the catalog items it uses, in their order (`search.catalog`).
    pub catalog: Vec<String>,
    /// The library panels it uses, in their order (`uses`).
    pub uses: Vec<Identifier>,
    /// The instant of the last act that changed its state (`changed`), for the order `changed`
    /// of CON-16.4.
    pub changed: Instant,
    /// Where it is in the trash bin, as its state holds it: `since`, `until`, `from` and `with`
    /// (CON-48.2, CON-66.1).
    pub trash: Option<EntryStateTrash>,
}

/// Where the entry of `document` is in its life.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it names a content badly.
pub(super) fn state_in(document: &EntryStateDocument) -> Result<EntryState, Failure> {
    let published = document
        .published
        .as_ref()
        .map(|published| content_name(&published.content))
        .transpose()?;
    Ok(match (document.trash.is_some(), published) {
        (true, published) => EntryState::Trash(published),
        (false, Some(published)) => EntryState::Published(published),
        (false, None) => EntryState::Unpublished,
    })
}

impl IndexedEntry {
    /// The entry `held` as the index delivers it.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when its state does not unpack, which it does.
    pub(super) fn of(held: &HeldEntry) -> Result<Self, Failure> {
        let document = held.document()?;
        Ok(Self {
            state: state_in(&document)?,
            id: document.id,
            kind: document.kind,
            name: document.name,
            folder: document.folder,
            tags: document.tags.unwrap_or_default(),
            last_step: held.last_step,
            catalog: document
                .search
                .and_then(|search| search.catalog)
                .unwrap_or_default()
                .into_iter()
                .map(|item| item.reference)
                .collect(),
            uses: document
                .uses
                .unwrap_or_default()
                .into_iter()
                .map(|item| item.id)
                .collect(),
            changed: document.changed,
            trash: document.trash,
        })
    }
}

/// The content name `written` holds.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not 64 lowercase hexadecimal digits and a generation.
pub(crate) fn content_name(written: &EntryStateContentName) -> Result<ContentName, Failure> {
    content_name_of(&written.sha256, written.generation.get())
}

/// The content name of the SHA-256 written `sha256` and of `generation`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when it is not 64 lowercase hexadecimal digits and a generation.
pub(crate) fn content_name_of(sha256: &str, generation: i64) -> Result<ContentName, Failure> {
    let digits = sha256.as_bytes();
    if digits.len() != 64 {
        return Err(corrupt());
    }
    let mut digest = [0_u8; 32];
    for (byte, pair) in digest.iter_mut().zip(digits.chunks_exact(2)) {
        let [high, low] = pair else {
            return Err(corrupt());
        };
        let high = hexadecimal(*high).ok_or_else(corrupt)?;
        let low = hexadecimal(*low).ok_or_else(corrupt)?;
        *byte = high * 16 + low;
    }
    let generation = u32::try_from(generation).map_err(|_| corrupt())?;
    ContentName::new(digest, generation).map_err(|_| corrupt())
}

/// The value of the lowercase hexadecimal digit `digit`.
const fn hexadecimal(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}
