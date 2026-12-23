//! The form in which names that must be unique are compared (CNV-4.2).
//!
//! Names that must be unique (CON-16.3) and values matched to map shapes (MAP-4.2) compare after
//! NFC and simple case folding, independent of the language, with diacritics significant. The
//! name claim of the library is built from this form (CON-52.1).

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::ComposingNormalizerBorrowed;

/// A text in the unique-name form: NFC, then simple case folding, diacritics kept (CNV-4.2).
///
/// It is a type of its own, so that a name in this form is never taken for any other text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UniqueName(String);

impl UniqueName {
    /// The unique-name form of `text` (CNV-4.2).
    ///
    /// ```
    /// use ceyx_text::unique_name::UniqueName;
    ///
    /// assert_eq!(UniqueName::of("CAFÉ"), UniqueName::of("cafe\u{301}"));
    /// assert_ne!(UniqueName::of("Cafe"), UniqueName::of("Café"));
    /// ```
    #[must_use]
    pub fn of(text: &str) -> Self {
        let composed = ComposingNormalizerBorrowed::new_nfc().normalize(text);
        let mapper = CaseMapperBorrowed::new();
        Self(
            composed
                .chars()
                .map(|character| mapper.simple_fold(character))
                .collect(),
        )
    }

    /// The form as text, whose UTF-8 bytes the name claim hashes (CON-52.1).
    ///
    /// ```
    /// use ceyx_text::unique_name::UniqueName;
    ///
    /// assert_eq!(UniqueName::of("Papá").as_str(), "papá");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::UniqueName;

    #[test]
    fn cnv_4_2_cafe_with_accent_and_cafe_are_two_names() {
        assert_ne!(UniqueName::of("Café"), UniqueName::of("Cafe"));
    }

    #[test]
    fn cnv_4_2_cafe_small_and_capital_are_one_name() {
        assert_eq!(UniqueName::of("café"), UniqueName::of("CAFÉ"));
    }

    #[test]
    fn cnv_4_2_sharp_s_and_double_s_are_two_names_under_simple_folding() {
        assert_ne!(UniqueName::of("Straße"), UniqueName::of("STRASSE"));
        assert_eq!(UniqueName::of("STRASSE").as_str(), "strasse");
        assert_eq!(UniqueName::of("Straße").as_str(), "straße");
    }

    #[test]
    fn cnv_4_2_capital_sharp_s_folds_to_sharp_s() {
        assert_eq!(UniqueName::of("STRA\u{1e9e}E"), UniqueName::of("straße"));
    }

    #[test]
    fn cnv_4_2_decomposed_accent_is_the_same_name() {
        assert_eq!(UniqueName::of("Cafe\u{301}"), UniqueName::of("café"));
    }

    #[test]
    fn cnv_4_2_compatibility_ligature_is_kept() {
        assert_ne!(UniqueName::of("\u{fb01}le"), UniqueName::of("file"));
    }

    #[test]
    fn cnv_4_2_dotted_capital_i_is_independent_of_the_language() {
        assert_eq!(UniqueName::of("I").as_str(), "i");
    }

    #[test]
    fn cnv_4_2_con_52_1_papa_name_claim_row_10() {
        assert_eq!(
            UniqueName::of("Papá").as_str().as_bytes(),
            "pap\u{e1}".as_bytes()
        );
        assert_eq!(UniqueName::of("papá"), UniqueName::of("Papá"));
        assert_eq!(UniqueName::of("papa").as_str().as_bytes(), b"papa");
        assert_ne!(UniqueName::of("papa"), UniqueName::of("Papá"));
    }
}
