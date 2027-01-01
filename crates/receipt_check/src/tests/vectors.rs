//! The vectors of the fingerprint that Accipiter publishes (`conformance/golden/fingerprint/` of
//! 0.9.0), read into results as Accipiter writes them in `json`.

use ceyx_arrow::{ResultColumn, written};
use ceyx_contracts::document::{AccipiterValue, Node};
use ceyx_contracts::generated::{
    PanelResultElement, PanelResultElementPrecision, PanelResultElementPrecisionText,
    PanelResultElementType,
};

use crate::document::{member, read, text};

/// A vector: a result and its fingerprint.
#[derive(Clone)]
pub(super) struct Vector {
    pub(super) columns: Vec<ResultColumn>,
    pub(super) rows: Vec<Vec<AccipiterValue>>,
    pub(super) fingerprint: String,
}

/// Every vector, by name.
pub(super) const VECTORS: [(&str, &str); 6] = [
    ("empty", include_str!("accipiter/empty.json")),
    ("one-row", include_str!("accipiter/one-row.json")),
    ("repeated-row", include_str!("accipiter/repeated-row.json")),
    (
        "rows-in-order",
        include_str!("accipiter/rows-in-order.json"),
    ),
    (
        "rows-in-another-order",
        include_str!("accipiter/rows-in-another-order.json"),
    ),
    ("every-type", include_str!("accipiter/every-type.json")),
];

/// The vector `name`.
pub(super) fn vector(name: &str) -> Vector {
    let (_, document) = VECTORS.iter().find(|(known, _)| *known == name).unwrap();
    let root = read(document.as_bytes()).unwrap();
    let columns: Vec<_> = list(&root, "columns").iter().map(column).collect();
    let rows = list(&root, "rows").iter().map(|row| {
        let Node::List(values) = row else {
            panic!("a row is a list");
        };
        let of_columns = values.iter().zip(&columns);
        of_columns
            .map(|(node, column)| value(node, &column.form))
            .collect()
    });
    Vector {
        rows: rows.collect(),
        fingerprint: text(&root, "fingerprint").unwrap().to_owned(),
        columns,
    }
}

fn list<'node>(node: &'node Node, name: &str) -> &'node [Node] {
    match member(node, name) {
        Some(Node::List(items)) => items,
        _ => panic!("{name} is a list"),
    }
}

fn column(node: &Node) -> ResultColumn {
    ResultColumn {
        name: text(node, "name").unwrap().to_owned(),
        form: form(member(node, "type").unwrap()),
        nullable: member(node, "nullable") == Some(&Node::Boolean(true)),
    }
}

fn form(node: &Node) -> PanelResultElement {
    let number = |name: &str| match member(node, name) {
        Some(Node::Integer(value)) => Some(*value),
        _ => None,
    };
    let flag = |name: &str| match member(node, name) {
        Some(Node::Boolean(value)) => Some(*value),
        _ => None,
    };
    let unit = text(node, "precision").and_then(PanelResultElementPrecisionText::from_text);
    PanelResultElement {
        bits: number("bits"),
        element: member(node, "element").map(|element| Box::new(form(element))),
        precision: unit
            .map(PanelResultElementPrecision::Text)
            .or_else(|| number("precision").map(PanelResultElementPrecision::Integer)),
        scale: number("scale"),
        signed: flag("signed"),
        r#type: PanelResultElementType::from_text(text(node, "type").unwrap()).unwrap(),
        with_time_zone: flag("with_time_zone"),
    }
}

/// The value of a vector, an object whose one member names its encoding, in the form of `json`.
fn value(node: &Node, form: &PanelResultElement) -> AccipiterValue {
    let Node::Object(members) = node else {
        return AccipiterValue::Null;
    };
    let (kind, inside) = &members[0];
    match (kind.as_str(), inside) {
        ("boolean", inside) => AccipiterValue::Boolean(*inside == Node::Boolean(true)),
        ("decimal", inside) => {
            let unscaled = named(inside, "unscaled").parse().unwrap();
            let scale = named(inside, "scale").parse().unwrap();
            AccipiterValue::Text(written::decimal(unscaled, scale))
        }
        ("interval", inside) => written::interval(
            named(inside, "months").parse().unwrap(),
            named(inside, "days").parse().unwrap(),
            named(inside, "nanoseconds").parse().unwrap(),
        ),
        ("list", Node::List(items)) => {
            let element = form.element.as_deref().unwrap();
            AccipiterValue::List(items.iter().map(|item| value(item, element)).collect())
        }
        (kind, inside) => value_of_digits(kind, &digits(inside), form),
    }
}

/// The value of the encoding `kind` that is one text or number, `digits`.
fn value_of_digits(kind: &str, digits: &str, form: &PanelResultElement) -> AccipiterValue {
    let bits = || u64::from_str_radix(digits, 16).unwrap();
    AccipiterValue::Text(match kind {
        "integer" | "integer128" => {
            // Above the largest one with a sign, it is a text.
            return digits.parse().map_or_else(
                |_| AccipiterValue::Text(digits.to_owned()),
                written::integer,
            );
        }
        "float64" => return written::float(f64::from_bits(bits())),
        "float32" => {
            let bits = u32::try_from(bits()).unwrap();
            return written::float(f64::from(f32::from_bits(bits)));
        }
        "text" => digits.to_owned(),
        "date" => written::date(digits.parse().unwrap()),
        "time" => written::time(digits.parse().unwrap()).unwrap(),
        "binary" => written::binary(&bytes(digits)),
        "uuid" => written::uuid(bytes(digits).try_into().unwrap()),
        "timestamp_with_time_zone" => {
            written::timestamp(digits.parse().unwrap(), fraction(form), true)
        }
        "timestamp_without_time_zone" => {
            written::timestamp(digits.parse().unwrap(), fraction(form), false)
        }
        _ => panic!("no vector has the encoding {kind}"),
    })
}

fn digits(node: &Node) -> String {
    match node {
        Node::Text(digits) => digits.clone(),
        Node::Integer(number) => number.get().to_string(),
        _ => panic!("the value is a text or a number"),
    }
}

fn named(node: &Node, name: &str) -> String {
    digits(member(node, name).unwrap())
}

fn fraction(form: &PanelResultElement) -> u32 {
    match form.precision {
        Some(PanelResultElementPrecision::Text(PanelResultElementPrecisionText::Us)) => 6,
        Some(PanelResultElementPrecision::Text(PanelResultElementPrecisionText::Ns)) => 9,
        _ => panic!("no vector has another precision"),
    }
}

fn bytes(digits: &str) -> Vec<u8> {
    (0..digits.len())
        .step_by(2)
        .map(|place| u8::from_str_radix(&digits[place..place + 2], 16).unwrap())
        .collect()
}
