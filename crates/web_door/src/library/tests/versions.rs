//! The versions, the draft and the check of an entry through their routes (CON-6.6, CON-6.10,
//! CON-16.6, CON-62.7, CON-68; test cases 24 and 25 of library-requests, 9 of roles).

use ceyx_contracts::document::DocumentIdentity;
use ceyx_contracts::generated::{EntryStateContentName, EntryStateKind};
use ceyx_http_server::Reply;
use ceyx_storage::sequence::write_content;

use super::panels::{seed, state};
use super::publishing::{BOTH, act, ask, held, imported, publish, redraft};
use super::refused::{refused, shared_with_readers};
use super::{Server, administrator, asked, body_of, code_of, create_folder, member, reader};

/// The reply to `GET` of `rest` of the entry `entry` by the administrator, whose catalog holds
/// `metrics`.
async fn get(
    server: &Server,
    metrics: &'static [&'static str],
    (entry, rest): (&str, &str),
) -> Reply {
    let target = format!("/api/v1/entries/{entry}/{rest}");
    ask(server, administrator(), metrics, ("GET", &target, "")).await
}

/// The reply to the check of the version `version` of `entry`, with the members `more`.
async fn check(server: &Server, entry: &str, version: &str, more: &str) -> Reply {
    let body = asked("check", &format!(",\"version\":\"{version}\"{more}"));
    let target = format!("/api/v1/entries/{entry}/check");
    ask(server, administrator(), BOTH, ("POST", &target, &body)).await
}

#[tokio::test]
async fn con_68_1_case_25_the_history_is_paged_the_newest_first() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    let none = body_of(&get(&server, BOTH, (&entry, "versions")).await);
    assert!(none.contains("\"items\":[]"), "{none}");
    publish(&server, &entry).await;
    let first = held(&server, &entry, Some("published")).await;
    redraft(&server, &entry, "Sales 2027").await;
    publish(&server, &entry).await;
    let second = held(&server, &entry, Some("published")).await;
    let page = body_of(&get(&server, BOTH, (&entry, "versions?limit=1")).await);
    assert!(
        page.contains("\"number\":2") && page.contains(&second),
        "{page}"
    );
    assert!(!page.contains(&first), "{page}");
    let after = member(&page, "after").unwrap();
    // A version published in between neither repeats an item nor hides one.
    redraft(&server, &entry, "Sales 2028").await;
    publish(&server, &entry).await;
    let next = format!("versions?limit=1&after={after}");
    let last = body_of(&get(&server, BOTH, (&entry, &next)).await);
    assert!(
        last.contains("\"number\":1") && last.contains(&first),
        "{last}"
    );
    assert_eq!(member(&last, "after"), None);
    let whole = body_of(&get(&server, BOTH, (&entry, "versions")).await);
    let numbers: Vec<usize> = ["3", "2", "1"]
        .iter()
        .map(|number| whole.find(&format!("\"number\":{number}")).unwrap())
        .collect();
    assert!(numbers.is_sorted(), "{whole}");
    // The cursor is of that entry only.
    let other = imported(&server, &folder).await;
    let stolen = get(&server, BOTH, (&other, &next)).await;
    assert_eq!(code_of(&stolen).as_deref(), Some("CYX_HTTP_CURSOR_INVALID"));
    let unknown = get(&server, BOTH, (&entry, "versions?order=name")).await;
    let expected = Some("CYX_HTTP_PARAMETER_INVALID");
    assert_eq!(code_of(&unknown).as_deref(), expected);
}

#[tokio::test]
async fn rol_4_1_con_1_25_case_9_a_version_and_the_draft_name_nothing_the_person_does_not_have() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    publish(&server, &entry).await;
    let version = held(&server, &entry, Some("published")).await;
    let encoded = version.replace(':', "%3A");
    for rest in [
        "draft",
        &format!("versions/{version}"),
        &format!("versions/{encoded}"),
    ] {
        let whole = get(&server, BOTH, (&entry, rest)).await;
        let text = body_of(&whole);
        assert!(text.contains("SALES") && text.contains("PAY"), "{text}");
        let digest = version.strip_prefix("sha256:").unwrap();
        assert!(format!("{whole:?}").contains(digest), "its ETag");
        let less = get(&server, &["SALES"], (&entry, rest)).await;
        let text = body_of(&less);
        assert!(text.contains("SALES") && !text.contains("PAY"), "{text}");
        let own = DocumentIdentity::of(text.as_bytes(), &ceyx_crypto::sha256);
        let own = own.as_str().strip_prefix("sha256:").unwrap().to_owned();
        assert_ne!(own, digest);
        assert!(
            format!("{less:?}").contains(&own),
            "the ETag of what is answered"
        );
    }
}

#[tokio::test]
async fn con_62_7_con_68_1_a_reader_has_the_history_and_not_the_draft_nor_the_check() {
    let server = Server::new().await;
    let (folder, identity) = create_folder(&server, "Sales").await;
    shared_with_readers(&server, &folder, &identity).await;
    let entry = imported(&server, &folder).await;
    publish(&server, &entry).await;
    let version = held(&server, &entry, Some("published")).await;
    let checked = asked("check", &format!(",\"version\":\"{version}\""));
    let read = format!("versions/{version}");
    for (method, rest, body, refusal) in [
        ("GET", "versions", "", None),
        ("GET", &read, "", None),
        ("GET", "draft", "", Some("CYX_LIB_NOT_ALLOWED")),
        ("POST", "check", &checked, Some("CYX_LIB_NOT_ALLOWED")),
    ] {
        let target = format!("/api/v1/entries/{entry}/{rest}");
        let reply = ask(&server, reader(), BOTH, (method, &target, body)).await;
        assert_eq!(code_of(&reply).as_deref(), refusal, "{rest}");
        for hidden in ["Not-an-id", "e_nothing"] {
            let target = format!("/api/v1/entries/{hidden}/{rest}");
            let reply = ask(&server, reader(), BOTH, (method, &target, body)).await;
            let code = code_of(&reply);
            assert_eq!(code.as_deref(), Some("CYX_LIB_NOT_FOUND"), "{target}");
        }
    }
    let malformed = get(&server, BOTH, (&entry, "versions/latest")).await;
    assert_eq!(code_of(&malformed).as_deref(), Some("CYX_LIB_NOT_FOUND"));
    assert!(refused(&server).await.is_empty(), "reading is no act");
}

#[tokio::test]
async fn con_6_6_con_62_2_case_24_a_check_of_the_whole_a_tab_or_a_panel_never_of_both() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let entry = imported(&server, &folder).await;
    publish(&server, &entry).await;
    let old = held(&server, &entry, Some("published")).await;
    redraft(&server, &entry, "Sales 2027").await;
    let draft = held(&server, &entry, Some("draft")).await;
    for version in [&old, &draft] {
        let report = body_of(&check(&server, &entry, version, "").await);
        assert!(report.contains("\"publishable\":true"), "{report}");
        assert!(report.contains(version.as_str()), "{report}");
    }
    for part in ["\"tab\":\"t_1\"", "\"panel\":\"p_2\""] {
        let report = body_of(&check(&server, &entry, &draft, &format!(",{part}")).await);
        assert!(
            report.contains(&format!("\"scope\":{{{part}}}")),
            "{report}"
        );
        assert!(
            report.contains("\"publishable\":false"),
            "case 23 of edit: {report}"
        );
    }
    let both = ",\"tab\":\"t_1\",\"panel\":\"p_1\"";
    let nowhere = format!("sha256:{}", "00".repeat(32));
    for (version, more, code) in [
        (&draft, both, "CYX_HTTP_BODY_INVALID"),
        (&draft, ",\"tab\":\"t_9\"", "CYX_CHECK_SCOPE_UNKNOWN"),
        (&draft, ",\"panel\":\"p_9\"", "CYX_CHECK_SCOPE_UNKNOWN"),
        (&nowhere, "", "CYX_LIB_NOT_FOUND"),
    ] {
        let reply = check(&server, &entry, version, more).await;
        assert_eq!(code_of(&reply).as_deref(), Some(code), "{more}");
    }
}

#[tokio::test]
async fn con_16_7_a_library_panel_is_checked_and_published_the_same_way() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let panel = "{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"data\":{\"places\":\
                 {\"value\":[{\"metric\":{\"reference\":\"SALES\"}}]}},\"id\":\"p_margin\",\
                 \"title\":\"Margin\",\"type\":\"kpi\"}";
    let identity = DocumentIdentity::of(panel.as_bytes(), &ceyx_crypto::sha256);
    let stored = write_content(server.store, panel.as_bytes().to_vec(), 0).await;
    stored.unwrap();
    let mut entry = state("p_margin", EntryStateKind::LibraryPanel, "Margin", &folder);
    entry.first_version = EntryStateContentName {
        sha256: identity
            .as_str()
            .strip_prefix("sha256:")
            .unwrap()
            .to_owned(),
        ..entry.first_version
    };
    seed(&server, &entry).await;
    let version = identity.as_str();
    let report = body_of(&check(&server, "p_margin", version, "").await);
    assert!(report.contains("\"pointer\":\"/description\""), "{report}");
    assert!(
        !report.contains("t_panel") && !report.contains("/panels/0"),
        "{report}"
    );
    let of_tab = check(&server, "p_margin", version, ",\"tab\":\"t_panel\"").await;
    assert_eq!(code_of(&of_tab).as_deref(), Some("CYX_CHECK_SCOPE_UNKNOWN"));
    let draft = format!(",\"draft\":\"{version}\"");
    let without = act(
        &server,
        (administrator(), &["PAY"]),
        "p_margin",
        ("publish", &draft),
    )
    .await;
    let expected = Some("CYX_LIB_NOT_PUBLISHABLE");
    assert_eq!(code_of(&without).as_deref(), expected);
    assert_eq!(code_of(&publish(&server, "p_margin").await), None);
    let read = body_of(&get(&server, BOTH, ("p_margin", &format!("versions/{version}"))).await);
    assert_eq!(read, panel);
}
