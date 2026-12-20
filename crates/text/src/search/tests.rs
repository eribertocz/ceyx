use super::{SearchForm, SearchRank};

fn rank(query: &str, candidate: &str) -> Option<SearchRank> {
    SearchForm::of(query).rank(&SearchForm::of(candidate))
}

#[test]
fn cnv_4_1_ano_and_ano_with_tilde_differ() {
    assert_eq!(rank("Año", "Ano"), None);
    assert_eq!(rank("Ano", "Año"), None);
}

#[test]
fn cnv_4_1_capital_n_tilde_matches_small_n_tilde() {
    assert_eq!(rank("AÑO", "año"), Some(SearchRank::ExactWithDiacritics));
}

#[test]
fn cnv_4_1_n_tilde_in_two_code_points_matches_precomposed() {
    assert_eq!(
        rank("an\u{303}o", "año"),
        Some(SearchRank::ExactWithDiacritics)
    );
}

#[test]
fn cnv_4_1_cancion_finds_cancion_with_accent() {
    assert!(SearchForm::of("cancion").matches(&SearchForm::of("Canción")));
}

#[test]
fn cnv_4_1_cancion_with_accent_finds_cancion() {
    assert_eq!(
        rank("Canción", "cancion"),
        Some(SearchRank::WithoutDiacritics)
    );
}

#[test]
fn cnv_4_1_exact_with_diacritics_ranks_first() {
    let query = SearchForm::of("Canción");
    let mut found: Vec<(SearchRank, &str)> = ["cancion", "Canción"]
        .into_iter()
        .filter_map(|name| query.rank(&SearchForm::of(name)).map(|rank| (rank, name)))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            (SearchRank::ExactWithDiacritics, "Canción"),
            (SearchRank::WithoutDiacritics, "cancion"),
        ]
    );
}

#[test]
fn cnv_4_1_sharp_s_matches_double_s_under_default_folding() {
    assert_eq!(
        rank("Straße", "STRASSE"),
        Some(SearchRank::ExactWithDiacritics)
    );
}

#[test]
fn cnv_4_1_compatibility_ligature_matches_its_letters() {
    assert_eq!(
        rank("\u{fb01}le", "FILE"),
        Some(SearchRank::ExactWithDiacritics)
    );
}

#[test]
fn cnv_4_1_fullwidth_letters_match_ascii() {
    assert_eq!(
        rank("\u{ff21}\u{ff22}", "ab"),
        Some(SearchRank::ExactWithDiacritics)
    );
}

#[test]
fn cnv_4_1_case_is_ignored() {
    assert_eq!(
        rank("Sales", "SALES"),
        Some(SearchRank::ExactWithDiacritics)
    );
}

#[test]
fn cnv_4_1_different_words_do_not_match() {
    assert_eq!(rank("Sales", "Costs"), None);
}

#[test]
fn cnv_4_1_form_without_diacritics_keeps_n_tilde() {
    assert_eq!(SearchForm::of("Ñandú").as_str(), "ñandu");
}

#[test]
fn cnv_4_1_form_is_byte_identical_for_one_input() {
    assert_eq!(
        SearchForm::of("Crème Brûlée").as_str().as_bytes(),
        b"creme brulee"
    );
}
