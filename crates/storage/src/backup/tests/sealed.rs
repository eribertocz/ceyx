//! Sealed sequences left out of an archive (STO-11.4, STO-11.16, STO-11.18; storage-upkeep test
//! case 35).

use ceyx_archive::Entry;

use super::super::{backup_store, verify_archive};
use super::{TestFolder, code_and_object, entries_of, full_store, write_entries};

/// The first step of the session of test case 35.
const SESSION_STEP: &str = "sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/000000000/000000000001";

/// The first step of an attempt.
const ATTEMPT_STEP: &str = "sign_in_attempts/8f95ce9d8a8c85faab7b75ea5055c33f356652616943c3073162a6036c2615f1/000000000/000000000001";

/// The first step of a renewal claim.
const CLAIM_STEP: &str = "renewal_claims/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/1/000000000/000000000001";

#[tokio::test]
async fn sto_11_4_sto_11_16_test_case_35_a_backup_holds_no_sealed_step() {
    let (store, kept) = full_store().await;
    for name in [SESSION_STEP, ATTEMPT_STEP, CLAIM_STEP] {
        store.put(name, vec![0x5a; 64]);
    }
    let folder = TestFolder::new("sealed");
    let path = folder.path("a.zip");
    backup_store(&store, &path).await.unwrap();
    let names: Vec<String> = entries_of(&path)
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    assert_eq!(names, kept);
}

#[tokio::test]
async fn sto_11_18_test_case_35_an_archive_with_a_sealed_step_is_invalid() {
    let folder = TestFolder::new("sealed-entry");
    let path = folder.path("a.zip");
    for name in [SESSION_STEP, ATTEMPT_STEP, CLAIM_STEP] {
        let entry = Entry {
            name: name.to_owned(),
            bytes: vec![0x5a; 64],
        };
        write_entries(&path, &[entry]);
        let failure = verify_archive(&path).await.unwrap_err();
        assert_eq!(
            code_and_object(&failure),
            ("CYX_STO_ARCHIVE_INVALID", Some(name))
        );
    }
}
