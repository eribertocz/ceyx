//! The lines of a failure of an archive (ADM-7.6, ADM-7.11, ADM-7.12).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::backup::ArchiveFailure;

use crate::lines::{Lines, Step};

/// The line `Lines::archive_failure` prints for `object`.
fn line_of(object: Option<&str>) -> String {
    let mut output = Vec::new();
    let failure = ArchiveFailure {
        failure: Failure::new(ErrorCode::STO_ARCHIVE_INVALID),
        object: object.map(str::to_owned),
    };
    Lines::new(&mut output)
        .archive_failure(Step::ArchiveRead, &failure)
        .unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn adm_7_12_a_failure_with_an_entry_name_prints_the_name() {
    assert_eq!(
        line_of(Some("drafts/d_kept/0000000001")),
        "FAIL archive.read CYX_STO_ARCHIVE_INVALID drafts/d_kept/0000000001\n"
    );
    assert_eq!(line_of(None), "FAIL archive.read CYX_STO_ARCHIVE_INVALID\n");
}

#[test]
fn adm_7_6_an_entry_name_that_is_not_an_object_name_is_not_printed() {
    for written in ["caf\u{e9}", "a\nok restore.write", "../outside", "A", ""] {
        assert_eq!(
            line_of(Some(written)),
            "FAIL archive.read CYX_STO_ARCHIVE_INVALID\n",
            "{written:?}"
        );
    }
}
