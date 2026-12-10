//! Reading and checking the file (CFG-1.1, CFG-1.2, CFG-1.3, ADM-2.1).

use super::{duration, key, only_finding, places, read, refusal, registry, size};
use crate::{Value, read_file};

#[test]
fn cfg_1_2_an_unknown_key_is_refused_at_its_place() {
    let finding = only_finding("[session]\nidel = \"2h\"\n");
    assert_eq!(finding.place(), "/session/idel");
    assert!(finding.accepted().is_empty());
}

#[test]
fn cfg_1_2_an_unknown_table_and_a_top_level_key_are_refused() {
    assert_eq!(places("[sesion]\nidle = \"2h\"\n"), ["/sesion"]);
    assert_eq!(places("idle = \"2h\"\n"), ["/idle"]);
    assert_eq!(
        places("idle = \"2h\"\n[sesion]\nidle = \"2h\"\n"),
        ["/idle", "/sesion"]
    );
}

#[test]
fn cfg_1_2_cfg_1_3_a_duration_under_its_bound_names_the_bounds() {
    let finding = only_finding("session.idle = \"3m\"\n");
    assert_eq!(finding.place(), "/session/idle");
    assert_eq!(finding.accepted(), ["5m", "24h"]);
}

#[test]
fn cfg_1_3_bounds_are_inclusive() {
    for written in ["24h", "5m", "1440m"] {
        let text = format!("[session]\nidle = \"{written}\"\nlongest = \"7d\"\n");
        let configuration = read(&text, &registry()).unwrap();
        let idle = configuration.duration(&key("session.idle")).unwrap();
        assert_eq!(idle.as_text(), written);
    }
    let text = "[session]\nidle = \"1440m\"\nlongest = \"1d\"\n";
    let configuration = read(text, &registry()).unwrap();
    assert_eq!(
        configuration.duration(&key("session.idle")),
        Some(&duration("24h"))
    );
}

#[test]
fn cfg_1_3_a_duration_not_in_its_form_is_refused() {
    for written in [
        "\"2 h\"",
        "\"1h30m\"",
        "\"02h\"",
        "\"-1h\"",
        "\"2\"",
        "120",
        "\"2H\"",
    ] {
        let finding = only_finding(&format!("session.idle = {written}\n"));
        assert_eq!(finding.place(), "/session/idle", "{written}");
        assert_eq!(finding.accepted(), ["5m", "24h"], "{written}");
    }
}

#[test]
fn cfg_1_3_a_cross_rule_refuses_longest_under_idle() {
    let finding = only_finding("[session]\nlongest = \"1h\"\nidle = \"2h\"\n");
    assert_eq!(finding.place(), "/session/longest");
}

#[test]
fn cfg_1_2_cross_rules_wait_for_every_key_to_be_valid() {
    assert_eq!(
        places("[session]\nlongest = \"1h\"\nidle = \"3m\"\n"),
        ["/session/idle"]
    );
}

#[test]
fn cfg_1_2_an_integer_of_the_wrong_type_or_out_of_bounds_is_refused() {
    for written in ["2.0", "9", "true"] {
        let finding = only_finding(&format!("limits.panel_calls = {written}\n"));
        assert_eq!(finding.place(), "/limits/panel_calls");
        assert_eq!(finding.accepted(), ["1", "8"]);
    }
}

#[test]
fn cfg_1_2_a_choice_names_its_words() {
    let finding = only_finding("storage.addressing = \"virtual\"\n");
    assert_eq!(finding.accepted(), ["path", "virtual_host"]);
}

#[test]
fn cfg_1_3_a_size_out_of_bounds_or_form_is_refused() {
    for written in ["600MiB", "50MB", "1mib"] {
        let finding = only_finding(&format!("maps.boundary_set_size = \"{written}\"\n"));
        assert_eq!(finding.place(), "/maps/boundary_set_size");
        assert_eq!(finding.accepted(), ["1MiB", "500MiB"]);
    }
}

#[test]
fn cfg_1_2_a_list_too_long_and_a_wrong_item_are_refused() {
    let finding = only_finding("roles.authors = [\"a\", \"b\", \"c\", \"d\"]\n");
    assert_eq!(finding.place(), "/roles/authors");
    assert_eq!(finding.accepted(), ["3"]);
    let finding = only_finding("roles.authors = [\"\"]\n");
    assert_eq!(finding.place(), "/roles/authors/0");
    assert_eq!(finding.accepted(), ["1", "256"]);
}

#[test]
fn cfg_1_3_a_required_key_of_a_used_table_is_missing() {
    let finding = only_finding("[server]\nname = \"a\"\n");
    assert_eq!(finding.place(), "/server/address");
    assert!(finding.accepted().is_empty());
}

#[test]
fn cfg_1_3_an_empty_file_gives_every_default() {
    let configuration = read("", &registry()).unwrap();
    assert_eq!(
        configuration.duration(&key("session.idle")),
        Some(&duration("2h"))
    );
    assert_eq!(
        configuration.duration(&key("session.longest")),
        Some(&duration("12h"))
    );
    assert_eq!(configuration.text(&key("server.name")), Some("ceyx"));
    assert_eq!(configuration.integer(&key("limits.panel_calls")), Some(2));
    assert_eq!(
        configuration.choice(&key("storage.addressing")),
        Some("path")
    );
    assert_eq!(
        configuration.size(&key("maps.boundary_set_size")),
        Some(&size("50MiB"))
    );
    assert_eq!(
        configuration.value(&key("roles.authors")),
        Some(&Value::List(Vec::new()))
    );
    assert_eq!(configuration.value(&key("server.address")), None);
    assert_eq!(configuration.value(&key("identity.client_secret")), None);
}

#[test]
fn cfg_1_3_an_empty_table_is_not_used() {
    assert!(read("[server]\n", &registry()).is_ok());
}

#[test]
fn cfg_1_2_findings_are_ordered_by_place() {
    let text = "roles.authors = [\"\", \"a\", \"b\", \"c\"]\nlimits.panel_calls = 0\nsession.idle = \"1s\"\n";
    assert_eq!(
        places(text),
        [
            "/limits/panel_calls",
            "/roles/authors",
            "/roles/authors/0",
            "/session/idle"
        ]
    );
    let text = "roles.authors = [\"a\", \"b\", \"c\", \"d\"]\nlimits.panel_calls = 0\nsession.idle = \"1s\"\n";
    assert_eq!(
        places(text),
        ["/limits/panel_calls", "/roles/authors", "/session/idle"]
    );
}

#[test]
fn cfg_1_1_a_file_that_is_not_toml_is_one_finding_at_the_root() {
    for text in ["[session", "[session]\nidle = \"2h\"\nidle = \"3h\"\n"] {
        let finding = only_finding(text);
        assert_eq!(finding.place(), "");
        assert!(finding.accepted().is_empty());
    }
}

#[test]
fn cfg_1_1_a_file_that_is_not_utf_8_or_cannot_be_read_is_one_finding() {
    let folder = std::env::temp_dir().join(format!("ceyx-configuration-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("not-utf-8.toml");
    std::fs::write(&file, [0xff_u8]).unwrap();
    for path in [file.clone(), folder.join("absent.toml")] {
        let refusal = read_file(&path, &registry()).unwrap_err();
        assert_eq!(refusal.findings().len(), 1);
        assert_eq!(refusal.findings()[0].place(), "");
        assert_eq!(
            refusal.findings()[0].code().as_str(),
            "CYX_ADM_CONFIG_INVALID"
        );
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn adm_2_1_a_valid_file_is_read() {
    let text = "[server]\naddress = \"https://ceyx.example\"\n[roles]\nauthors = [\"a\", \"b\"]\n";
    let configuration = read(text, &registry()).unwrap();
    assert_eq!(
        configuration.text(&key("server.address")),
        Some("https://ceyx.example")
    );
    assert_eq!(configuration.text(&key("server.name")), Some("ceyx"));
    assert_eq!(
        configuration.value(&key("roles.authors")),
        Some(&Value::List(vec![
            Value::Text("a".to_owned()),
            Value::Text("b".to_owned())
        ]))
    );
    assert!(
        refusal("server = 1\n")
            .findings()
            .iter()
            .all(|finding| finding.place() == "/server")
    );
}
