//! The canonical form, the identity and the round trip (CON-1.5, CON-1.18).

use super::{read, with_envelope};
use crate::document::{DocumentIdentity, Node, SafeInteger, canonical_bytes};

/// The integer `value`, which the test knows to be safe.
fn integer(value: i64) -> Node {
    Node::Integer(SafeInteger::new(value).unwrap())
}

/// An object of `properties`, in the order given.
fn object(properties: Vec<(&str, Node)>) -> Node {
    Node::Object(
        properties
            .into_iter()
            .map(|(name, node)| (name.to_owned(), node))
            .collect(),
    )
}

/// The object of case 17, with its properties in the order `order` gives.
fn sample(reversed: bool) -> Node {
    let mut inner = vec![
        ("\u{1f600}", integer(1)),
        ("\u{e000}", integer(2)),
        ("\r", integer(3)),
    ];
    let mut outer = vec![
        ("b", Node::List(vec![integer(1), integer(-2), integer(0)])),
        ("a", Node::Object(Vec::new())),
        ("c", Node::Text("\u{7}\u{2028}\"\\\u{e9}".to_owned())),
    ];
    if reversed {
        inner.reverse();
        outer.reverse();
    }
    let inner = object(inner);
    let outer = outer
        .into_iter()
        .map(|(name, node)| {
            if name == "a" {
                (name, inner.clone())
            } else {
                (name, node)
            }
        })
        .collect();
    object(outer)
}

const SAMPLE_CANONICAL: &[u8] = b"{\"a\":{\"\\r\":3,\"\xf0\x9f\x98\x80\":1,\"\xee\x80\x80\":2},\"b\":[1,-2,0],\"c\":\"\\u0007\xe2\x80\xa8\\\"\\\\\xc3\xa9\"}";

#[test]
fn con_1_5_the_canonical_form_sorts_by_utf16_and_escapes_as_rfc_8785() {
    assert_eq!(canonical_bytes(&sample(false)), SAMPLE_CANONICAL);
}

#[test]
fn con_1_5_the_canonical_form_escapes_every_control_character() {
    let text = Node::Text("\u{8}\t\n\u{c}\r\u{0}\u{1f}\u{7f}".to_owned());
    assert_eq!(
        canonical_bytes(&text),
        b"\"\\b\\t\\n\\f\\r\\u0000\\u001f\x7f\""
    );
    let scalars = Node::List(vec![
        Node::Boolean(true),
        Node::Boolean(false),
        integer(-9_007_199_254_740_991),
    ]);
    assert_eq!(canonical_bytes(&scalars), b"[true,false,-9007199254740991]");
}

#[test]
fn con_1_5_the_same_content_in_another_order_gives_the_same_bytes() {
    assert_eq!(canonical_bytes(&sample(true)), SAMPLE_CANONICAL);
    let first = with_envelope(r#""b":[1,-2,0],"a":{"x":1,"y":"z"}"#);
    let second = "{ \"a\" : { \"y\" : \"z\" , \"x\" : 1 } ,\n\t\"contract_version\":\"1.0.0\", \"b\" : [ 1 , -2 , 0 ], \"contract\" : \"ceyx.error\" }";
    let first = read(first.as_bytes()).unwrap();
    let second = read(second.as_bytes()).unwrap();
    assert_eq!(
        canonical_bytes(first.tree()),
        canonical_bytes(second.tree())
    );
}

#[test]
fn con_1_5_the_identity_is_sha256_and_the_lowercase_hexadecimal_hash() {
    let identity = DocumentIdentity::of(b"{}", &|_| [0xab; 32]);
    assert_eq!(identity.as_str(), format!("sha256:{}", "ab".repeat(32)));
    let counting = DocumentIdentity::of(b"{}", &|bytes| {
        let mut hash = [0_u8; 32];
        hash[0] = u8::try_from(bytes.len()).unwrap();
        hash[31] = 0x0f;
        hash
    });
    assert_eq!(counting.as_str(), format!("sha256:02{}0f", "00".repeat(30)));
}

#[test]
fn con_1_18_reading_and_writing_again_gives_the_same_tree_and_bytes() {
    let documents = [
        with_envelope(
            r#""t":"\u00e9\ud83d\ude00\n","i":-12,"b":true,"l":[false,[],{}],"o":{"k":[1,{"z":"\""}]}"#,
        ),
        with_envelope(r#""empty":"","nested":{"a":{"b":{"c":[0]}}}"#),
        r#"{"contract_version":"1.0.0","contract":"ceyx.error"}"#.to_owned(),
    ];
    for document in documents {
        let first = read(document.as_bytes()).unwrap();
        let canonical = canonical_bytes(first.tree());
        let second = read(&canonical).unwrap();
        assert_eq!(second.tree(), first.tree());
        assert_eq!(canonical_bytes(second.tree()), canonical);
    }
}
