//! Text (8.5, number 5): the door of Unicode: NFC check, folding and collation.
//!
//! Text is the door of `icu_normalizer`, `icu_casemap`, `icu_collator` and `icu_locale_core`
//! (technology 9.2): no other module of Ceyx uses them. It offers the NFC check
//! ([`normalization::is_nfc`], CON-1.12, CNV-4.4), the search form ([`search::SearchForm`],
//! CNV-4.1), the unique-name form ([`unique_name::UniqueName`], CNV-4.2) and the order of the
//! lists Ceyx orders itself ([`collation::Collation`], CNV-4.3). Their data is compiled in, so
//! one input gives byte-identical output on every platform (ENG-4.1).

pub mod collation;
pub mod normalization;
pub mod search;
pub mod unique_name;

/// The Unicode version of the door: that of the data of `icu_normalizer`, `icu_casemap` and
/// `icu_collator`, which search and order use (CNV-4), as `ceyx.capabilities` states it
/// (CON-12.5 `unicode_version`).
pub const UNICODE_VERSION: &str = "18.0.0";
