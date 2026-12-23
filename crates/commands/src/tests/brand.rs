//! The step `brand` of `ceyx check` (ADM-2.3, ADM-7.6, ADM-10.2, ADM-10.5).

use std::path::{Path, PathBuf};

use super::brand_files::{logo_png, logo_png_of_height, typeface_woff2};
use super::{
    FOLDER_PASSES, MemorySource, absent_file, check_arguments, file, folder_line, registry_0_2_0,
    run_with, store_folder,
};
use crate::ExitStatus;

/// Writes `bytes` to the file `name` of the folder of these tests, and gives its path.
fn binary_file(name: &str, bytes: &[u8]) -> PathBuf {
    let path = file(name, "");
    std::fs::write(&path, bytes).unwrap();
    path
}

/// The TOML text of the path `path`, as a literal string.
fn literal(path: &Path) -> String {
    format!("'{}'", path.display())
}

/// Runs `ceyx check` on the store folder `name` and the table `brand` of `lines`.
fn check(name: &str, lines: &str) -> (String, ExitStatus) {
    let text = format!("[storage]\n{}\n[brand]\n{lines}", folder_line(name));
    let path = file(&format!("{name}.toml"), &text);
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry_0_2_0(),
        None,
        &MemorySource::default(),
    );
    (outcome.output, outcome.status)
}

/// The line `typeface = [...]` of the files `paths`.
fn typeface_line(paths: &[&Path]) -> String {
    let items: Vec<String> = paths.iter().map(|path| literal(path)).collect();
    format!("typeface = [{}]\n", items.join(", "))
}

#[test]
fn adm_2_3_adm_10_2_adm_10_5_valid_files_pass_brand_after_the_storage_steps() {
    let logo = binary_file("brand-logo.png", &logo_png());
    let regular = binary_file("brand-regular.woff2", &typeface_woff2());
    let bold = binary_file("brand-bold.woff2", &typeface_woff2());
    let lines = format!(
        "logo_light = {}\nlogo_dark = {}\n{}",
        literal(&logo),
        literal(&logo),
        typeface_line(&[&regular, &bold])
    );
    let (output, status) = check("brand-valid", &lines);
    assert_eq!(
        output,
        format!("ok configuration\nok secrets\n{FOLDER_PASSES}ok brand\npassed\n")
    );
    assert_eq!(status, ExitStatus::Passed);
}

#[test]
fn adm_2_3_adm_7_6_test_case_37_a_missing_dark_logo_fails_at_its_key() {
    let logo = binary_file("brand-light.png", &logo_png());
    let missing = absent_file("brand-dark-missing.png");
    let lines = format!(
        "logo_light = {}\nlogo_dark = {}\n",
        literal(&logo),
        literal(&missing)
    );
    let (output, status) = check("brand-dark", &lines);
    assert_eq!(
        output,
        format!(
            "ok configuration\nok secrets\n{FOLDER_PASSES}\
             FAIL brand CYX_ADM_BRAND_LOGO /brand/logo_dark\nfailed\n"
        )
    );
    assert_eq!(status, ExitStatus::Failed);
    assert_eq!(status.code(), 1);
}

#[test]
fn adm_2_3_adm_7_6_test_case_37_an_unreadable_second_typeface_file_fails_at_its_item() {
    let regular = binary_file("brand-first.woff2", &typeface_woff2());
    let unreadable = store_folder("brand-unreadable.woff2");
    let (output, _) = check("brand-typeface", &typeface_line(&[&regular, &unreadable]));
    assert_eq!(
        output,
        format!(
            "ok configuration\nok secrets\n{FOLDER_PASSES}\
             FAIL brand CYX_DSG_TYPEFACE_REFUSED /brand/typeface/1\nfailed\n"
        )
    );
}

#[test]
fn adm_2_3_adm_7_6_every_problem_of_brand_is_printed_in_the_order_of_its_place() {
    let svg = file(
        "brand-logo.svg",
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    );
    let missing = absent_file("brand-missing.woff2");
    let not_a_typeface = binary_file("brand-not-typeface.woff2", &logo_png());
    let lines = format!(
        "logo_light = {}\nlogo_dark = {}\n{}",
        literal(&svg),
        literal(&missing),
        typeface_line(&[&not_a_typeface, &missing, &svg])
    );
    let (output, _) = check("brand-every", &lines);
    assert_eq!(
        output,
        format!(
            "ok configuration\nok secrets\n{FOLDER_PASSES}\
             FAIL brand CYX_ADM_BRAND_LOGO /brand/logo_dark\n\
             FAIL brand CYX_ADM_BRAND_LOGO /brand/logo_light\n\
             FAIL brand CYX_DSG_TYPEFACE_REFUSED /brand/typeface/0\n\
             FAIL brand CYX_DSG_TYPEFACE_REFUSED /brand/typeface/1\n\
             FAIL brand CYX_DSG_TYPEFACE_REFUSED /brand/typeface/2\nfailed\n"
        )
    );
}

#[test]
fn adm_10_2_a_logo_under_64_pixels_high_fails_brand() {
    let short = binary_file("brand-short.png", &logo_png_of_height(63));
    let (output, _) = check(
        "brand-short",
        &format!("logo_light = {}\n", literal(&short)),
    );
    assert!(
        output.ends_with("FAIL brand CYX_ADM_BRAND_LOGO /brand/logo_light\nfailed\n"),
        "{output}"
    );
}

#[test]
fn adm_2_3_adm_7_6_a_brand_without_files_passes_and_no_brand_prints_nothing() {
    let (output, _) = check("brand-name", "name = \"Invented Company\"\n");
    assert!(output.ends_with("ok brand\npassed\n"), "{output}");
    let path = file(
        "brand-none.toml",
        &format!("[storage]\n{}", folder_line("brand-none")),
    );
    let outcome = run_with(
        &check_arguments(&path, &[]),
        &registry_0_2_0(),
        None,
        &MemorySource::default(),
    );
    assert!(!outcome.output.contains("brand"), "{}", outcome.output);
}

#[test]
fn adm_7_6_a_line_of_brand_holds_no_path_of_the_file() {
    let missing = absent_file("brand-secret-name.png");
    let (output, _) = check(
        "brand-path",
        &format!("logo_light = {}\n", literal(&missing)),
    );
    assert!(!output.contains("brand-secret-name"));
}
