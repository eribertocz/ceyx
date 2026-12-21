//! An entry as the index holds it (STO-5.2): read from the body of its state, a
//! `ceyx.entry_state`.

use ceyx_contracts::document::{ContractName, Identifier};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EntryStateContentName, EntryStateKind, EntryStateTrash, Instant, StepBody, read_entry_state,
};
use ceyx_storage::sequence::{ContentName, StepNumber};

use super::body::{corrupt, read_body};
use super::search::{SearchTexts, TextPlace};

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

/// An entry as the index holds it (STO-5.2): its name, folder, tags, state and last step, the
/// catalog items it uses and its texts for search.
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
    /// Its texts for search, in the search form.
    pub(super) texts: SearchTexts,
}

impl IndexedEntry {
    /// The entry the state `body` of step `last_step` holds.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when the body is not a `ceyx.entry_state`, or names a content badly.
    pub(super) fn read(body: &StepBody, last_step: StepNumber) -> Result<Self, Failure> {
        let read = read_body(body, ContractName::EntryState)?;
        let document = read_entry_state(&read).map_err(|_| corrupt())?;
        let published = document
            .published
            .as_ref()
            .map(|published| content_name(&published.content))
            .transpose()?;
        let state = match (document.trash.is_some(), published) {
            (true, published) => EntryState::Trash(published),
            (false, Some(published)) => EntryState::Published(published),
            (false, None) => EntryState::Unpublished,
        };
        let tags = document.tags.unwrap_or_default();
        let (catalog, search_texts) = document
            .search
            .map(|search| {
                (
                    search.catalog.unwrap_or_default(),
                    search.texts.unwrap_or_default(),
                )
            })
            .unwrap_or_default();
        let texts = texts_of(
            &document.name,
            document.description.as_deref(),
            &tags,
            &search_texts,
        );
        Ok(Self {
            id: document.id,
            kind: document.kind,
            name: document.name,
            folder: document.folder,
            tags,
            state,
            last_step,
            catalog: catalog.into_iter().map(|item| item.reference).collect(),
            uses: document
                .uses
                .unwrap_or_default()
                .into_iter()
                .map(|item| item.id)
                .collect(),
            changed: document.changed,
            trash: document.trash,
            texts,
        })
    }

    /// The bytes the entry takes, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.id.as_str().len()
            + self.name.len()
            + self.folder.as_str().len()
            + self.trash.as_ref().map_or(0, |trash| {
                trash.from.as_str().len()
                    + trash.with.as_ref().map_or(0, |with| with.as_str().len())
            })
            + self.tags.iter().map(String::len).sum::<usize>()
            + self.catalog.iter().map(String::len).sum::<usize>()
            + self.uses.iter().map(|id| id.as_str().len()).sum::<usize>()
            + self.texts.bytes()
    }
}

/// The texts search reads of an entry (CON-16.5): its name, description, tags and the texts
/// of `search`, each with its place.
fn texts_of(
    name: &str,
    description: Option<&str>,
    tags: &[String],
    search: &[String],
) -> SearchTexts {
    let mut places = vec![(TextPlace::Name, name)];
    if let Some(description) = description {
        places.push((TextPlace::Description, description));
    }
    places.extend(
        tags.iter()
            .enumerate()
            .map(|(at, tag)| (TextPlace::Tag(at), tag.as_str())),
    );
    places.extend(
        search
            .iter()
            .enumerate()
            .map(|(at, text)| (TextPlace::Search(at), text.as_str())),
    );
    SearchTexts::of(places)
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
