//! The lists and search through their routes: pages by a cursor, only what the person may view,
//! and the same answer for what does not exist and what may not be seen (CON-13.4, ERR-1.5,
//! CON-16.5, CON-64, CON-65; test cases 9 and 11 of library-requests).

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::EntryStateKind;
use ceyx_library::folder::{grants_body, grants_sequence, new_personal_folder};
use ceyx_roles::{Grant, Level, Role};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding};
use ceyx_storage::tree::{FolderKind, FolderOwner, TreeChange, apply_all, read_tree, write_parts};

use super::panels::{seed, state};
use super::{
    NoneCondemned, Server, administrator, asked, body_of, code_of, create_folder, import, member,
    reader, someone,
};

#[tokio::test]
async fn con_64_2_case_9_a_list_of_3_entries_by_pages_of_2() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    for _ in 0..3 {
        import(&server, &folder).await;
    }
    let first = body_of(
        &server
            .get(
                administrator(),
                &format!("/api/v1/entries?folder={folder}&limit=2"),
            )
            .await,
    );
    assert_eq!(first.matches("\"contract\":\"ceyx.entry\"").count(), 2);
    let after = member(&first, "after").unwrap();
    let target = format!("/api/v1/entries?folder={folder}&limit=2&after={after}");
    let second = body_of(&server.get(administrator(), &target).await);
    assert_eq!(second.matches("\"contract\":\"ceyx.entry\"").count(), 1);
    assert!(!second.contains("\"after\""));
    let other = format!("/api/v1/entries?folder={folder}&limit=3&after={after}");
    let reply = server.get(administrator(), &other).await;
    assert_eq!(code_of(&reply).as_deref(), Some("CYX_HTTP_CURSOR_INVALID"));
}

#[tokio::test]
async fn con_13_4_err_1_5_what_does_not_exist_and_what_may_not_be_seen_answer_the_same() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Board").await;
    let (entry, _) = import(&server, &folder).await;
    let hidden = server
        .get(reader(), &format!("/api/v1/entries/{entry}"))
        .await;
    let absent = server.get(reader(), "/api/v1/entries/d_nothing").await;
    assert_eq!(hidden, absent);
    assert_eq!(code_of(&hidden).as_deref(), Some("CYX_LIB_NOT_FOUND"));
    let hidden = server
        .get(reader(), &format!("/api/v1/folders/{folder}"))
        .await;
    let absent = server.get(reader(), "/api/v1/folders/f_nothing").await;
    assert_eq!(hidden, absent);
    let listed = server
        .get(reader(), &format!("/api/v1/entries?folder={folder}"))
        .await;
    assert_eq!(code_of(&listed).as_deref(), Some("CYX_LIB_NOT_FOUND"));
    let all = body_of(&server.get(reader(), "/api/v1/entries").await);
    assert!(!all.contains(&entry));
}

#[tokio::test]
async fn con_64_4_case_11_the_folders_directly_in_a_folder_by_name() {
    let server = Server::new().await;
    let (top, _) = create_folder(&server, "Company").await;
    for name in ["West", "east"] {
        let body = asked(
            "create_folder",
            &format!(",\"name\":\"{name}\",\"parent\":\"{top}\""),
        );
        server
            .json(administrator(), "POST", "/api/v1/folders", &body)
            .await;
    }
    let listed = body_of(
        &server
            .get(administrator(), &format!("/api/v1/folders?parent={top}"))
            .await,
    );
    let east = listed.find("\"name\":\"east\"").unwrap();
    let west = listed.find("\"name\":\"West\"").unwrap();
    assert!(east < west);
    assert!(!listed.contains("\"name\":\"Company\""));
}

#[tokio::test]
async fn con_16_5_con_65_1_search_finds_by_name_in_the_order_name() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let (entry, _) = import(&server, &folder).await;
    let body = asked("search", ",\"text\":\"sales 2026\"");
    let found = body_of(
        &server
            .json(administrator(), "POST", "/api/v1/search", &body)
            .await,
    );
    assert!(found.contains(&entry));
    let body = asked("search", ",\"text\":\"nothing like it\"");
    let none = body_of(
        &server
            .json(administrator(), "POST", "/api/v1/search", &body)
            .await,
    );
    assert!(none.contains("\"items\":[]"));
}

#[tokio::test]
async fn con_31_2_test_case_13_a_cursor_of_another_list_or_another_person_is_invalid() {
    let server = Server::new().await;
    for name in ["Company", "Finance", "Sales"] {
        create_folder(&server, name).await;
    }
    let first = server.get(administrator(), "/api/v1/folders?limit=2").await;
    let after = member(&body_of(&first), "after").unwrap();
    let own = format!("/api/v1/folders?limit=2&after={after}");
    let second = server.get(administrator(), &own).await;
    assert_eq!(code_of(&second), None);
    let elsewhere = format!("/api/v1/entries?limit=2&after={after}");
    for (person, target) in [
        (administrator(), elsewhere),
        (someone("bea", Role::Administrator, &["bi-admins"]), own),
    ] {
        let reply = server.get(person, &target).await;
        assert_eq!(code_of(&reply).as_deref(), Some("CYX_HTTP_CURSOR_INVALID"));
    }
}

#[tokio::test]
async fn con_64_6_a_page_holds_at_most_200_items_and_16_mib() {
    let server = Server::new().await;
    let (folder, _) = create_folder(&server, "Sales").await;
    let widest = |length: usize| "\u{1f600}".repeat(length);
    for index in 0..201 {
        let id = format!("e_{index:032}");
        let name = format!("Sales {index:03}");
        let mut entry = state(&id, EntryStateKind::Dashboard, &name, &folder);
        entry.description = Some(widest(2_000));
        let tags = (0..20).map(|tag| format!("{}{tag:02}", widest(48)));
        entry.tags = Some(tags.collect());
        seed(&server, &entry).await;
    }
    let refused = server
        .get(administrator(), "/api/v1/entries?limit=201")
        .await;
    let code = code_of(&refused);
    assert_eq!(code.as_deref(), Some("CYX_HTTP_PARAMETER_INVALID"));
    let page = body_of(
        &server
            .get(administrator(), "/api/v1/entries?limit=200")
            .await,
    );
    assert_eq!(page.matches("\"contract\":\"ceyx.entry\"").count(), 200);
    assert!(member(&page, "after").is_some());
    assert!(page.len() > 200 * 8_000, "wide descriptions and tags");
    assert!(page.len() <= 16 * 1_024 * 1_024, "{}", page.len());
}

#[tokio::test]
async fn con_31_1_test_case_40_a_page_that_ends_on_the_longest_name_gives_the_next_one() {
    let server = Server::new().await;
    let widest = "\u{1f600}".repeat(199);
    let (first, _) = create_folder(&server, &format!("{widest}1")).await;
    let (second, _) = create_folder(&server, &format!("{widest}2")).await;
    let target = "/api/v1/folders?limit=1";
    let page = body_of(&server.get(administrator(), target).await);
    assert!(page.contains(&first), "{page}");
    let after = member(&page, "after").unwrap();
    let next = format!("{target}&after={after}");
    let next = body_of(&server.get(administrator(), &next).await);
    assert!(next.contains(&second), "{next}");
}

/// Stores `count` folders at the top, each with 100 grants to groups of 256 characters of 4
/// bytes, and answers their `id`s.
async fn folders_of_the_longest_grants(server: &Server, count: usize) -> Vec<String> {
    let widest = "\u{1f600}".repeat(253);
    let grants: Vec<Grant> = (0..100)
        .map(|index| Grant {
            group: format!("{widest}{index:03}"),
            level: Level::View,
        })
        .collect();
    let day = ceyx_library::folder::day_of(server.writer.clock.wall_time()).unwrap();
    let mut changes = Vec::new();
    let mut ids = Vec::new();
    for index in 0..count {
        let owner = FolderOwner {
            issuer: "https://id.example.test".to_owned(),
            subject: "ada".to_owned(),
        };
        let id = Identifier::parse(&format!("f_{index:032}")).unwrap();
        let name = format!("Folder {index:03}");
        let mut folder = new_personal_folder(id.clone(), &owner, name, day.clone());
        folder.kind = FolderKind::Shared;
        changes.push(TreeChange::Create(folder));
        let step = NewStep {
            holding: StepHolding::State(grants_body(&grants).unwrap()),
            record_id: None,
            claim: None,
        };
        let sequence = grants_sequence(&id).unwrap();
        server.writer.write(&sequence, None, step).await.unwrap();
        ids.push(id.as_str().to_owned());
    }
    let tree = read_tree(server.store, server.forms).await.unwrap();
    let next = apply_all(&tree, changes, server.forms, 8).unwrap();
    let content = write_parts(server.store, &next, &NoneCondemned).await;
    let step = NewStep {
        holding: content.unwrap().holding,
        record_id: None,
        claim: None,
    };
    let sequence = SequenceName::new("folders").unwrap();
    server.writer.write(&sequence, None, step).await.unwrap();
    ids
}

#[tokio::test]
async fn con_64_6_test_case_21_a_page_ends_before_the_item_that_would_pass_16_mib() {
    let server = Server::new().await;
    let ids = folders_of_the_longest_grants(&server, 170).await;
    let target = "/api/v1/folders?limit=200";
    let mut listed = Vec::new();
    let mut pages = 0;
    let mut next = Some(target.to_owned());
    while let Some(target) = next {
        let page = body_of(&server.get(administrator(), &target).await);
        assert!(page.len() <= 16 * 1_024 * 1_024, "{}", page.len());
        listed.extend(
            ids.iter()
                .filter(|id| page.contains(&format!("\"id\":\"{id}\""))),
        );
        next =
            member(&page, "after").map(|after| format!("/api/v1/folders?limit=200&after={after}"));
        pages += 1;
    }
    assert!(pages > 1, "one page does not hold them");
    assert_eq!(
        listed,
        ids.iter().collect::<Vec<_>>(),
        "each once, in order"
    );
}
