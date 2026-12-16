//! The canonical form of a document (RFC 8785, restricted by CON-1.9) and its identity
//! (CON-1.5).

use std::cmp::Ordering;
use std::fmt::Write as _;

use super::accipiter_value::AccipiterValue;
use super::tree::Node;

/// The canonical bytes of `node`: RFC 8785 with only integers (CON-1.5, CON-1.9), except in the
/// values of Accipiter (CON-1.27). No whitespace; properties sorted by their names as UTF-16
/// code units.
///
/// ```
/// use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
///
/// let node = Node::Object(vec![
///     ("b".to_owned(), Node::Integer(SafeInteger::new(1).unwrap())),
///     ("a".to_owned(), Node::List(vec![Node::Boolean(true), Node::Text("x".to_owned())])),
/// ]);
/// assert_eq!(canonical_bytes(&node), br#"{"a":[true,"x"],"b":1}"#);
/// ```
#[must_use]
pub fn canonical_bytes(node: &Node) -> Vec<u8> {
    let mut text = String::new();
    write_node(&mut text, node);
    text.into_bytes()
}

/// Writes `node` in canonical form at the end of `out`.
fn write_node(out: &mut String, node: &Node) {
    match node {
        Node::Boolean(true) => out.push_str("true"),
        Node::Boolean(false) => out.push_str("false"),
        Node::Integer(integer) => {
            // Writing to a `String` cannot fail.
            let _ = write!(out, "{}", integer.get());
        }
        Node::Text(text) => write_text(out, text),
        Node::List(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_node(out, item);
            }
            out.push(']');
        }
        Node::Object(properties) => write_object(out, properties, write_node),
        Node::Value(value) => write_value(out, value),
    }
}

/// Writes the value of Accipiter `value` in canonical form at the end of `out` (CON-1.27).
fn write_value(out: &mut String, value: &AccipiterValue) {
    match value {
        AccipiterValue::Null => out.push_str("null"),
        AccipiterValue::Boolean(true) => out.push_str("true"),
        AccipiterValue::Boolean(false) => out.push_str("false"),
        AccipiterValue::Number(number) => number.write(out),
        AccipiterValue::Text(text) => write_text(out, text),
        AccipiterValue::List(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        AccipiterValue::Object(properties) => write_object(out, properties, write_value),
    }
}

/// Writes the object of `properties`, each value written by `write`, at the end of `out`, its
/// names sorted as UTF-16 code units.
fn write_object<T>(out: &mut String, properties: &[(String, T)], write: fn(&mut String, &T)) {
    let mut sorted: Vec<&(String, T)> = properties.iter().collect();
    sorted.sort_by(|(left, _), (right, _)| utf16_order(left, right));
    out.push('{');
    for (index, (name, value)) in sorted.into_iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_text(out, name);
        out.push(':');
        write(out, value);
    }
    out.push('}');
}

/// The order of two names as sequences of UTF-16 code units (RFC 8785, 3.2.3).
fn utf16_order(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

/// Writes `text` as a canonical JSON string at the end of `out` (RFC 8785, 3.2.2.2).
fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            control if control < ' ' => {
                // Writing to a `String` cannot fail.
                let _ = write!(out, "\\u{:04x}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

/// The identity of a document: `sha256:` and the 64 lowercase hexadecimal digits of the
/// SHA-256 of its canonical bytes (CON-1.5).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocumentIdentity(String);

impl DocumentIdentity {
    /// The identity of the canonical bytes `canonical`, hashed by `sha256`, which the caller
    /// passes (8.7).
    ///
    /// ```
    /// use ceyx_contracts::document::DocumentIdentity;
    ///
    /// let identity = DocumentIdentity::of(b"{}", &|_| [0xab; 32]);
    /// assert_eq!(identity.as_str(), format!("sha256:{}", "ab".repeat(32)));
    /// ```
    #[must_use]
    pub fn of(canonical: &[u8], sha256: &dyn Fn(&[u8]) -> [u8; 32]) -> Self {
        let mut text = String::from("sha256:");
        for byte in sha256(canonical) {
            // Writing to a `String` cannot fail.
            let _ = write!(text, "{byte:02x}");
        }
        Self(text)
    }

    /// The identity, `sha256:` and 64 lowercase hexadecimal digits.
    ///
    /// ```
    /// use ceyx_contracts::document::DocumentIdentity;
    /// use ceyx_contracts::document::patterns::is_identity;
    ///
    /// assert!(is_identity(DocumentIdentity::of(b"{}", &|_| [7; 32]).as_str()));
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
