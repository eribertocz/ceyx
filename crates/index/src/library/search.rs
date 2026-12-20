//! The texts of an entry that search reads, in the search form of the Text door, and their
//! trigrams (STO-5.12, CON-16.5, CNV-4.1).
//!
//! An entry matches a query when the search form of the query is part of the search form of
//! one of its texts. The trigrams of the forms find the entries that may match without reading
//! every text; the forms then decide. A query shorter than a trigram is compared with every
//! text the index holds.

use std::collections::{BTreeMap, BTreeSet};

use ceyx_text::search::SearchForm;

/// Three characters of a search form.
type Trigram = [char; 3];

/// Where a text of an entry comes from (CON-16.5), so that the one who searches can say whether
/// it counts for them (CON-16.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextPlace {
    /// The name of the entry.
    Name,
    /// Its description.
    Description,
    /// Its tag at this position of `tags`.
    Tag(usize),
    /// The text at this position of `search.texts`: the name of a tab or the title of a panel.
    Search(usize),
}

/// A query of search, in the search form (CNV-4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchQuery(String);

impl SearchQuery {
    /// The query `text`, or `None` when its search form is empty.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let form = SearchForm::of(text).as_str().to_owned();
        (!form.is_empty()).then_some(Self(form))
    }

    /// The search form of the query.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The trigrams of the query, or `None` when it is shorter than one.
    fn trigrams(&self) -> Option<BTreeSet<Trigram>> {
        let trigrams = trigrams_of(&self.0);
        (!trigrams.is_empty()).then_some(trigrams)
    }
}

/// The texts of an entry that search reads, each in its search form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SearchTexts(Vec<(TextPlace, String)>);

impl SearchTexts {
    /// The texts at `places`, each in its search form.
    pub(super) fn of<'a>(places: impl IntoIterator<Item = (TextPlace, &'a str)>) -> Self {
        Self(
            places
                .into_iter()
                .map(|(place, text)| (place, SearchForm::of(text).as_str().to_owned()))
                .collect(),
        )
    }

    /// The places of the texts that hold `query`, in the order of the texts.
    pub(super) fn matching<'a>(
        &'a self,
        query: &'a SearchQuery,
    ) -> impl Iterator<Item = TextPlace> + 'a {
        self.0
            .iter()
            .filter(|(_, form)| form.contains(query.as_str()))
            .map(|(place, _)| *place)
    }

    /// The trigrams of every text.
    fn trigrams(&self) -> BTreeSet<Trigram> {
        self.0
            .iter()
            .flat_map(|(_, form)| trigrams_of(form))
            .collect()
    }

    /// The bytes the texts take, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        self.0
            .iter()
            .map(|(_, form)| form.len() + std::mem::size_of::<(TextPlace, String)>())
            .sum()
    }
}

/// The trigrams of `form`: every three characters in a row.
fn trigrams_of(form: &str) -> BTreeSet<Trigram> {
    let characters: Vec<char> = form.chars().collect();
    characters
        .windows(3)
        .filter_map(|window| <[char; 3]>::try_from(window).ok())
        .collect()
}

/// The entries of each trigram of their texts.
#[derive(Debug, Default)]
pub(super) struct TrigramIndex(BTreeMap<Trigram, BTreeSet<String>>);

impl TrigramIndex {
    /// Adds the entry `id` under the trigrams of `texts`.
    pub(super) fn add(&mut self, id: &str, texts: &SearchTexts) {
        for trigram in texts.trigrams() {
            self.0.entry(trigram).or_default().insert(id.to_owned());
        }
    }

    /// Removes the entry `id` from the trigrams of `texts`.
    pub(super) fn remove(&mut self, id: &str, texts: &SearchTexts) {
        for trigram in texts.trigrams() {
            if let Some(entries) = self.0.get_mut(&trigram) {
                entries.remove(id);
                if entries.is_empty() {
                    self.0.remove(&trigram);
                }
            }
        }
    }

    /// The entries that may match `query`: those under every trigram of it, or `None`, meaning
    /// every entry, when it is shorter than a trigram.
    pub(super) fn candidates(&self, query: &SearchQuery) -> Option<BTreeSet<String>> {
        let mut trigrams = query.trigrams()?.into_iter();
        let first = trigrams.next()?;
        let mut found = self.0.get(&first).cloned().unwrap_or_default();
        for trigram in trigrams {
            let Some(entries) = self.0.get(&trigram) else {
                return Some(BTreeSet::new());
            };
            found.retain(|id| entries.contains(id));
        }
        Some(found)
    }

    /// The bytes the trigrams take, counted for the memory of the index.
    pub(super) fn bytes(&self) -> usize {
        self.0
            .values()
            .map(|entries| {
                std::mem::size_of::<Trigram>()
                    + entries.iter().map(String::len).sum::<usize>()
                    + entries.len() * std::mem::size_of::<String>()
            })
            .sum()
    }
}
