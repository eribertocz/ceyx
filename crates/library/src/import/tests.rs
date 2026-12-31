//! The tests of `import` (EXP-7.2 to EXP-7.10, CON-1.7, CON-1.14, CON-16.13; test cases 30, 31,
//! 33, 35, 36, 38 and 39 of export and 6 of library-and-access).

use std::io::Cursor;

use ceyx_archive::{Entry, write_archive};
use ceyx_roles::Level;

use super::{ImportFailure, ImportRequest, ImportSlots, run_import};
use crate::entry::read_entry;
use crate::entry::tests::{NoUses, folder};
use crate::folder::tests::{Someone, World};

/// The example dashboard of two tabs that links the library panel `p_margin`.
const LINKED: &str =
    include_str!("../../../../contracts/examples/ceyx.dashboard/sales_overview.json");

/// The example dashboard of one tab and no link.
const PLAIN: &str =
    include_str!("../../../../contracts/examples/ceyx.dashboard/sales_2026_shortened.json");

/// The example of a library panel.
const PANEL: &str =
    include_str!("../../../../contracts/examples/ceyx.panel/kpi_with_comparisons.json");

/// A file of `members`, in the order of their names.
fn file(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut entries: Vec<Entry> = members
        .iter()
        .map(|(name, bytes)| Entry {
            name: (*name).to_owned(),
            bytes: bytes.to_vec(),
        })
        .collect();
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    write_archive(Cursor::new(Vec::new()), &entries)
        .unwrap()
        .into_inner()
}

/// Imports `bytes` into `into` as `who`.
async fn import(
    world: &World,
    who: &Someone,
    bytes: &[u8],
    into: Option<&ceyx_contracts::document::Identifier>,
) -> Result<ceyx_contracts::generated::EntryDocument, ImportFailure> {
    let slots = ImportSlots::new(2);
    let request = ImportRequest {
        file: bytes,
        folder: into,
    };
    run_import(world.acts(), &who.requester(), &slots, request, &NoUses).await
}

/// The code of a refused import.
fn code(result: Result<ceyx_contracts::generated::EntryDocument, ImportFailure>) -> &'static str {
    result.unwrap_err().failure.code_text()
}

#[tokio::test]
async fn exp_7_2_exp_7_9_case_38_the_same_file_twice_into_a_folder_and_into_the_personal_folder() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", Level::Edit)]).await;
    let author = Someone::author("ana", &["sales"]);
    let bytes = file(&[("dashboard.json", PLAIN.as_bytes())]);
    let first = import(&world, &author, &bytes, Some(&sales)).await.unwrap();
    let second = import(&world, &author, &bytes, Some(&sales)).await.unwrap();
    assert_eq!(
        (first.name.as_str(), second.name.as_str()),
        ("Sales 2026", "Sales 2026 (2)")
    );
    assert_ne!(first.id, second.id);
    assert_eq!(first.folder, Some(sales));
    let own = crate::folder::personal_folder_id(&author.owner()).unwrap();
    let personal = import(&world, &author, &bytes, None).await.unwrap();
    assert_eq!(
        (personal.folder, personal.name.as_str()),
        (Some(own), "Sales 2026")
    );
    let viewed = folder(&world, "Board", &[("sales", Level::View)]).await;
    assert_eq!(
        code(import(&world, &author, &bytes, Some(&viewed)).await),
        "CYX_LIB_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn exp_7_3_con_16_13_con_48_4_case_6_the_draft_is_the_dashboard_with_a_new_id() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let bytes = file(&[("dashboard.json", PLAIN.as_bytes())]);
    let created = import(&world, &admin, &bytes, None).await.unwrap();
    let id = created.id.as_str();
    assert!(id.starts_with("e_") && id.len() == 34, "{id}");
    assert!(
        id[2..]
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    let stored = read_entry(world.store, &created.id).await.unwrap().unwrap();
    assert_eq!(stored.state.kind.as_str(), "dashboard");
    assert_eq!(world.steps(&format!("entries/{}", created.id.as_str())), 1);
    let first = format!("sha256:{}", stored.state.first_version.sha256);
    assert_eq!(created.draft.unwrap().identity.as_str(), first);
    let tabs = stored.state.search.unwrap().texts.unwrap();
    assert_eq!(
        tabs,
        ["Summary", "Sales by region"],
        "the tab names, then the panel titles"
    );
}

#[tokio::test]
async fn exp_7_7_case_35_a_linked_panel_becomes_a_copy_and_other_members_are_not_read() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let bytes = file(&[
        ("dashboard.json", LINKED.as_bytes()),
        ("panels/p_margin.json", PANEL.as_bytes()),
        ("notes.txt", b"<script>not read</script>"),
    ]);
    let created = import(&world, &admin, &bytes, None).await.unwrap();
    let stored = read_entry(world.store, &created.id).await.unwrap().unwrap();
    assert!(stored.state.uses.is_none());
    let texts = stored.state.search.unwrap().texts.unwrap();
    assert!(texts.contains(&"Margin".to_owned()));
}

#[tokio::test]
async fn exp_7_7_exp_7_10_con_1_14_case_36_case_39_a_file_whose_documents_do_not_hold_is_refused() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let steps = world.steps("");
    let without = file(&[("notes.txt", b"hello")]);
    assert_eq!(
        code(import(&world, &admin, &without, None).await),
        "CYX_EXP_IMPORT_INVALID"
    );
    let missing = file(&[("dashboard.json", LINKED.as_bytes())]);
    let refused = import(&world, &admin, &missing, None).await.unwrap_err();
    assert_eq!(refused.failure.code_text(), "CYX_EXP_IMPORT_INVALID");
    assert_eq!(
        refused.pointer.unwrap().as_str(),
        "/dashboard.json/panels/4/library"
    );
    let unnamed = PANEL.replacen("\"type\"", "\"name\": \"\", \"type\"", 1);
    let bad_panel = file(&[
        ("dashboard.json", LINKED.as_bytes()),
        ("panels/p_margin.json", unnamed.as_bytes()),
    ]);
    let refused = import(&world, &admin, &bad_panel, None).await.unwrap_err();
    assert!(
        refused
            .pointer
            .unwrap()
            .as_str()
            .starts_with("/panels~1p_margin.json/")
    );
    assert_eq!(world.steps(""), steps, "nothing written");
}

#[tokio::test]
async fn exp_7_4_case_31_a_file_over_its_limits_or_against_the_archive_writes_nothing() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let steps = world.steps("");
    assert_eq!(
        code(import(&world, &admin, b"not a zip", None).await),
        "CYX_EXP_IMPORT_INVALID"
    );
    let nested = file(&[("dashboard.json", PLAIN.as_bytes())]);
    let outer = file(&[("dashboard.json", PLAIN.as_bytes()), ("images/x", &nested)]);
    assert_eq!(
        code(import(&world, &admin, &outer, None).await),
        "CYX_EXP_IMPORT_INVALID"
    );
    let large = vec![b' '; 24_000_001];
    let over = file(&[("dashboard.json", PLAIN.as_bytes()), ("notes.txt", &large)]);
    assert_eq!(
        code(import(&world, &admin, &over, None).await),
        "CYX_EXP_IMPORT_TOO_LARGE"
    );
    assert_eq!(world.steps(""), steps);
}

#[tokio::test]
async fn exp_7_5_case_33_two_imports_of_one_person_at_once() {
    let slots = ImportSlots::new(2);
    let ana = Someone::author("ana", &["sales"]);
    let eva = Someone::author("eva", &["sales"]);
    let rui = Someone::author("rui", &["sales"]);
    let first = slots.take(&ana.person).unwrap();
    assert_eq!(
        slots.take(&ana.person).unwrap_err().code_text(),
        "CYX_EXP_IMPORT_BUSY"
    );
    let second = slots.take(&eva.person).unwrap();
    assert_eq!(
        slots.take(&rui.person).unwrap_err().code_text(),
        "CYX_EXP_IMPORT_BUSY"
    );
    drop(first);
    drop(second);
    assert!(slots.take(&ana.person).is_ok());
}

#[tokio::test]
async fn con_1_7_pri_16_the_texts_of_a_file_stay_text() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let marked = PLAIN.replacen("\"Sales 2026\"", "\"<b onclick=x>Sales</b>\"", 1);
    let bytes = file(&[("dashboard.json", marked.as_bytes())]);
    let created = import(&world, &admin, &bytes, None).await.unwrap();
    assert_eq!(created.name, "<b onclick=x>Sales</b>");
}

/// A PNG of one pixel.
const PIXEL: [u8; 69] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xe0, 0x09, 0x58, 0x00,
    0x00, 0x01, 0x68, 0x00, 0xfd, 0x89, 0x10, 0x83, 0xa9, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

/// The plain example with one image named `logo`, of a hash that is not of its bytes.
fn with_image() -> String {
    let image = format!(
        "\"images\": [{{\"id\": \"logo\", \"hash\": \"sha256:{}\", \"media_type\": \"image/webp\", \"width\": 9, \"height\": 9}}], \"name\"",
        "0".repeat(64)
    );
    PLAIN.replacen("\"name\"", &image, 1)
}

#[tokio::test]
async fn exp_7_4_case_35_an_image_is_decoded_and_stored_again_under_its_new_hash() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let dashboard = with_image();
    let bytes = file(&[
        ("dashboard.json", dashboard.as_bytes()),
        ("images/logo", &PIXEL),
    ]);
    let created = import(&world, &admin, &bytes, None).await.unwrap();
    let stored = read_entry(world.store, &created.id).await.unwrap().unwrap();
    let first = &stored.state.first_version;
    let digest: Vec<u8> = (0..32)
        .map(|at| u8::from_str_radix(&first.sha256[at * 2..at * 2 + 2], 16).unwrap())
        .collect();
    let name = ceyx_storage::sequence::ContentName::new(digest.try_into().unwrap(), 0).unwrap();
    let ceyx_storage::store::ReadOutcome::Found(version) =
        ceyx_storage::sequence::read_content(world.store, &name, 2_000_000)
            .await
            .unwrap()
    else {
        panic!("the first version is stored");
    };
    let text = String::from_utf8(version).unwrap();
    assert!(text.contains("\"media_type\":\"image/png\""));
    assert!(text.contains("\"width\":1"));
    assert!(!text.contains(&"0".repeat(64)));
    assert!(text.contains(created.id.as_str()));
}

#[tokio::test]
async fn exp_7_10_an_image_named_and_missing_from_the_file_is_refused_at_its_place() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let dashboard = with_image();
    let bytes = file(&[("dashboard.json", dashboard.as_bytes())]);
    let refused = import(&world, &admin, &bytes, None).await.unwrap_err();
    assert_eq!(
        refused.pointer.unwrap().as_str(),
        "/dashboard.json/images/0/id"
    );
    let not_image = file(&[
        ("dashboard.json", dashboard.as_bytes()),
        ("images/logo", b"<svg/>"),
    ]);
    let refused = import(&world, &admin, &not_image, None).await.unwrap_err();
    assert_eq!(refused.failure.code_text(), "CYX_EXP_IMPORT_INVALID");
}

#[tokio::test]
async fn exp_7_10_a_placement_or_an_image_panel_that_names_nothing_is_refused_at_its_place() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let unplaced = PLAIN.replacen("\"panel\": \"p_region\"", "\"panel\": \"p_none\"", 1);
    let bytes = file(&[("dashboard.json", unplaced.as_bytes())]);
    let refused = import(&world, &admin, &bytes, None).await.unwrap_err();
    assert_eq!(
        refused.pointer.unwrap().as_str(),
        "/dashboard.json/tabs/0/placements/0/panel"
    );
    let image = "\"panels\": [{\"contract\": \"ceyx.panel\", \"contract_version\": \"1.0.0\", \
                 \"id\": \"p_logo\", \"type\": \"image\", \"image\": \"logo\", \
                 \"decorative\": true}, ";
    let unnamed = PLAIN.replacen("\"panels\": [", image, 1);
    let bytes = file(&[("dashboard.json", unnamed.as_bytes())]);
    let refused = import(&world, &admin, &bytes, None).await.unwrap_err();
    assert_eq!(
        refused.pointer.unwrap().as_str(),
        "/dashboard.json/panels/0/image"
    );
}

#[tokio::test]
async fn con_2_25_exp_7_9_a_pattern_is_imported_as_a_pattern_and_only_where_one_may_create() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let sales = folder(&world, "Sales", &[]).await;
    let pattern = PLAIN.replacen("\"name\"", "\"kind\": \"pattern\", \"name\"", 1);
    let bytes = file(&[("dashboard.json", pattern.as_bytes())]);
    let created = import(&world, &admin, &bytes, Some(&sales)).await.unwrap();
    assert_eq!(created.kind, ceyx_contracts::generated::EntryKind::Pattern);
    let plain = file(&[("dashboard.json", PLAIN.as_bytes())]);
    let absent = ceyx_contracts::document::Identifier::parse("f_nothing").unwrap();
    assert_eq!(
        code(import(&world, &admin, &plain, Some(&absent)).await),
        "CYX_LIB_NOT_FOUND"
    );
    let reader = Someone::reader("rui", &["bi-readers"]);
    assert_eq!(
        code(import(&world, &reader, &plain, None).await),
        "CYX_LIB_NOT_ALLOWED"
    );
    let author = Someone::author("ana", &["sales"]);
    let own = import(&world, &author, &plain, None).await.unwrap();
    let inside = world.create(&author, own.folder.as_ref(), "Drafts").await;
    let deeper = import(&world, &author, &plain, Some(&inside))
        .await
        .unwrap();
    assert_eq!(deeper.folder, Some(inside));
    let deleted =
        crate::entry::tests::act(&world, &author, &own.id, crate::entry::EntryChange::Delete)
            .await
            .unwrap();
    assert!(deleted.trash.is_some());
    assert!(!deleted.may.is_empty());
}

#[tokio::test]
async fn con_16_15_con_48_4_the_reference_of_a_link_is_not_an_item_of_the_model() {
    let world = World::new().await;
    let admin = Someone::administrator();
    let text = "\"panels\": [{\"contract\": \"ceyx.panel\", \"contract_version\": \"1.0.0\", \
                \"id\": \"p_text\", \"type\": \"text\", \"blocks\": [{\"type\": \"paragraph\", \"runs\": \
                [{\"text\": \"More\", \"link\": {\"reference\": \"ceyx:dashboard:d_2\"}}]}]},";
    let linking = PLAIN.replacen("\"panels\": [", text, 1);
    let bytes = file(&[("dashboard.json", linking.as_bytes())]);
    let created = import(&world, &admin, &bytes, None).await.unwrap();
    let stored = read_entry(world.store, &created.id).await.unwrap().unwrap();
    let used = stored.state.search.unwrap().catalog.unwrap();
    assert!(!used.is_empty());
    assert!(used.iter().all(|item| !item.reference.starts_with("ceyx:")));
}
