//! The check of Unicode Normalization Form C (CON-1.12, CNV-4.4).
//!
//! Text that Ceyx stores or receives must already be in NFC: the server refuses text that is
//! not, and never changes it. This module therefore only answers whether a text is in NFC; it
//! offers no function that normalizes.

use icu_normalizer::ComposingNormalizerBorrowed;

/// Whether a text is in Unicode Normalization Form C (CON-1.12, CNV-4.4).
///
/// ```
/// use ceyx_text::normalization::is_nfc;
///
/// assert!(is_nfc("caf\u{e9}"));
/// assert!(!is_nfc("cafe\u{301}"));
/// ```
#[must_use]
pub fn is_nfc(text: &str) -> bool {
    ComposingNormalizerBorrowed::new_nfc().is_normalized(text)
}

#[cfg(test)]
mod tests {
    use super::is_nfc;

    #[test]
    fn con_1_12_empty_text_is_nfc() {
        assert!(is_nfc(""));
    }

    #[test]
    fn con_1_12_ascii_text_is_nfc() {
        assert!(is_nfc("Dashboard"));
    }

    #[test]
    fn con_1_12_precomposed_e_acute_is_nfc() {
        assert!(is_nfc("caf\u{e9}"));
    }

    #[test]
    fn con_1_12_e_with_combining_acute_is_not_nfc() {
        assert!(!is_nfc("cafe\u{301}"));
    }

    #[test]
    fn cnv_4_4_a_with_ring_above_is_nfc() {
        assert!(is_nfc("\u{c5}"));
    }

    #[test]
    fn cnv_4_4_angstrom_sign_is_not_nfc() {
        assert!(!is_nfc("\u{212b}"));
    }

    #[test]
    fn cnv_4_4_precomposed_hangul_syllable_is_nfc() {
        assert!(is_nfc("\u{ac00}"));
    }

    #[test]
    fn cnv_4_4_hangul_syllable_as_two_jamo_is_not_nfc() {
        assert!(!is_nfc("\u{1100}\u{1161}"));
    }

    #[test]
    fn cnv_4_4_d_dot_below_then_dot_above_is_nfc() {
        assert!(is_nfc("\u{1e0d}\u{307}"));
    }

    #[test]
    fn cnv_4_4_d_dot_above_then_dot_below_is_not_nfc() {
        assert!(!is_nfc("\u{1e0b}\u{323}"));
    }

    #[test]
    fn con_1_12_precomposed_n_tilde_is_nfc() {
        assert!(is_nfc("\u{f1}"));
    }

    #[test]
    fn con_1_12_n_with_combining_tilde_is_not_nfc() {
        assert!(!is_nfc("n\u{303}"));
    }
}
