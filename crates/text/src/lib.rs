//! Text (8.5, number 5): the door of Unicode: NFC check, folding and collation.
//!
//! Text is the door of `icu_normalizer` and `icu_collator` (technology 9.2): no other module of
//! Ceyx uses them. In 0.1.0 it offers only [`normalization::is_nfc`], the check that a text is
//! in Unicode NFC (CON-1.12, CNV-4.4); folding and collation (CNV-4.1 to CNV-4.3) come with the
//! versions that use them.

pub mod normalization;
