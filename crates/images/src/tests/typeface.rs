//! ADM-10.5 and DSG-4.11: a company typeface is WOFF2, at most 1 MiB, holds tabular figures and
//! the characters Ceyx needs, and gets a `size-adjust` when its line metrics differ from Inter's
//! (administration test case 33; design system test cases 22, 22a and 22b).

use ceyx_contracts::error::ErrorCode;

use super::test_font::{
    INTER_METRICS, Metrics, Os2Table, TestFont, Woff2Entry, required_characters, woff2,
};
use crate::{AcceptedTypefaceFile, check_typeface_file};

fn accepted(font: &TestFont) -> AcceptedTypefaceFile {
    check_typeface_file(&font.woff2()).unwrap()
}

fn assert_refused(file: &[u8]) {
    let failure = check_typeface_file(file).unwrap_err();
    assert_eq!(
        failure.code_text(),
        ErrorCode::DSG_TYPEFACE_REFUSED.as_str()
    );
}

fn size_adjust_text(font: &TestFont) -> Option<String> {
    accepted(font)
        .size_adjust()
        .map(|size_adjust| size_adjust.to_string())
}

fn with_horizontal_header(height: i16) -> TestFont {
    TestFont {
        horizontal_header: Metrics {
            ascender: height - 500,
            descender: -500,
            line_gap: 0,
        },
        ..TestFont::complete()
    }
}

#[test]
fn dsg_4_11_a_complete_typeface_is_accepted_without_size_adjust() {
    assert_eq!(size_adjust_text(&TestFont::complete()), None);
}

#[test]
fn dsg_4_11_a_company_typeface_without_u2212_is_refused() {
    assert_refused(&TestFont::complete().without('\u{2212}').woff2());
}

#[test]
fn dsg_4_11_digits_of_one_advance_without_tnum_are_tabular() {
    let font = TestFont {
        tabular_feature: false,
        ..TestFont::complete()
    };
    assert!(check_typeface_file(&font.woff2()).is_ok());
}

#[test]
fn dsg_4_11_a_typeface_without_n_with_tilde_is_refused() {
    assert_refused(&TestFont::complete().without('ñ').woff2());
}

#[test]
fn dsg_4_11_a_typeface_without_inverted_question_mark_is_refused() {
    assert_refused(&TestFont::complete().without('¿').woff2());
}

#[test]
fn dsg_4_11_every_required_character_is_checked() {
    for character in required_characters() {
        let file = TestFont::complete().without(character).woff2();
        assert!(
            check_typeface_file(&file).is_err(),
            "accepted without {character:?}"
        );
    }
}

#[test]
fn dsg_4_11_a_tnum_feature_is_enough_for_tabular_figures() {
    let mut digit_advances = [1200; 10];
    digit_advances[1] = 700;
    let font = TestFont {
        digit_advances,
        tabular_feature: true,
        ..TestFont::complete()
    };
    assert!(check_typeface_file(&font.woff2()).is_ok());
}

#[test]
fn adm_10_5_a_typeface_without_tabular_figures_is_refused() {
    let mut digit_advances = [1200; 10];
    digit_advances[1] = 700;
    let font = TestFont {
        digit_advances,
        tabular_feature: false,
        ..TestFont::complete()
    };
    assert_refused(&font.woff2());
}

#[test]
fn dsg_4_11_a_typeface_without_a_digit_and_without_tnum_is_refused() {
    assert_refused(&TestFont::complete().without('7').woff2());
    let font = TestFont {
        tabular_feature: true,
        ..TestFont::complete()
    };
    assert!(check_typeface_file(&font.clone().without('7').woff2()).is_ok());
}

#[test]
fn dsg_4_11_hhea_metrics_of_2800_without_bit_7_give_size_adjust_88_50() {
    let font = with_horizontal_header(2800);
    assert_eq!(size_adjust_text(&font).as_deref(), Some("88.50%"));
}

#[test]
fn dsg_4_11_typographic_metrics_of_inter_with_bit_7_give_no_size_adjust() {
    let font = TestFont {
        os2: Os2Table::Present {
            typographic: INTER_METRICS,
            use_typographic: true,
        },
        ..with_horizontal_header(2800)
    };
    assert_eq!(size_adjust_text(&font), None);
}

#[test]
fn dsg_4_11_typographic_metrics_are_read_only_with_bit_7() {
    let typographic = Metrics {
        ascender: 2300,
        descender: -500,
        line_gap: 0,
    };
    let without_bit = TestFont {
        os2: Os2Table::Present {
            typographic,
            use_typographic: false,
        },
        ..TestFont::complete()
    };
    assert_eq!(size_adjust_text(&without_bit), None);
    let with_bit = TestFont {
        os2: Os2Table::Present {
            typographic,
            use_typographic: true,
        },
        ..TestFont::complete()
    };
    assert_eq!(size_adjust_text(&with_bit).as_deref(), Some("88.50%"));
}

#[test]
fn dsg_4_11_without_os2_the_metrics_come_from_hhea() {
    let font = TestFont {
        os2: Os2Table::Absent,
        ..with_horizontal_header(2800)
    };
    assert_eq!(size_adjust_text(&font).as_deref(), Some("88.50%"));
}

#[test]
fn dsg_4_11_a_difference_of_at_most_5_percent_gives_no_size_adjust() {
    assert_eq!(size_adjust_text(&with_horizontal_header(2601)), None);
    assert_eq!(size_adjust_text(&with_horizontal_header(2355)), None);
    assert_eq!(
        size_adjust_text(&with_horizontal_header(2603)).as_deref(),
        Some("95.20%")
    );
    assert_eq!(
        size_adjust_text(&with_horizontal_header(2353)).as_deref(),
        Some("105.31%")
    );
}

#[test]
fn dsg_4_11_size_adjust_is_rounded_half_to_even() {
    assert_eq!(
        size_adjust_text(&with_horizontal_header(3776)).as_deref(),
        Some("65.62%")
    );
    assert_eq!(
        size_adjust_text(&with_horizontal_header(1344)).as_deref(),
        Some("184.38%")
    );
}

#[test]
fn dsg_4_11_the_units_per_em_count() {
    let font = TestFont {
        units_per_em: 1000,
        horizontal_header: Metrics {
            ascender: 900,
            descender: -310,
            line_gap: 0,
        },
        ..TestFont::complete()
    };
    assert_eq!(size_adjust_text(&font), None);
    let font = TestFont {
        units_per_em: 1000,
        horizontal_header: Metrics {
            ascender: 1000,
            descender: -367,
            line_gap: 0,
        },
        ..TestFont::complete()
    };
    assert_eq!(size_adjust_text(&font).as_deref(), Some("88.51%"));
}

#[test]
fn dsg_4_11_the_transformed_hmtx_of_woff2_is_read() {
    let font = TestFont {
        transformed_metrics: true,
        ..TestFont::complete()
    };
    assert!(check_typeface_file(&font.woff2()).is_ok());
    let mut digit_advances = [1200; 10];
    digit_advances[9] = 1100;
    let font = TestFont {
        digit_advances,
        transformed_metrics: true,
        ..TestFont::complete()
    };
    assert_refused(&font.woff2());
}

#[test]
fn adm_10_5_a_file_over_1_mib_is_refused() {
    let mut entries: Vec<Woff2Entry> = TestFont::complete()
        .tables()
        .into_iter()
        .map(|(tag, data)| Woff2Entry {
            tag,
            flags: 63,
            original_length: data.len(),
            stored: data,
        })
        .collect();
    let mut padding_length = 1024 * 1024 - woff2(&entries).len() - 16;
    entries.push(Woff2Entry {
        tag: *b"zPad",
        flags: 63,
        original_length: 0,
        stored: Vec::new(),
    });
    let mut file = loop {
        let padding = vec![0; padding_length];
        *entries.last_mut().unwrap() = Woff2Entry {
            tag: *b"zPad",
            flags: 63,
            original_length: padding.len(),
            stored: padding,
        };
        let file = woff2(&entries);
        if file.len() <= 1024 * 1024 {
            break file;
        }
        padding_length -= file.len() - 1024 * 1024;
    };
    file.resize(1024 * 1024, 0);
    assert_eq!(file.len(), 1024 * 1024);
    assert!(check_typeface_file(&file).is_ok());
    file.push(0);
    assert_refused(&file);
}

#[test]
fn adm_10_5_a_file_that_is_not_woff2_is_refused() {
    assert_refused(b"");
    assert_refused(b"OTTO\x00\x01\x00\x00 not a WOFF2 file");
    let file = TestFont::complete().woff2();
    assert_refused(&file[..file.len() - 4]);
    assert_refused(&file[..40]);
}

#[test]
fn adm_10_5_a_font_collection_is_refused() {
    let mut file = TestFont::complete().woff2();
    file[4..8].copy_from_slice(b"ttcf");
    assert_refused(&file);
}

#[test]
fn adm_10_5_a_table_with_an_unknown_transform_is_refused() {
    let entries: Vec<Woff2Entry> = TestFont::complete()
        .tables()
        .into_iter()
        .map(|(tag, data)| {
            let flags = if &tag == b"cmap" { 1 << 6 } else { 63 };
            Woff2Entry {
                tag,
                flags,
                original_length: data.len(),
                stored: data,
            }
        })
        .collect();
    assert_refused(&woff2(&entries));
}

#[test]
fn adm_10_5_a_transformed_glyph_table_is_skipped() {
    let mut entries: Vec<Woff2Entry> = TestFont::complete()
        .tables()
        .into_iter()
        .map(|(tag, data)| Woff2Entry {
            tag,
            flags: 63,
            original_length: data.len(),
            stored: data,
        })
        .collect();
    entries.insert(
        1,
        Woff2Entry {
            tag: *b"glyf",
            flags: 10,
            original_length: 4000,
            stored: vec![7; 300],
        },
    );
    assert!(check_typeface_file(&woff2(&entries)).is_ok());
}

#[test]
fn adm_10_5_a_stream_declared_over_16_mib_is_refused() {
    let mut entries: Vec<Woff2Entry> = TestFont::complete()
        .tables()
        .into_iter()
        .map(|(tag, data)| Woff2Entry {
            tag,
            flags: 63,
            original_length: data.len(),
            stored: data,
        })
        .collect();
    let null_transform_glyf = 0b1100_1010;
    entries.push(Woff2Entry {
        tag: *b"glyf",
        flags: null_transform_glyf,
        original_length: 16 * 1024 * 1024,
        stored: Vec::new(),
    });
    assert_refused(&woff2(&entries));
}
