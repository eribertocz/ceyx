//! The brand color: checked when the configuration is read, by the tests of DSG-2.5, and its
//! scale derived in OKLCH (ADM-2.5, ADM-10.4, DSG-2.2, DSG-2.5, DSG-12.1).

use super::{file, read_0_2_0};
use crate::brand::{BrandColor, BrandTest, Deep, Pair, Theme, brand_scale, check_brand_color};

/// The color `text`, written `#rrggbb`.
fn color(text: &str) -> BrandColor {
    BrandColor::parse(text).unwrap()
}

/// The nine steps of the scale of `text`, each written `#rrggbb`.
fn scale_of(text: &str) -> Vec<String> {
    brand_scale(color(text))
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The steps written as one text, separated by spaces.
fn steps(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_owned).collect()
}

/// The test that failed and the nearest color of the refusal of `text`.
fn refusal_of(text: &str) -> (String, Option<String>) {
    let refusal = check_brand_color(color(text)).unwrap_err();
    (
        refusal.test().to_string(),
        refusal.nearest().map(|nearest| nearest.to_string()),
    )
}

/// The finding of the minimal file of 0.2.0 whose brand color is `text`, as (code, place,
/// test, accepted); `None` when the file is valid.
fn read_brand(text: &str) -> Option<(String, String, Option<String>, Vec<String>)> {
    let line = format!("color = \"{text}\"");
    let refusal = read_0_2_0(&file(&[("brand", &line)])).err()?;
    let [finding] = refusal.findings() else {
        panic!("one finding, not {:?}", refusal.findings());
    };
    Some((
        finding.code().as_str().to_owned(),
        finding.place().to_owned(),
        finding.test().map(str::to_owned),
        finding.accepted().to_vec(),
    ))
}

#[test]
fn dsg_2_5_test_case_7_two_brands_are_accepted_with_their_scales() {
    assert_eq!(
        scale_of("#7c3aed"),
        steps("#f0eefe #e1dbfe #c7bafd #a991f9 #8e67f0 #723dd6 #562da3 #432480 #331d62")
    );
    assert_eq!(
        scale_of("#0e7490"),
        steps("#eaf2f5 #d2e3ea #aacbd8 #78aec2 #4592ac #0a738f #08566c #094354 #0a3441")
    );
    for accepted in ["#7c3aed", "#0e7490"] {
        assert_eq!(check_brand_color(color(accepted)), Ok(()), "{accepted}");
    }
}

#[test]
fn dsg_2_5_test_case_8_a_refusal_names_the_first_test_and_the_nearest_color() {
    assert_eq!(
        refusal_of("#c62828"),
        ("hue negative".to_owned(), Some("#b82b82".to_owned()))
    );
    assert_eq!(
        refusal_of("#0f766e"),
        (
            "distance light normal positive".to_owned(),
            Some("#05747c".to_owned())
        )
    );
    assert_eq!(refusal_of("#808080"), ("chroma".to_owned(), None));
}

#[test]
fn dsg_2_5_the_scale_has_the_same_bytes_every_time() {
    assert_eq!(scale_of("#0f766e"), scale_of("#0f766e"));
    assert_eq!(scale_of("#c62828"), scale_of("#c62828"));
}

#[test]
fn dsg_2_5_a_hue_at_30_degrees_or_less_is_within() {
    let hue = |text: &str| refusal_of(text).0;
    assert_eq!(hue("#c62828"), "hue negative");
    assert_eq!(hue("#0b7a3b"), "hue positive");
    assert_eq!(hue("#f47230"), "hue negative");
}

#[test]
fn adm_2_5_adm_10_4_test_case_13_a_brand_color_that_fails_is_one_finding_at_brand_color() {
    assert_eq!(
        read_brand("#c62828"),
        Some((
            "CYX_DSG_BRAND_REFUSED".to_owned(),
            "/brand/color".to_owned(),
            Some("hue negative".to_owned()),
            vec!["#b82b82".to_owned()],
        ))
    );
    assert_eq!(
        read_brand("#808080"),
        Some((
            "CYX_DSG_BRAND_REFUSED".to_owned(),
            "/brand/color".to_owned(),
            Some("chroma".to_owned()),
            Vec::new(),
        ))
    );
}

#[test]
fn adm_10_4_dsg_2_2_a_brand_color_that_passes_is_read() {
    assert_eq!(read_brand("#7c3aed"), None);
    assert_eq!(read_brand("#0e7490"), None);
    let line = "color = \"#7C3AED\"";
    let refusal = read_0_2_0(&file(&[("brand", line)])).unwrap_err();
    let [finding] = refusal.findings() else {
        panic!("one finding");
    };
    assert_eq!(finding.code().as_str(), "CYX_ADM_CONFIG_INVALID");
    assert_eq!(finding.test(), None);
}

/// The relative luminance of a color, as WCAG 2.2 defines it.
fn luminance(text: &str) -> f64 {
    let channel = |start: usize| {
        let byte = u8::from_str_radix(&text[start..start + 2], 16).unwrap();
        let value = f64::from(byte) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

/// The contrast of the colors `first` and `second`.
fn contrast(first: &str, second: &str) -> f64 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

/// The colors `text` and `behind` of a pair of the left bar or of the hero, each a step of the
/// brand scale (`brand 9`) or a color, with the least contrast of its theme (DSG-12.1).
const DEEP_PAIRS: [(&str, &str, f64); 14] = [
    ("brand 2", "brand 9", 4.5),
    ("brand 2", "brand 8", 4.5),
    ("#ffffff", "brand 7", 4.5),
    ("#ffffff", "brand 9", 4.5),
    ("#ffffff", "brand 6", 4.5),
    ("#c9ced6", "#16191d", 4.5),
    ("#c9ced6", "brand 9", 4.5),
    ("#ffffff", "#16191d", 4.5),
    ("#0e1116", "#ffffff", 7.0),
    ("#0e1116", "brand 1", 7.0),
    ("#ffffff", "#0e1116", 7.0),
    ("#ffffff", "brand 9", 7.0),
    ("brand 6", "brand 1", 3.0),
    ("brand 4", "brand 9", 3.0),
];

#[test]
fn dsg_12_1_test_case_24_the_bar_and_the_hero_pass_with_a_brand_of_four_hues() {
    for brand in ["#7c3aed", "#0e7490", "#1463c9", "#a21caf"] {
        assert_eq!(check_brand_color(color(brand)), Ok(()), "{brand}");
        let scale = scale_of(brand);
        let value = |name: &str| {
            name.strip_prefix("brand ").map_or_else(
                || name.to_owned(),
                |step| scale[step.parse::<usize>().unwrap() - 1].clone(),
            )
        };
        for (text, behind, least) in DEEP_PAIRS {
            let measured = contrast(&value(text), &value(behind));
            assert!(
                measured >= least,
                "{brand}: {text} on {behind}: {measured:.2}"
            );
        }
    }
}

#[test]
fn dsg_12_1_dsg_2_5_a_refusal_names_a_pair_of_the_bar_as_any_other() {
    let test = |pair| {
        BrandTest::Contrast {
            theme: Theme::Dark,
            pair,
        }
        .to_string()
    };
    let names = [
        (
            Deep::BarText,
            Deep::BarSurface,
            "contrast dark bar-text on bar-surface",
        ),
        (
            Deep::BarText,
            Deep::BarGlow,
            "contrast dark bar-text on bar-glow",
        ),
        (
            Deep::BarSelectedText,
            Deep::BarSelectedSurface,
            "contrast dark bar-selected-text on bar-selected-surface",
        ),
        (
            Deep::HeroText,
            Deep::HeroSurface,
            "contrast dark hero-text on hero-surface",
        ),
        (
            Deep::HeroText,
            Deep::HeroGlow,
            "contrast dark hero-text on hero-glow",
        ),
    ];
    for (text, behind, name) in names {
        assert_eq!(test(Pair::OnDeep { text, behind }), name);
    }
    assert_eq!(
        test(Pair::ActionOnSelection),
        "contrast dark action on selection"
    );
}
