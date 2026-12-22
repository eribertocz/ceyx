//! The access preview through the routes: who gains, loses and keeps another level, where, in one
//! order and within its limits (CON-63; test cases 3, 7 and 8 of library-requests).

use ceyx_roles::Role;

use super::{
    Server, administrator, asked, body_of, code_of, create_folder, import, member, someone,
};

/// Creates the folder `name` in `parent` as the administrator, and answers its `id`.
async fn create_inside(server: &Server, parent: &str, name: &str) -> String {
    let more = format!(",\"name\":\"{name}\",\"parent\":\"{parent}\"");
    let body = asked("create_folder", &more);
    let reply = server
        .json(administrator(), "POST", "/api/v1/folders", &body)
        .await;
    member(&body_of(&reply), "id").unwrap()
}

/// The answer of `set_grants` of `grants`, each a group and its level, on `folder` in its state
/// `on`, tried when `tried`.
async fn set_grants(
    server: &Server,
    (folder, on): (&str, &str),
    grants: &[(&str, &str)],
    tried: bool,
) -> String {
    let grants: Vec<String> = grants
        .iter()
        .map(|(group, level)| format!("{{\"group\":\"{group}\",\"level\":\"{level}\"}}"))
        .collect();
    let tried = if tried { ",\"try\":true" } else { "" };
    let more = format!(",\"on\":\"{on}\",\"grants\":[{}]{tried}", grants.join(","));
    let target = format!("/api/v1/folders/{folder}/acts");
    let body = asked("set_grants", &more);
    let reply = server.json(administrator(), "POST", &target, &body).await;
    assert_eq!(code_of(&reply), None, "{reply:?}");
    body_of(&reply)
}

/// The access preview of `act` with `changes`, in its canonical form.
fn preview(act: &str, changes: &[String]) -> String {
    format!(
        "{{\"act\":\"{act}\",\"changes\":[{}],\"contract\":\"ceyx.access_preview\",\
         \"contract_version\":\"1.0.0\"}}",
        changes.join(",")
    )
}

#[tokio::test]
async fn con_63_1_con_63_2_a_group_that_gains_loses_or_changes_on_a_folder_and_under_it() {
    let server = Server::declaring(&["finance".to_owned()]).await;
    let (folder, on) = create_folder(&server, "Sales").await;
    let under = create_inside(&server, &folder, "Europe").await;
    let held = [("bi-readers", "view"), ("sales", "view")];
    let shared = set_grants(&server, (&folder, &on), &held, false).await;
    let on = member(&shared, "identity").unwrap();
    let asked = [("finance", "view"), ("sales", "manage")];
    let tried = set_grants(&server, (&folder, &on), &asked, true).await;
    let mut folders = [folder, under];
    folders.sort_unstable();
    let changes: Vec<String> = folders
        .iter()
        .flat_map(|id| {
            [
                format!("{{\"before\":\"view\",\"folder\":\"{id}\",\"group\":\"bi-readers\"}}"),
                format!("{{\"after\":\"view\",\"folder\":\"{id}\",\"group\":\"finance\"}}"),
                format!(
                    "{{\"after\":\"manage\",\"before\":\"view\",\"folder\":\"{id}\",\
                     \"group\":\"sales\"}}"
                ),
            ]
        })
        .collect();
    assert_eq!(tried, preview("set_grants", &changes));
}

#[tokio::test]
async fn con_63_1_con_63_2_a_move_is_listed_on_the_entry_only_with_grant_on_both_folders() {
    let server = Server::declaring(&["finance".to_owned()]).await;
    let (from, on) = create_folder(&server, "From").await;
    let (entry, identity) = import(&server, &from).await;
    let edited = set_grants(&server, (&from, &on), &[("sales", "edit")], false).await;
    let (to, on) = create_folder(&server, "To").await;
    let reached = [("finance", "view"), ("sales", "manage")];
    set_grants(&server, (&to, &on), &reached, false).await;
    let more = format!(",\"on\":\"{identity}\",\"folder\":\"{to}\",\"try\":true");
    let target = format!("/api/v1/entries/{entry}/acts");
    let body = asked("move", &more);
    let author = || someone("eva", Role::Author, &["sales"]);
    let hidden = server.json(author(), "POST", &target, &body).await;
    assert_eq!(body_of(&hidden), preview("move", &[]));
    let on = member(&edited, "identity").unwrap();
    set_grants(&server, (&from, &on), &[("sales", "manage")], false).await;
    let listed = server.json(author(), "POST", &target, &body).await;
    let gained = format!("{{\"after\":\"view\",\"entry\":\"{entry}\",\"group\":\"finance\"}}");
    assert_eq!(body_of(&listed), preview("move", &[gained]));
}

#[tokio::test]
async fn con_63_3_case_7_the_changes_are_in_one_order_whatever_the_order_asked() {
    let server = Server::new().await;
    let (folder, on) = create_folder(&server, "Sales").await;
    let under = create_inside(&server, &folder, "Europe").await;
    let one = [("sales", "view"), ("bi-readers", "view")];
    let other = [("bi-readers", "view"), ("sales", "view")];
    let first = set_grants(&server, (&folder, &on), &one, true).await;
    for asked in [&one, &other] {
        let again = set_grants(&server, (&folder, &on), asked, true).await;
        assert_eq!(again, first, "the same bytes");
    }
    let mut folders = [folder, under];
    folders.sort_unstable();
    let changes: Vec<String> = folders
        .iter()
        .flat_map(|id| {
            ["bi-readers", "sales"].map(|group| {
                format!("{{\"after\":\"view\",\"folder\":\"{id}\",\"group\":\"{group}\"}}")
            })
        })
        .collect();
    assert_eq!(first, preview("set_grants", &changes));
}

#[tokio::test]
async fn con_63_4_case_8_a_preview_lists_1_000_changes_and_counts_the_others() {
    let groups: Vec<String> = (0..91).map(|index| format!("group-{index:02}")).collect();
    let server = Server::declaring(&groups).await;
    let (folder, on) = create_folder(&server, "Sales").await;
    for index in 0..10 {
        create_inside(&server, &folder, &format!("Under {index}")).await;
    }
    let grants: Vec<(&str, &str)> = groups
        .iter()
        .map(|group| (group.as_str(), "view"))
        .collect();
    let tried = set_grants(&server, (&folder, &on), &grants, true).await;
    assert_eq!(tried.matches("\"after\":\"view\"").count(), 1_000);
    assert!(tried.contains("\"changes_omitted\":1,"), "11 folders of 91");
    assert!(tried.len() <= 2_097_152);
}

#[tokio::test]
async fn con_63_4_a_preview_of_the_longest_groups_is_within_2_mib() {
    let widest = "\u{1f600}".repeat(254);
    let groups: Vec<String> = (0..55).map(|index| format!("{widest}{index:02}")).collect();
    let server = Server::declaring(&groups).await;
    let (folder, on) = create_folder(&server, "Sales").await;
    for index in 0..20 {
        create_inside(&server, &folder, &format!("Under {index}")).await;
    }
    let grants: Vec<(&str, &str)> = groups
        .iter()
        .map(|group| (group.as_str(), "view"))
        .collect();
    let tried = set_grants(&server, (&folder, &on), &grants, true).await;
    assert_eq!(tried.matches("\"after\":\"view\"").count(), 1_000);
    assert!(tried.len() > 1_048_576, "over the limit there was");
    assert!(tried.len() <= 2_097_152, "{}", tried.len());
}
