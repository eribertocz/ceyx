//! The texts of an entry that search reads, in the search form of the Text door, and their
//! trigrams (STO-5.12, CON-16.5, CNV-4.1).
//!
//! An entry matches a query when the search form of the query is part of the search form of
//! one of its texts. The trigrams of the forms find the entries that may match without reading
//! every text; the forms then decide. A query shorter than a trigram is compared with every
//! text the index holds.

use std::collections::HashMap;

use ceyx_text::search::SearchForm;

use super::postings::Postings;

/// The bits of a character in a [`Trigram`]: no character takes more.
const CHARACTER_BITS: u32 = 21;

/// Three characters of a search form, one after the other in one number.
type Trigram = u64;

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
}

/// The texts of an entry that search reads, each in its search form, one after the other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SearchTexts {
    /// The forms, one after the other: the name, the description when there is one, the tags,
    /// then the texts of `search`.
    forms: Box<str>,
    /// Where each form ends.
    ends: Box<[u32]>,
    /// Whether there is a description.
    described: bool,
    /// How many tags there are.
    tags: usize,
}

impl SearchTexts {
    /// The texts an entry gives to search (CON-16.5), each in its search form: its `name`,
    /// `description`, `tags` and the texts `search` of its tabs and panels.
    pub(super) fn of(
        name: &str,
        description: Option<&str>,
        tags: &[String],
        search: &[String],
    ) -> Self {
        let texts = std::iter::once(name)
            .chain(description)
            .chain(tags.iter().map(String::as_str))
            .chain(search.iter().map(String::as_str));
        let mut forms = String::new();
        let mut ends = Vec::new();
        for text in texts {
            forms.push_str(SearchForm::of(text).as_str());
            // The texts of an entry are 4 096 bytes in all (STO-5.12), and no form is a
            // million times its text.
            ends.push(u32::try_from(forms.len()).unwrap_or(u32::MAX));
        }
        Self {
            forms: forms.into_boxed_str(),
            ends: ends.into_boxed_slice(),
            described: description.is_some(),
            tags: tags.len(),
        }
    }

    /// The forms, in the order of the texts.
    fn forms(&self) -> impl Iterator<Item = &str> {
        let mut start = 0;
        self.ends.iter().map(move |end| {
            let end = usize::try_from(*end).unwrap_or(usize::MAX);
            let form = self.forms.get(start..end).unwrap_or_default();
            start = end;
            form
        })
    }

    /// Where the text at the position `at` comes from.
    const fn place(&self, at: usize) -> TextPlace {
        let tags = if self.described { 2 } else { 1 };
        if at == 0 {
            TextPlace::Name
        } else if at < tags {
            TextPlace::Description
        } else if at < tags + self.tags {
            TextPlace::Tag(at - tags)
        } else {
            TextPlace::Search(at - tags - self.tags)
        }
    }

    /// How many texts are the entry's own: its name, description and tags.
    const fn own(&self) -> usize {
        self.tags + if self.described { 2 } else { 1 }
    }

    /// The places of the name, the description and the tags that hold `query`.
    pub(super) fn matching_own<'a>(
        &'a self,
        query: &'a SearchQuery,
    ) -> impl Iterator<Item = TextPlace> + 'a {
        self.matching(0..self.own(), query)
    }

    /// The places of the names of tabs and titles of panels that hold `query`.
    pub(super) fn matching_search<'a>(
        &'a self,
        query: &'a SearchQuery,
    ) -> impl Iterator<Item = TextPlace> + 'a {
        self.matching(self.own()..self.ends.len(), query)
    }

    /// The places of the texts at `texts` that hold `query`, in their order.
    fn matching<'a>(
        &'a self,
        texts: std::ops::Range<usize>,
        query: &'a SearchQuery,
    ) -> impl Iterator<Item = TextPlace> + 'a {
        self.forms()
            .enumerate()
            .take(texts.end)
            .skip(texts.start)
            .filter(|(_, form)| form.contains(query.as_str()))
            .map(|(at, _)| self.place(at))
    }

    /// The trigrams of every text, in increasing order, each once.
    pub(super) fn trigrams(&self) -> Vec<Trigram> {
        let mut trigrams = Vec::with_capacity(self.forms.len());
        self.forms()
            .for_each(|form| add_trigrams(form, &mut trigrams));
        trigrams.sort_unstable();
        trigrams.dedup();
        trigrams
    }

    /// The bytes the texts take besides themselves, counted for the memory of the index.
    pub(super) const fn bytes(&self) -> usize {
        self.forms.len() + std::mem::size_of_val(&*self.ends)
    }
}

/// Adds the trigrams of `form`, every three characters in a row, to `trigrams`.
fn add_trigrams(form: &str, trigrams: &mut Vec<Trigram>) {
    let whole = (1 << (3 * CHARACTER_BITS)) - 1;
    let mut last = 0;
    for (at, character) in form.chars().enumerate() {
        last = ((last << CHARACTER_BITS) | u64::from(u32::from(character))) & whole;
        if at >= 2 {
            trigrams.push(last);
        }
    }
}

/// The entries of each trigram of their texts, by the number the index gives each.
#[derive(Debug, Default)]
pub(super) struct TrigramIndex(HashMap<Trigram, Postings>);

impl TrigramIndex {
    /// Adds the entry `number` under `trigrams`.
    pub(super) fn add(&mut self, number: u32, trigrams: &[Trigram]) {
        for trigram in trigrams {
            self.0.entry(*trigram).or_default().add(number);
        }
    }

    /// Changes the trigrams of the entry `number` from `before` to `after`, both in increasing
    /// order: only those that differ are written.
    pub(super) fn change(&mut self, number: u32, before: &[Trigram], after: &[Trigram]) {
        for trigram in before {
            if after.binary_search(trigram).is_err()
                && let Some(entries) = self.0.get_mut(trigram)
            {
                entries.remove(number);
                if entries.is_empty() {
                    self.0.remove(trigram);
                }
            }
        }
        for trigram in after {
            if before.binary_search(trigram).is_err() {
                self.0.entry(*trigram).or_default().add(number);
            }
        }
    }

    /// The entries that may match `query`, in increasing order: those under every trigram of
    /// it, or `None`, meaning every entry, when it is shorter than a trigram.
    pub(super) fn candidates(&self, query: &SearchQuery) -> Option<Vec<u32>> {
        let mut trigrams = Vec::new();
        add_trigrams(query.as_str(), &mut trigrams);
        if trigrams.is_empty() {
            return None;
        }
        let entries: Option<Vec<&Postings>> =
            trigrams.iter().map(|trigram| self.0.get(trigram)).collect();
        let Some(mut entries) = entries else {
            return Some(Vec::new());
        };
        // The fewest first, so that the others are read as little as possible.
        entries.sort_by_key(|entries| entries.len());
        let mut entries = entries.into_iter();
        let mut found: Vec<u32> = entries
            .next()
            .map(|fewest| fewest.numbers().collect())
            .unwrap_or_default();
        entries.for_each(|entries| entries.retain_in(&mut found));
        Some(found)
    }

    /// The bytes the trigrams take, with the room they keep, counted for the memory of the
    /// index (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        // A hash table keeps an eighth of its places free and a byte per place.
        let places = self.0.capacity() * 8 / 7;
        places * (std::mem::size_of::<(Trigram, Postings)>() + 1)
            + self.0.values().map(Postings::bytes).sum::<usize>()
    }
}
