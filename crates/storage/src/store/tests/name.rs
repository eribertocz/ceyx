//! Object names (STO-4.11).

use crate::store::ObjectName;

#[test]
fn sto_4_11_names_in_the_form_are_accepted() {
    let longest = format!("{}/{}", "a".repeat(255), "b".repeat(256));
    assert_eq!(longest.len(), 512);
    for text in [
        "a/b/c",
        longest.as_str(),
        "proof/0190a1b2c3d4e5f60718293a4b5c6d7e",
        "x-1_y.z",
    ] {
        assert_eq!(ObjectName::new(text).unwrap().as_str(), text);
    }
}

#[test]
fn sto_4_11_names_outside_the_form_are_internal() {
    let too_long = "a".repeat(513);
    for text in [
        "",
        too_long.as_str(),
        "A",
        "a//b",
        "/a",
        "a/",
        "a/.b",
        ".a",
        "a b",
        "a\\b",
        "é",
    ] {
        let failure = ObjectName::new(text).unwrap_err();
        assert_eq!(failure.code_text(), "CYX_INTERNAL", "{text:?}");
    }
}

#[test]
fn sto_4_11_names_are_ordered_by_their_text() {
    let mut names = [
        ObjectName::new("b").unwrap(),
        ObjectName::new("a/c").unwrap(),
        ObjectName::new("a").unwrap(),
    ];
    names.sort();
    let texts: Vec<&str> = names.iter().map(ObjectName::as_str).collect();
    assert_eq!(texts, ["a", "a/c", "b"]);
}
