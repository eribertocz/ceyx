//! The order of the lists Ceyx orders itself (CNV-4.3).
//!
//! Folders, menus and catalog lists use the CLDR collation of the interface language, with
//! numbers compared as numbers. Members of the data keep the order Accipiter delivers: this
//! module is never used to order them again.

use std::cmp::Ordering;

use ceyx_contracts::error::Failure;
use icu_collator::options::CollatorOptions;
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::{CollatorBorrowed, CollatorPreferences};
use icu_locale_core::{Locale, locale};

/// An interface language of Ceyx (PRI-21).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InterfaceLanguage {
    /// English.
    English,
    /// Spanish.
    Spanish,
}

impl InterfaceLanguage {
    /// The language of the collation, built from a constant.
    const fn locale(self) -> Locale {
        match self {
            Self::English => locale!("en"),
            Self::Spanish => locale!("es"),
        }
    }
}

/// The CLDR collation of an interface language, numbers compared as numbers (CNV-4.3).
#[derive(Debug)]
pub struct Collation(CollatorBorrowed<'static>);

impl Collation {
    /// The collation of `language` (CNV-4.3).
    ///
    /// ```
    /// use ceyx_text::collation::{Collation, InterfaceLanguage};
    ///
    /// let collation = Collation::of(InterfaceLanguage::English).unwrap();
    /// let mut names = ["Item 10", "zeta", "Éclair", "Item 2"];
    /// names.sort_by(|left, right| collation.compare(left, right));
    /// assert_eq!(names, ["Éclair", "Item 2", "Item 10", "zeta"]);
    /// ```
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when the compiled data holds no collation for the language.
    pub fn of(language: InterfaceLanguage) -> Result<Self, Failure> {
        let mut preferences = CollatorPreferences::from(&language.locale());
        preferences.numeric_ordering = Some(CollationNumericOrdering::True);
        CollatorBorrowed::try_new(preferences, CollatorOptions::default())
            .map(Self)
            .map_err(internal_failure)
    }

    /// The order of `left` and `right` in a list (CNV-4.3).
    ///
    /// ```
    /// use std::cmp::Ordering;
    ///
    /// use ceyx_text::collation::{Collation, InterfaceLanguage};
    ///
    /// let spanish = Collation::of(InterfaceLanguage::Spanish).unwrap();
    /// assert_eq!(spanish.compare("Item 2", "Item 10"), Ordering::Less);
    /// assert_eq!(spanish.compare("ñu", "nz"), Ordering::Greater);
    /// ```
    #[must_use]
    pub fn compare(&self, left: &str, right: &str) -> Ordering {
        self.0.compare(left, right)
    }
}

/// The failure of a collation the compiled data cannot build: `CYX_INTERNAL`, without the
/// detail of the library.
fn internal_failure<Error>(_: Error) -> Failure {
    Failure::internal()
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{Collation, InterfaceLanguage, internal_failure};

    #[test]
    fn cnv_4_3_a_collation_the_data_cannot_build_is_internal() {
        assert_eq!(internal_failure(()).code_text(), "CYX_INTERNAL");
    }

    fn sorted(language: InterfaceLanguage, items: &[&'static str]) -> Vec<&'static str> {
        let collation = Collation::of(language).expect("compiled collation");
        let mut list = items.to_vec();
        list.sort_by(|left, right| collation.compare(left, right));
        list
    }

    #[test]
    fn cnv_4_3_item_2_before_item_10_in_english() {
        assert_eq!(
            sorted(InterfaceLanguage::English, &["Item 10", "Item 2", "Item 1"]),
            ["Item 1", "Item 2", "Item 10"]
        );
    }

    #[test]
    fn cnv_4_3_item_2_before_item_10_in_spanish() {
        assert_eq!(
            sorted(InterfaceLanguage::Spanish, &["Item 10", "Item 2", "Item 1"]),
            ["Item 1", "Item 2", "Item 10"]
        );
    }

    #[test]
    fn cnv_4_3_n_tilde_after_n_in_spanish() {
        assert_eq!(
            sorted(InterfaceLanguage::Spanish, &["oso", "ñu", "nube"]),
            ["nube", "ñu", "oso"]
        );
    }

    #[test]
    fn cnv_4_3_n_tilde_with_n_in_english() {
        assert_eq!(
            sorted(InterfaceLanguage::English, &["nz", "ña"]),
            ["ña", "nz"]
        );
    }

    #[test]
    fn cnv_4_3_accent_sorts_beside_its_letter_not_after_z() {
        assert_eq!(
            sorted(InterfaceLanguage::English, &["zeta", "Éclair", "eagle"]),
            ["eagle", "Éclair", "zeta"]
        );
    }

    #[test]
    fn cnv_4_3_case_does_not_put_capitals_first() {
        let collation = Collation::of(InterfaceLanguage::English).expect("compiled collation");
        assert_eq!(collation.compare("apple", "Banana"), Ordering::Less);
    }
}
