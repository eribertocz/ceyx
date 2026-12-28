//! Reading a document inside another one from its tree (CON-1.2, CON-1.27): what is accepted and
//! refused is what reading its canonical bytes gives.

use super::{codes_and_places, limits, read, rejection, version, with_envelope};
use crate::document::read::read_marked;
use crate::document::read_tree::read_marked_tree;
use crate::document::{
    AccipiterValue, ContractName, JsonPointer, Node, ReadDocument, Rejection, canonical_bytes,
    read_document_tree,
};
use crate::generated::samples::SAMPLE_VALUES_MARKS;

/// Reads `tree` as a `ceyx.error` of version `1.0.0`.
fn read_tree(tree: Node) -> Result<ReadDocument, Rejection> {
    read_document_tree(tree, ContractName::Error, &[version("1.0.0")])
}

/// The tree of the `ceyx.error` with the properties `rest`.
fn tree_of(rest: &str) -> Node {
    read(with_envelope(rest).as_bytes()).unwrap().tree().clone()
}

/// `tree` with the property `name` holding `value`.
fn with(tree: Node, name: &str, value: Node) -> Node {
    let Node::Object(mut properties) = tree else {
        panic!("the root is an object");
    };
    properties.retain(|(property, _)| property != name);
    properties.push((name.to_owned(), value));
    Node::Object(properties)
}

/// `text` as a node.
fn text(text: &str) -> Node {
    Node::Text(text.to_owned())
}

#[test]
fn con_1_2_a_tree_reads_as_its_bytes_do() {
    let tree = tree_of(r#""a":[1,{"b":"x"}],"c":true"#);
    let from_bytes = read(&canonical_bytes(&tree)).unwrap();
    let from_tree = read_tree(tree).unwrap();
    assert_eq!(from_tree.tree(), from_bytes.tree());
    assert_eq!(from_tree.contract(), from_bytes.contract());
    assert_eq!(from_tree.version(), from_bytes.version());
}

#[test]
fn con_1_19_the_places_of_a_tree_are_in_document_order() {
    let document = read_tree(tree_of(r#""a":[1,{"b":"x"}],"c":true"#)).unwrap();
    let root = JsonPointer::root();
    let list = root.property("a");
    let inside = list.index(1).property("b");
    let places = [
        root.clone(),
        list.clone(),
        list.index(0),
        list.index(1),
        inside,
        list.index(2),
        root.property("c"),
        root.property("absent"),
    ];
    let positions: Vec<_> = places.iter().map(|at| document.position_of(at)).collect();
    assert!(positions.is_sorted());
    assert!(positions.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn con_1_2_a_tree_of_another_contract_or_version_is_refused_as_its_bytes_are() {
    let whole = || tree_of(r#""a":1"#);
    let wrong = [
        with(whole(), "contract", text("ceyx.panel")),
        with(whole(), "contract_version", text("9.0.0")),
        with(whole(), "contract", Node::Boolean(true)),
        with(
            with(whole(), "contract", text("x")),
            "contract_version",
            text("x"),
        ),
        Node::Object(Vec::new()),
    ];
    for tree in wrong {
        let from_bytes = rejection(read(&canonical_bytes(&tree)));
        let from_tree = rejection(read_tree(tree));
        let sorted = |findings| {
            let mut found = codes_and_places(findings);
            found.sort();
            found
        };
        assert_eq!(sorted(&from_tree), sorted(&from_bytes));
    }
}

#[test]
fn con_1_2_a_tree_whose_root_is_not_an_object_is_refused() {
    let findings = rejection(read_tree(Node::List(Vec::new())));
    assert_eq!(
        codes_and_places(&findings),
        [("CYX_CON_VALUE_INVALID", String::new())]
    );
}

#[test]
fn con_1_27_a_value_of_accipiter_out_of_its_place_is_refused() {
    let inside = Node::List(vec![text("a"), Node::Value(AccipiterValue::Null)]);
    let tree = with(tree_of(r#""a":1"#), "b", inside);
    let findings = rejection(read_tree(tree.clone()));
    assert_eq!(
        codes_and_places(&findings),
        [("CYX_CON_VALUE_INVALID", "/b/1".to_owned())]
    );
    let findings = rejection(read_tree(with(tree, "contract", text("ceyx.panel"))));
    assert_eq!(
        codes_and_places(&findings),
        [
            ("CYX_CON_VALUE_INVALID", "/b/1".to_owned()),
            ("CYX_CON_UNKNOWN_CONTRACT", "/contract".to_owned()),
        ]
    );
}

#[test]
fn con_1_27_a_marked_place_holds_a_value_of_accipiter() {
    let versions = [version("1.0.0")];
    let contract = (ContractName::Error, &versions[..]);
    let marks = Some(&SAMPLE_VALUES_MARKS);
    let body = with_envelope(r#""rows":[[null,12.5]]"#);
    let marked = read_marked(
        body.as_bytes(),
        contract,
        limits(1_024, 9),
        &|_| true,
        marks,
    );
    let tree = marked.unwrap().tree().clone();
    assert!(read_marked_tree(tree, contract, marks).is_ok());
    let unmarked = tree_of(r#""rows":[[1]]"#);
    assert!(read_marked_tree(unmarked.clone(), contract, None).is_ok());
    let findings = rejection(read_marked_tree(unmarked, contract, marks));
    let [(code, place)] = &codes_and_places(&findings)[..] else {
        panic!("one finding");
    };
    assert_eq!(*code, "CYX_CON_VALUE_INVALID");
    assert!(place.starts_with("/rows"), "{place}");
}

#[test]
fn con_1_19_con_1_27_the_places_inside_a_value_of_accipiter_are_in_document_order() {
    let versions = [version("1.0.0")];
    let contract = (ContractName::Error, &versions[..]);
    let body = with_envelope(r#""rows":[[null,true,2.5,"a",{"b":[1],"c":"d"}]],"z":1"#);
    let marks = Some(&SAMPLE_VALUES_MARKS);
    let limits = limits(1_024, 9);
    let document = read_marked(body.as_bytes(), contract, limits, &|_| true, marks).unwrap();
    let root = JsonPointer::root();
    let row = root.property("rows").index(0);
    let object = row.index(4);
    let places = [
        row.clone(),
        row.index(0),
        row.index(1),
        row.index(2),
        row.index(3),
        object.clone(),
        object.property("b"),
        object.property("b").index(0),
        object.property("c"),
        row.index(5),
        root.property("z"),
    ];
    let positions: Vec<_> = places.iter().map(|at| document.position_of(at)).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}
