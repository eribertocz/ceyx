//! Property tests of the canonical form (CON-1.5) and of its round trip (CON-1.18): ENG-5.6.

#![cfg(test)]

mod property;

use std::cmp::Ordering;

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, SafeInteger, canonical_bytes,
    read_json_object,
};
use proptest::collection::{btree_map, vec};
use proptest::prelude::{Just, Strategy, any, prop_assert, prop_assert_eq, prop_oneof};

/// The largest safe integer, 2^53 − 1 (CON-1.9).
const LARGEST_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// Limits wide enough for every tree the strategies make.
fn limits() -> DocumentLimits {
    DocumentLimits {
        bytes: MaxDocumentBytes::new(64 * 1024 * 1024).unwrap(),
        depth: MaxDepth::new(100).unwrap(),
    }
}

/// Any safe integer, the two limits weighed as often as the rest.
fn safe_integer() -> impl Strategy<Value = Node> {
    prop_oneof![
        Just(LARGEST_SAFE_INTEGER),
        Just(-LARGEST_SAFE_INTEGER),
        Just(0),
        -LARGEST_SAFE_INTEGER..=LARGEST_SAFE_INTEGER,
    ]
    .prop_map(|value| Node::Integer(SafeInteger::new(value).unwrap()))
}

/// Any text: control characters, quotes, backslashes and characters outside the BMP included.
fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "[\\x00-\\x1f\"\\\\/a\u{7f}\u{e9}\u{ffff}\u{10000}\u{1f600}]{0,8}",
    ]
}

/// The properties of an object of values of `inner`, each name once, in any order.
fn properties(inner: impl Strategy<Value = Node>) -> impl Strategy<Value = Vec<(String, Node)>> {
    btree_map(text(), inner, 0..6)
        .prop_map(|map| map.into_iter().collect::<Vec<_>>())
        .prop_shuffle()
}

/// Any tree a contract may hold outside the values of Accipiter (CON-1.9, CON-1.12).
fn tree() -> impl Strategy<Value = Node> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Node::Boolean),
        safe_integer(),
        text().prop_map(Node::Text)
    ];
    leaf.prop_recursive(4, 48, 6, |inner| {
        prop_oneof![
            vec(inner.clone(), 0..6).prop_map(Node::List),
            properties(inner).prop_map(Node::Object),
        ]
    })
}

/// Any document: a tree whose root is an object.
fn document() -> impl Strategy<Value = Node> {
    properties(tree()).prop_map(Node::Object)
}

/// The order of two names as sequences of UTF-16 code units (RFC 8785, 3.2.3).
fn utf16_order(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// Whether every object of `node`, at any depth, holds its names in the order of RFC 8785.
fn names_sorted(node: &Node) -> bool {
    match node {
        Node::List(items) => items.iter().all(names_sorted),
        Node::Object(properties) => {
            properties
                .windows(2)
                .all(|pair| utf16_order(&pair[0].0, &pair[1].0) == Ordering::Less)
                && properties.iter().all(|(_, value)| names_sorted(value))
        }
        _ => true,
    }
}

#[test]
fn eng_5_6_canonical_form_round_trip_reads_back_the_same_tree() {
    property::check(&document(), |document| {
        let bytes = canonical_bytes(&document);
        let read = read_json_object(&bytes, limits());
        prop_assert!(
            read.is_ok(),
            "{:?} refused",
            String::from_utf8_lossy(&bytes)
        );
        prop_assert_eq!(read.unwrap(), document);
        Ok(())
    });
}

#[test]
fn eng_5_6_canonical_form_is_idempotent() {
    property::check(&document(), |document| {
        let bytes = canonical_bytes(&document);
        let again = canonical_bytes(&read_json_object(&bytes, limits()).unwrap());
        prop_assert_eq!(again, bytes);
        Ok(())
    });
}

#[test]
fn eng_5_6_canonical_form_writes_names_in_utf16_order() {
    property::check(&document(), |document| {
        let bytes = canonical_bytes(&document);
        let read = read_json_object(&bytes, limits()).unwrap();
        prop_assert!(names_sorted(&read), "{:?}", String::from_utf8_lossy(&bytes));
        Ok(())
    });
}

#[test]
fn eng_5_6_canonical_form_ignores_the_order_of_properties() {
    let reordered = document().prop_flat_map(|document| {
        let Node::Object(properties) = document.clone() else {
            unreachable!("a document is an object");
        };
        (Just(document), Just(properties).prop_shuffle())
    });
    property::check(&reordered, |(document, shuffled)| {
        prop_assert_eq!(
            canonical_bytes(&Node::Object(shuffled)),
            canonical_bytes(&document)
        );
        Ok(())
    });
}

#[test]
fn eng_5_6_canonical_form_reads_the_same_tree_from_any_layout() {
    property::check(&document(), |document| {
        let canonical = String::from_utf8(canonical_bytes(&document)).unwrap();
        let spaced = spaced_out(&canonical);
        let read = read_json_object(spaced.as_bytes(), limits()).unwrap();
        prop_assert_eq!(canonical_bytes(&read), canonical.into_bytes());
        Ok(())
    });
}

/// `canonical` with white space after every structural character outside strings.
fn spaced_out(canonical: &str) -> String {
    let mut spaced = String::new();
    let mut inside_string = false;
    let mut escaped = false;
    for character in canonical.chars() {
        spaced.push(character);
        if inside_string {
            match (escaped, character) {
                (false, '\\') => escaped = true,
                (false, '"') => inside_string = false,
                _ => escaped = false,
            }
        } else if character == '"' {
            inside_string = true;
        } else if matches!(character, '{' | '}' | '[' | ']' | ':' | ',') {
            spaced.push_str(" \n\t\r");
        }
    }
    spaced
}

#[test]
fn eng_5_6_canonical_form_fixed_cases() {
    let document = r#"{"b":[1,{"z":true,"a":"\u0000\u001f\"\\/"}],"€":-9007199254740991,"a":""}"#;
    let read = read_json_object(document.as_bytes(), limits()).unwrap();
    let expected = "{\"a\":\"\",\"b\":[1,{\"a\":\"\\u0000\\u001f\\\"\\\\/\",\"z\":true}],\"\u{20ac}\":-9007199254740991}";
    assert_eq!(String::from_utf8(canonical_bytes(&read)).unwrap(), expected);
    let surrogates =
        read_json_object("{\"\u{1f600}\":1,\"\u{ffff}\":2}".as_bytes(), limits()).unwrap();
    assert_eq!(
        String::from_utf8(canonical_bytes(&surrogates)).unwrap(),
        "{\"\u{1f600}\":1,\"\u{ffff}\":2}"
    );
}
