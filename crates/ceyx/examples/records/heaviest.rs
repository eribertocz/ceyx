//! The heaviest search (PRF-8.4): the word found in the most items by someone who sees them all.

use std::collections::BTreeSet;

use ceyx_contracts::error::Failure;
use ceyx_index::library::{CatalogItems, Freshness, LibraryIndex, Search, SearchQuery};
use ceyx_library::entry::ListViewer;
use ceyx_storage::sequence::SequenceName;

use crate::library_data::{LibraryData, SEED};
use crate::people::Someone;
use crate::seeded::SeededRandomness;

/// The words drawn from those of the data, the most of which are found again.
const DRAWN: usize = 8_000;

/// The words tried, the shortest: a short word is also part of longer ones, so it is found in
/// more items.
const TRIED: usize = 200;

/// An index that is up to date.
struct UpToDate;

impl Freshness for UpToDate {
    fn behind(&self) -> Result<(), Failure> {
        Ok(())
    }

    fn is_unsettled(&self, _: &SequenceName) -> bool {
        false
    }
}

/// The word of `data` found in the most items of `index`, and in how many.
///
/// # Errors
///
/// The failure of the index or of the randomness.
pub(crate) fn heaviest_word(
    data: &LibraryData,
    index: &LibraryIndex,
) -> Result<(String, usize), Failure> {
    let randomness = SeededRandomness::new(SEED);
    let mut words = BTreeSet::new();
    for _ in 0..DRAWN {
        let word = data.words.one(&randomness)?;
        words.insert((word.len(), word.to_owned()));
    }
    let who = Someone::administrator();
    let viewer = ListViewer::new(who.asker(), data.server.roles, index, &UpToDate)?;
    let mut heaviest = (String::new(), 0);
    for (_, word) in words.into_iter().take(TRIED) {
        let Some(query) = SearchQuery::new(&word) else {
            continue;
        };
        let named = CatalogItems::default();
        let search = Search {
            query: &query,
            named: &named,
        };
        let mut found = Vec::new();
        index.search_found(&UpToDate, &viewer, search, &mut found)?;
        if found.len() > heaviest.1 {
            heaviest = (word, found.len());
        }
    }
    Ok(heaviest)
}
