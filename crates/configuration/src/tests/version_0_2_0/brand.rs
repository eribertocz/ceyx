//! The brand color: checked when the configuration is read, by the tests of DSG-2.5, and its
//! scale derived in OKLCH (ADM-2.5, ADM-10.4, DSG-2.2, DSG-2.5).

use super::{file, read_0_2_0};
use crate::brand::{BrandColor, brand_scale, check_brand_color};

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
