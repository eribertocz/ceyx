//! Tests of the error registry and the typed failure (ERR-1, ERR-2, ERR-4, ERR-6, CON-13).

use std::fs;
use std::path::{Path, PathBuf};

use super::{
    ErrorClass, ErrorCode, Failure, FindingCode, FindingSeverity, RetryAfterErrorCode,
    RetryAfterSeconds,
};

/// The start of every row of the registry file.
const ROW_START: &str = concat!("| `", "CYX_");

/// The start of every code.
const CODE_START: &str = concat!("CYX", "_");

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn registry_file_codes() -> Vec<String> {
    let path = repository_root().join("spec/reference/error-codes.md");
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|line| line.starts_with(ROW_START))
        .map(|line| {
            let start = "| `".len();
            let end = line[start..].find('`').unwrap() + start;
            line[start..end].to_owned()
        })
        .collect()
}

fn every_code_text() -> Vec<&'static str> {
    let errors = ErrorCode::ALL.iter().map(|code| code.as_str());
    let waits = RetryAfterErrorCode::ALL.iter().map(|code| code.as_str());
    let findings = FindingCode::ALL.iter().map(|code| code.as_str());
    errors.chain(waits).chain(findings).collect()
}

fn every_message() -> Vec<&'static str> {
    let errors = ErrorCode::ALL.iter().map(|code| code.message());
    let waits = RetryAfterErrorCode::ALL.iter().map(|code| code.message());
    let findings = FindingCode::ALL.iter().map(|code| code.message());
    errors.chain(waits).chain(findings).collect()
}

fn is_token_character(character: u8) -> bool {
    character.is_ascii_uppercase() || character.is_ascii_digit() || character == b'_'
}

/// Every token of `text` matching `CYX_[A-Z0-9_]*[A-Z0-9]`, in order.
fn code_tokens(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut position = 0;
    while let Some(offset) = text[position..].find(CODE_START) {
        let start = position + offset;
        let mut end = start + CODE_START.len();
        while end < bytes.len() && is_token_character(bytes[end]) {
            end += 1;
        }
        while end > start + CODE_START.len() && bytes[end - 1] == b'_' {
            end -= 1;
        }
        if end > start + CODE_START.len() {
            tokens.push(&text[start..end]);
            position = end;
        } else {
            position = start + 1;
        }
    }
    tokens
}

/// The tokens of `text` that are not a code of the registry.
fn undefined_codes(text: &str) -> Vec<&str> {
    let defined = every_code_text();
    code_tokens(text)
        .into_iter()
        .filter(|token| !defined.contains(token))
        .collect()
}

fn source_files(folder: &Path, extensions: &[&str], found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" && name != "node_modules" {
                source_files(&path, extensions, found);
            }
        } else if extensions.iter().any(|extension| name.ends_with(extension)) {
            found.push(path);
        }
    }
}

/// The files the check reads: the code of the server and the browser, and the JSON documents
/// of the contracts and the conformance suite (ERR-1.2).
fn scanned_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    source_files(&root.join("crates"), &[".rs"], &mut files);
    source_files(&root.join("browser/src"), &[".ts", ".svelte"], &mut files);
    source_files(&root.join("contracts"), &[".json"], &mut files);
    source_files(&root.join("conformance"), &[".json"], &mut files);
    files
}

/// Every token of the code base that is not a code of the registry, as `file: token`.
fn undefined_codes_in_code_base() -> Vec<String> {
    let root = repository_root();
    let mut failures = Vec::new();
    for file in scanned_files(&root) {
        let text = fs::read_to_string(&file).unwrap();
        let shown = file.strip_prefix(&root).unwrap_or(&file);
        failures.extend(failures_of(shown, &text));
    }
    failures
}

/// Every token of `text`, the content of the file `shown`, that is not a code of the
/// registry, as `file: token`.
fn failures_of(shown: &Path, text: &str) -> Vec<String> {
    let mut failures = Vec::new();
    for token in undefined_codes(text) {
        failures.push(format!("{}: {token}", shown.display()));
    }
    failures
}

#[test]
fn err_1_2_con_13_1_the_table_has_every_row_of_the_registry_once() {
    let file_codes = registry_file_codes();
    assert_eq!(super::registry::REGISTRY.len(), file_codes.len());
    for code in &file_codes {
        let found = [
            ErrorCode::from_code(code).is_some(),
            RetryAfterErrorCode::from_code(code).is_some(),
            FindingCode::from_code(code).is_some(),
        ];
        assert_eq!(
            found.iter().filter(|is_found| **is_found).count(),
            1,
            "{code}"
        );
    }
    assert_eq!(every_code_text().len(), file_codes.len());
}

#[test]
fn err_1_8_err_1_4_every_message_is_one_fixed_sentence() {
    for message in every_message() {
        assert!(!message.is_empty());
        assert!(message.ends_with('.'), "{message}");
        let forbidden =
            |character: char| "{}<>%$`".contains(character) || character.is_ascii_digit();
        assert!(!message.contains(forbidden), "{message}");
    }
}

#[test]
fn err_2_3_con_13_3_the_classes_their_names_and_statuses() {
    let expected = [
        (ErrorClass::InvalidDocument, "invalid_document", 400),
        (ErrorClass::NotSignedIn, "not_signed_in", 401),
        (ErrorClass::NotAllowed, "not_allowed", 403),
        (ErrorClass::NotFound, "not_found", 404),
        (ErrorClass::Conflict, "conflict", 409),
        (ErrorClass::ModelChanged, "model_changed", 422),
        (ErrorClass::Limit, "limit", 422),
        (ErrorClass::TooManyRequests, "too_many_requests", 429),
        (ErrorClass::Timeout, "timeout", 504),
        (ErrorClass::Cancelled, "cancelled", 409),
        (ErrorClass::Unavailable, "unavailable", 503),
        (ErrorClass::ReceiptInvalid, "receipt_invalid", 502),
        (ErrorClass::NotYetAvailable, "not_yet_available", 501),
        (ErrorClass::Internal, "internal", 500),
    ];
    assert_eq!(ErrorClass::ALL.len(), expected.len());
    for (class, (expected_class, name, status)) in ErrorClass::ALL.iter().zip(expected) {
        assert_eq!(*class, expected_class);
        assert_eq!(class.name(), name);
        assert_eq!(class.http_status(), status);
    }
}

#[test]
fn err_2_2_codes_with_a_wait_are_exactly_the_two_classes() {
    let waiting = [ErrorClass::TooManyRequests, ErrorClass::Unavailable];
    assert!(!RetryAfterErrorCode::ALL.is_empty());
    for code in RetryAfterErrorCode::ALL {
        assert!(waiting.contains(&code.class()), "{}", code.as_str());
    }
    for code in ErrorCode::ALL {
        assert!(!waiting.contains(&code.class()), "{}", code.as_str());
    }
    assert_eq!(RetryAfterSeconds::new(0), None);
    assert_eq!(
        RetryAfterSeconds::new(1).map(RetryAfterSeconds::get),
        Some(1)
    );
    let wait = RetryAfterSeconds::new(30).unwrap();
    let failure = Failure::retry_after(RetryAfterErrorCode::STO_UNAVAILABLE, wait);
    assert_eq!(failure.retry_after_seconds(), Some(wait));
    assert_eq!(failure.class(), ErrorClass::Unavailable);
}

#[test]
fn con_13_7_err_4_3_an_unexpected_failure_is_internal() {
    let failure = Failure::internal();
    assert_eq!(failure.code_text(), concat!("CYX", "_INTERNAL"));
    assert_eq!(failure.class(), ErrorClass::Internal);
    assert_eq!(failure.class().http_status(), 500);
    assert_eq!(failure.message(), "Something failed.");
    assert_eq!(failure.retry_after_seconds(), None);
}

#[test]
fn err_4_3_err_4_2_only_the_two_general_codes_lack_an_area() {
    let general = ErrorCode::from_code(concat!("CYX", "_NOT_YET_AVAILABLE")).unwrap();
    assert_eq!(general.class(), ErrorClass::NotYetAvailable);
    let areas = [
        "CON", "EDIT", "CHECK", "VIEW", "ACT", "EVENT", "LIB", "LINK", "PERSON", "HOST", "HTTP",
        "SIGN", "STO", "CHT", "PVT", "MAP", "RCT", "EXP", "ADM", "CHG",
    ];
    let general_codes = [
        concat!("CYX", "_INTERNAL"),
        concat!("CYX", "_NOT_YET_AVAILABLE"),
    ];
    let rules_of = |code: &str| -> &'static [&'static str] {
        let from_error = ErrorCode::from_code(code).map(ErrorCode::rules);
        let from_wait = RetryAfterErrorCode::from_code(code).map(RetryAfterErrorCode::rules);
        let from_finding = FindingCode::from_code(code).map(FindingCode::rules);
        from_error.or(from_wait).or(from_finding).unwrap()
    };
    for code in every_code_text() {
        if general_codes.contains(&code) {
            continue;
        }
        let rest = &code[CODE_START.len()..];
        let (area, name) = rest.split_once('_').unwrap();
        assert!(!area.is_empty() && !name.is_empty(), "{code}");
        let is_rule_prefix = rules_of(code)
            .iter()
            .any(|rule| rule.split('-').next() == Some(area));
        assert!(areas.contains(&area) || is_rule_prefix, "{code}");
    }
}

#[test]
fn err_1_1_err_4_1_con_13_1_nothing_outside_the_registry_in_the_code_base() {
    let failures = undefined_codes_in_code_base();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn err_1_2_the_check_reads_the_json_of_contracts_and_conformance() {
    let root = repository_root();
    let files = scanned_files(&root);
    let is_json_under = |folder: &str| {
        files.iter().any(|file| {
            file.starts_with(root.join(folder))
                && file
                    .extension()
                    .is_some_and(|extension| extension == "json")
        })
    };
    assert!(is_json_under("contracts"));
    assert!(is_json_under("conformance"));
}

#[test]
fn err_4_2_err_4_1_the_check_finds_codes_outside_the_registry() {
    let unknown_area = format!("let code = \"{}\";", concat!("CYX_", "FOO_BAR"));
    assert_eq!(undefined_codes(&unknown_area), [concat!("CYX_", "FOO_BAR")]);
    let shown = failures_of(Path::new("crates/a.rs"), &unknown_area);
    assert_eq!(shown, [concat!("crates/a.rs: CYX_", "FOO_BAR")]);
    let undefined = format!("return {};", concat!("CYX_", "STO_NOT_A_CODE"));
    assert_eq!(
        undefined_codes(&undefined),
        [concat!("CYX_", "STO_NOT_A_CODE")]
    );
    let defined = format!("`{}`", concat!("CYX_", "STO_UNAVAILABLE"));
    assert!(undefined_codes(&defined).is_empty());
    let trailing = format!("{}_ and {}", CODE_START, concat!("CYX_", "STO__"));
    assert_eq!(code_tokens(&trailing), [concat!("CYX_", "STO")]);
}

#[test]
fn err_1_4_display_is_the_code_and_the_message_only() {
    let failure = Failure::new(ErrorCode::CON_NOT_JSON);
    assert_eq!(
        failure.to_string(),
        concat!("CYX", "_CON_NOT_JSON: The document is not valid JSON.")
    );
}

#[test]
fn err_1_2_a_finding_code_has_the_severity_of_its_class_cell() {
    let path = repository_root().join("spec/reference/error-codes.md");
    let text = fs::read_to_string(path).unwrap();
    assert!(!FindingCode::ALL.is_empty());
    for code in FindingCode::ALL {
        let cell = match code.severity() {
            FindingSeverity::Blocks => "finding: blocks",
            FindingSeverity::Warning => "finding: warning",
            FindingSeverity::Advice => "finding: advice",
        };
        let row = format!("| `{}` | {cell} |", code.as_str());
        assert!(text.contains(&row), "{row}");
    }
}

#[test]
fn con_13_9_a_wait_worked_out_by_the_server_is_at_least_one_second() {
    assert_eq!(RetryAfterSeconds::at_least_one(0).get(), 1);
    assert_eq!(RetryAfterSeconds::at_least_one(1).get(), 1);
    assert_eq!(RetryAfterSeconds::at_least_one(u32::MAX).get(), u32::MAX);
}
