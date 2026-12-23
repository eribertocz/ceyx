//! The search form of a text (CNV-4.1).
//!
//! Search compares texts after Unicode NFKC and default case folding, ignoring diacritics,
//! except that "ñ" and "n" differ; a match that is exact with its diacritics ranks first. A
//! diacritic is a character that the canonical decomposition (NFD) leaves with a canonical
//! combining class other than zero; the combining tilde (U+0303) on an "n" is kept.

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::properties::CanonicalCombiningClassMapBorrowed;
use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};

/// The combining tilde, which keeps "ñ" apart from "n".
const COMBINING_TILDE: char = '\u{303}';

/// The search form of a text: NFKC, then default case folding, with and without its
/// diacritics (CNV-4.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SearchForm {
    /// NFKC and default case folding, diacritics kept, in NFC.
    with_diacritics: String,
    /// The same text with its diacritics removed, "ñ" kept, in NFC.
    without_diacritics: String,
}

/// How a candidate matches a search (CNV-4.1). The order is the rank: a match exact with its
/// diacritics comes before one that is equal only without them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SearchRank {
    /// Equal with the diacritics kept.
    ExactWithDiacritics,
    /// Equal only once the diacritics are removed.
    WithoutDiacritics,
}

impl SearchForm {
    /// The search form of `text` (CNV-4.1).
    ///
    /// ```
    /// use ceyx_text::search::SearchForm;
    ///
    /// assert_eq!(SearchForm::of("CAFÉ"), SearchForm::of("café"));
    /// assert_ne!(SearchForm::of("cafe"), SearchForm::of("café"));
    /// ```
    #[must_use]
    pub fn of(text: &str) -> Self {
        let compatible = ComposingNormalizerBorrowed::new_nfkc().normalize(text);
        let folded = CaseMapperBorrowed::new().fold_string(&compatible);
        let composer = ComposingNormalizerBorrowed::new_nfc();
        let with_diacritics = composer.normalize(&folded).into_owned();
        let without_diacritics = composer.normalize(&remove_diacritics(&folded)).into_owned();
        Self {
            with_diacritics,
            without_diacritics,
        }
    }

    /// The form without diacritics, as text: the one two texts must share to match.
    ///
    /// ```
    /// use ceyx_text::search::SearchForm;
    ///
    /// assert_eq!(SearchForm::of("Café").as_str(), "cafe");
    /// assert_eq!(SearchForm::of("Año").as_str(), "año");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.without_diacritics
    }

    /// How `candidate` matches this search, or `None` when it does not (CNV-4.1).
    ///
    /// ```
    /// use ceyx_text::search::{SearchForm, SearchRank};
    ///
    /// let search = SearchForm::of("café");
    /// let rank = |candidate| search.rank(&SearchForm::of(candidate));
    /// assert_eq!(rank("Café"), Some(SearchRank::ExactWithDiacritics));
    /// assert_eq!(rank("Cafe"), Some(SearchRank::WithoutDiacritics));
    /// assert_eq!(rank("Tea"), None);
    /// ```
    #[must_use]
    pub fn rank(&self, candidate: &Self) -> Option<SearchRank> {
        if self.without_diacritics != candidate.without_diacritics {
            None
        } else if self.with_diacritics == candidate.with_diacritics {
            Some(SearchRank::ExactWithDiacritics)
        } else {
            Some(SearchRank::WithoutDiacritics)
        }
    }

    /// Whether `candidate` matches this search, with or without its diacritics (CNV-4.1).
    ///
    /// ```
    /// use ceyx_text::search::SearchForm;
    ///
    /// assert!(SearchForm::of("cafe").matches(&SearchForm::of("Café")));
    /// assert!(!SearchForm::of("ano").matches(&SearchForm::of("año")));
    /// ```
    #[must_use]
    pub fn matches(&self, candidate: &Self) -> bool {
        self.rank(candidate).is_some()
    }
}

/// `text` in NFD without its diacritics, keeping the combining tilde of an "n".
fn remove_diacritics(text: &str) -> String {
    let decomposed = DecomposingNormalizerBorrowed::new_nfd().normalize(text);
    let classes = CanonicalCombiningClassMapBorrowed::new();
    let mut kept = String::with_capacity(decomposed.len());
    let mut last_starter = None;
    for character in decomposed.chars() {
        if classes.get_u8(character) == 0 {
            last_starter = Some(character);
            kept.push(character);
        } else if character == COMBINING_TILDE && last_starter == Some('n') {
            kept.push(character);
        }
    }
    kept
}

#[cfg(test)]
mod tests;
