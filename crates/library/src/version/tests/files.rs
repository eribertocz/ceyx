//! The definition as a file (EXP-7.1, EXP-7.7, EXP-7.11, CON-15.4, CON-15.16; cases 12 and 40 of
//! export and 30a of activity).

use ceyx_archive::{Entry, ImportLimits, read_import};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome, Identity};

use super::super::{DefinitionFile, DownloadRequest, download_definition};
use super::{
    Around, author, catalog, draft_of, import, imported, publish, records, redraft, stored,
};
use crate::entry::EntryChange;
use crate::entry::tests::{act as entry_act, folder};
use crate::folder::tests::{Someone, World, code};

/// The file of the version `version` of `entry`, or of its draft, for `who` with `around`.
pub(super) async fn download(
    world: &World,
    (who, around): (&Someone, &Around),
    entry: &ceyx_contracts::document::Identifier,
    version: Option<Identity>,
) -> Result<DefinitionFile, Failure> {
    let request = DownloadRequest {
        entry: entry.clone(),
        on: stored(world, entry).await.1,
        version,
    };
    download_definition(world.acts(), &who.requester(), &request, around.ports()).await
}

/// The members of the file `bytes`, read as an import reads them.
pub(super) fn members(bytes: &[u8]) -> Vec<Entry> {
    let limits = ImportLimits {
        expanded: 24_000_000,
        members: 2_000,
    };
    read_import(bytes, limits).unwrap()
}

/// The code of the failure of `file`.
fn refused(file: Result<DefinitionFile, Failure>) -> &'static str {
    code(file.map(|file| file.name))
}

#[tokio::test]
async fn exp_7_1_exp_7_11_case_40_the_same_person_gets_the_same_bytes_and_an_equal_dashboard_back()
{
    let world = World::new().await;
    let (sales, entry) = imported(&world).await;
    let around = Around::default();
    let who = author();
    let first = download(&world, (&who, &around), &entry, None)
        .await
        .unwrap();
    let again = download(&world, (&who, &around), &entry, None)
        .await
        .unwrap();
    assert_eq!(first.name, "Sales 2026.zip");
    assert!(first == again, "the same bytes twice");
    let held = members(&first.bytes);
    let names: Vec<&str> = held.iter().map(|member| member.name.as_str()).collect();
    assert_eq!(names, ["dashboard.json"]);
    let digest =
        ceyx_contracts::document::DocumentIdentity::of(&held[0].bytes, &ceyx_crypto::sha256);
    assert_eq!(
        digest.as_str(),
        draft_of(&world, &entry).await.as_str(),
        "canonical"
    );
    let back = import(&world, &first.bytes, &sales).await;
    assert_ne!(back.id, entry);
    let copy = download(&world, (&who, &around), &back.id, None)
        .await
        .unwrap();
    assert_eq!(copy.name, "Sales 2026 _2_.zip");
    let copy = String::from_utf8(members(&copy.bytes).remove(0).bytes).unwrap();
    let whole = copy.replace(back.id.as_str(), entry.as_str());
    assert_eq!(
        whole.as_bytes(),
        held[0].bytes,
        "equal but for its identifiers"
    );
}

#[tokio::test]
async fn exp_7_11_con_1_25_case_40_the_file_names_nothing_that_the_catalog_of_the_person_lacks() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let who = author();
    for (held, hidden) in [
        (Some(catalog(&["STORE.REGION"])), vec!["SALES"]),
        (Some(catalog(&["SALES"])), vec!["STORE.REGION"]),
        (None, super::EVERY.to_vec()),
    ] {
        let around = Around {
            catalog: Ok(held),
            ..Around::default()
        };
        let file = download(&world, (&who, &around), &entry, None)
            .await
            .unwrap();
        let text = String::from_utf8(members(&file.bytes).remove(0).bytes).unwrap();
        assert!(text.contains("\"title\":\"Sales by region\""), "{text}");
        assert!(
            !text.contains("\"data\""),
            "the panel comes without its data: {text}"
        );
        for name in hidden {
            let name = name.as_bytes();
            assert!(!file.bytes.windows(name.len()).any(|bytes| bytes == name));
        }
    }
}

#[tokio::test]
async fn con_15_4_con_15_16_case_30a_a_download_is_one_record_done_with_the_version() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let first = publish(&world, &entry, "")
        .await
        .published
        .unwrap()
        .identity;
    let second = redraft(&world, &entry, "Sales 2027").await;
    let around = Around::default();
    let who = author();
    let before = stored(&world, &entry).await;
    let asked = [Some(first.clone()), None];
    for version in asked {
        let file = download(&world, (&who, &around), &entry, version).await;
        assert_eq!(
            file.unwrap().name,
            "Sales 2026.zip",
            "the name of the entry"
        );
        world.clock.advance(std::time::Duration::from_secs(1));
    }
    assert_eq!(
        stored(&world, &entry).await,
        before,
        "the entry does not change"
    );
    let records = records(&world, ActivityRecordAct::DownloadDefinition).await;
    for (record, version) in records.iter().zip([&second, &first]) {
        assert_eq!(record.outcome, ActivityRecordOutcome::Done);
        assert_eq!(
            record.object.as_ref().unwrap().version.as_ref(),
            Some(version)
        );
        assert!(record.before.is_none() && record.after.is_none());
    }
    assert_eq!(records.len(), 2);
}

#[tokio::test]
async fn con_16_12_con_62_7_what_refuses_a_download() {
    let world = World::new().await;
    let (_, entry) = imported(&world).await;
    let around = Around::default();
    let reader = Someone::reader("rui", &["bi-readers"]);
    let of = |who| (who, &around);
    let refusal = refused(download(&world, of(&reader), &entry, None).await);
    assert_eq!(refusal, "CYX_LIB_NOT_ALLOWED");
    let stranger = Someone::author("eva", &["finance"]);
    let refusal = refused(download(&world, of(&stranger), &entry, None).await);
    assert_eq!(refusal, "CYX_LIB_NOT_FOUND");
    let admin = Someone::administrator();
    let nowhere = Identity::parse(&format!("sha256:{}", "ab".repeat(32))).unwrap();
    let refusal = refused(download(&world, of(&admin), &entry, Some(nowhere)).await);
    assert_eq!(refusal, "CYX_LIB_NOT_FOUND");
    let request = DownloadRequest {
        entry: entry.clone(),
        on: draft_of(&world, &entry).await,
        version: None,
    };
    let requester = admin.requester();
    let old = download_definition(world.acts(), &requester, &request, around.ports()).await;
    assert_eq!(refused(old), "CYX_LIB_STATE_CHANGED");
    entry_act(&world, &admin, &entry, EntryChange::Delete)
        .await
        .unwrap();
    let refusal = refused(download(&world, of(&admin), &entry, None).await);
    assert_eq!(refusal, "CYX_LIB_WRONG_STATE");
    assert_eq!(
        records(&world, ActivityRecordAct::DownloadDefinition).await,
        []
    );
    let missing = crate::entry::tests::id("e_nothing");
    let request = DownloadRequest {
        entry: missing,
        ..request
    };
    let none = download_definition(world.acts(), &requester, &request, around.ports()).await;
    assert_eq!(refused(none), "CYX_LIB_NOT_FOUND");
    folder(&world, "Other", &[]).await;
}
