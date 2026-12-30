//! The places of the schemas of `ceyx.dashboard` and `ceyx.panel`, each with the smallest document
//! that has something there: a place added to a schema is met by the tests by itself.

use std::collections::BTreeSet;

use ceyx_contracts::document::{Node, SafeInteger};

use super::tree;
use crate::tree::{items, member, remove, text};

/// The files of the schemas, as they name each other.
const FILES: [(&str, &str); 3] = [
    (
        "ceyx.dashboard.schema.json",
        include_str!("../../../../contracts/schemas/ceyx.dashboard.schema.json"),
    ),
    (
        "ceyx.panel.schema.json",
        include_str!("../../../../contracts/schemas/ceyx.panel.schema.json"),
    ),
    (
        "common.schema.json",
        include_str!("../../../../contracts/schemas/common.schema.json"),
    ),
];

/// The schemas.
pub(super) struct Schemas(Vec<(&'static str, Node)>);

/// A schema, in the file whose definitions it names.
#[derive(Clone, Copy)]
pub(super) struct Schema<'a> {
    /// The name of the file.
    file: &'static str,
    /// The schema.
    node: &'a Node,
}

/// A place, and the smallest value of a schema that has something there.
pub(super) type Place = (String, Node);

/// `text` as a node.
fn text_node(text: &str) -> Node {
    Node::Text(text.to_owned())
}

/// The object of `members`.
fn object(members: &[(&str, Node)]) -> Node {
    let members = members.iter();
    Node::Object(
        members
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect(),
    )
}

/// The members of `node`.
fn members(node: &Node) -> &[(String, Node)] {
    match node {
        Node::Object(members) => members,
        _ => &[],
    }
}

/// Sets the member `name` of `object` to `value`.
fn set(object: &mut Node, name: &str, value: Node) {
    remove(object, name);
    if let Node::Object(members) = object {
        members.push((name.to_owned(), value));
    }
}

/// The names of the list `name` of `schema`.
fn names<'a>(schema: &'a Node, name: &str) -> Vec<&'a str> {
    let names = items(schema, name).iter();
    names
        .map(|name| match name {
            Node::Text(name) => name.as_str(),
            _ => panic!("a name"),
        })
        .collect()
}

/// Whether `object` meets the condition `condition` of an `if`.
fn meets(object: &Node, condition: &Node) -> bool {
    let has = |name: &&str| member(object, name).is_some();
    let values = member(condition, "properties").map(members);
    names(condition, "required").iter().all(has)
        && values.unwrap_or_default().iter().all(|(name, schema)| {
            member(object, name).is_none_or(|value| {
                member(schema, "const").is_none_or(|constant| constant == value)
                    && (member(schema, "enum").is_none() || items(schema, "enum").contains(value))
            })
        })
}

impl Schemas {
    /// The schemas of the repository.
    pub(super) fn new() -> Self {
        let files = FILES.iter();
        Self(files.map(|(name, text)| (*name, tree(text))).collect())
    }

    /// The schema of the file `file`.
    pub(super) fn root(&self, file: &str) -> Schema<'_> {
        let (file, node) = self.0.iter().find(|(name, _)| *name == file).unwrap();
        Schema { file, node }
    }

    /// The schema that the `$ref` `reference` names in the file `from`, and its name.
    fn named<'a>(&'a self, from: &'static str, reference: &'a str) -> (Schema<'a>, &'a str) {
        let (file, place) = reference.split_once('#').unwrap_or((reference, ""));
        let root = self.root(if file.is_empty() { from } else { file });
        let Some(name) = place.strip_prefix("/$defs/") else {
            return (root, root.file);
        };
        let node = member(member(root.node, "$defs").unwrap(), name).unwrap();
        (Schema { node, ..root }, name)
    }

    /// The smallest value of `schema`.
    fn smallest(&self, schema: Schema<'_>) -> Node {
        let node = schema.node;
        if let Some(reference) = text(node, "$ref") {
            let (named, name) = self.named(schema.file, reference);
            return match name {
                "id" => text_node("x_1"),
                "identity" => text_node(&format!("sha256:{}", "ab".repeat(32))),
                "date" => text_node("2026-01-01"),
                "language" => text_node("en"),
                "decimal" => text_node("1"),
                _ => self.smallest(named),
            };
        }
        let first = member(node, "const").or_else(|| items(node, "enum").first());
        if let Some(value) = first.cloned() {
            return value;
        }
        if let Some(one) = items(node, "oneOf").first() {
            return self.smallest(Schema {
                node: one,
                ..schema
            });
        }
        match text(node, "type") {
            Some("string") => text_node(match text(node, "pattern") {
                Some(pattern) if pattern.starts_with("^1") => "1.0.0",
                Some(_) => "CYX_CHECK_BUTTON_TEXT",
                None => "visible",
            }),
            Some("integer") => {
                let least = member(node, "minimum").cloned();
                least.unwrap_or(Node::Integer(SafeInteger::new(0).unwrap()))
            }
            Some("boolean") => Node::Boolean(false),
            Some("array") => {
                let least = crate::conditions::integer(member(node, "minItems")).unwrap_or(0);
                let item = || {
                    let node = member(node, "items").unwrap();
                    self.smallest(Schema { node, ..schema })
                };
                Node::List((0..least).map(|_| item()).collect())
            }
            _ => self.complete(schema, &object(&[]), None),
        }
    }

    /// `value` with what `schema` requires beside its member `kept`, whatever the conditions of the
    /// schema need for that member to be there.
    fn complete(&self, schema: Schema<'_>, value: &Node, kept: Option<&str>) -> Node {
        let properties = member(schema.node, "properties").map(members);
        let choices = properties
            .unwrap_or_default()
            .iter()
            .filter(|(name, _)| Some(name.as_str()) != kept)
            .flat_map(|(name, property)| {
                let node = text(property, "$ref").map_or(property, |reference| {
                    self.named(schema.file, reference).0.node
                });
                items(node, "enum").iter().map(move |value| (name, value))
            });
        std::iter::once(None)
            .chain(choices.map(Some))
            .find_map(|choice| {
                let mut value = value.clone();
                if let Some((name, chosen)) = choice {
                    set(&mut value, name, chosen.clone());
                }
                self.completed(schema, value, kept)
            })
            .unwrap_or_else(|| panic!("no value of the schema has {kept:?}"))
    }

    /// `value` with what `schema` requires, or `None` when its member `kept` cannot be there.
    fn completed(&self, schema: Schema<'_>, mut value: Node, kept: Option<&str>) -> Option<Node> {
        for _ in 0..6 {
            let before = value.clone();
            self.require(schema, schema.node, &mut value);
            for (name, needed) in member(schema.node, "dependentRequired")
                .map(members)
                .into_iter()
                .flatten()
            {
                if member(&value, name).is_some() {
                    self.require(schema, &object(&[("required", needed.clone())]), &mut value);
                }
            }
            for condition in items(schema.node, "allOf") {
                let is_met = meets(&value, member(condition, "if")?);
                let Some(then) = member(condition, if is_met { "then" } else { "else" }) else {
                    continue;
                };
                if let Some(reference) = text(then, "$ref") {
                    let (named, _) = self.named(schema.file, reference);
                    value = self.completed(named, value, kept)?;
                }
                self.require(schema, then, &mut value);
                for name in member(then, "not").map_or(Vec::new(), |not| names(not, "required")) {
                    if Some(name) == kept && member(&value, name).is_some() {
                        return None;
                    }
                    remove(&mut value, name);
                }
            }
            let least = crate::conditions::integer(member(schema.node, "minProperties"));
            if least.is_some() && members(&value).is_empty() {
                let first = &members(member(schema.node, "properties")?).first()?.0;
                let needed = object(&[("required", Node::List(vec![text_node(first)]))]);
                self.require(schema, &needed, &mut value);
            }
            if value == before {
                return Some(value);
            }
        }
        None
    }

    /// Adds to `value` what `needing` requires and it lacks, as `schema` describes it.
    fn require(&self, schema: Schema<'_>, needing: &Node, value: &mut Node) {
        for name in names(needing, "required") {
            let property = member(schema.node, "properties").and_then(|all| member(all, name));
            if let (None, Some(node)) = (member(value, name), property) {
                let smallest = self.smallest(Schema { node, ..schema });
                set(value, name, smallest);
            }
        }
    }

    /// Every place of `schema` that names something of the model, with the smallest value that names
    /// `hidden` there. `above` holds the definitions the place is in, each entered once.
    pub(super) fn naming(&self, schema: Schema<'_>, hidden: &str, above: &[&str]) -> Vec<Place> {
        let node = schema.node;
        if let Some(reference) = text(node, "$ref") {
            return self.naming_named(self.named(schema.file, reference), hidden, above);
        }
        let mut places = Vec::new();
        for (name, node) in member(node, "properties").map_or(&[][..], members) {
            for (place, value) in self.naming(Schema { node, ..schema }, hidden, above) {
                let with = object(&[(name.as_str(), value)]);
                let whole = self.complete(schema, &with, Some(name));
                places.push((format!("/{name}{place}"), whole));
            }
        }
        if let Some(node) = member(node, "items") {
            for (place, value) in self.naming(Schema { node, ..schema }, hidden, above) {
                // The least a list holds, the item that names something first.
                let Node::List(mut list) = self.smallest(schema) else {
                    panic!("a list");
                };
                list.truncate(list.len().saturating_sub(1));
                list.insert(0, value);
                places.push((format!("/_{place}"), Node::List(list)));
            }
        }
        let values = member(node, "additionalProperties");
        if let Some(node) = values.filter(|values| matches!(values, Node::Object(_))) {
            let below = self.naming(Schema { node, ..schema }, hidden, above);
            let entry = |(place, value)| (format!("/_{place}"), object(&[("x_1", value)]));
            places.extend(below.into_iter().map(entry));
        }
        places.extend(self.in_branches(schema, |branch| self.naming(branch, hidden, above)));
        places
    }

    /// The places of the definition `name`, `named`, as [`Schemas::naming`]: the definitions that name
    /// something of the model are these two.
    fn naming_named(
        &self,
        (named, name): (Schema<'_>, &str),
        hidden: &str,
        above: &[&str],
    ) -> Vec<Place> {
        match name {
            "catalog_item" => {
                let id = text_node(&format!("id_of_{hidden}"));
                let item = object(&[("reference", text_node(hidden)), ("id", id)]);
                vec![(String::new(), item)]
            }
            "path" => ["from", "to"]
                .into_iter()
                .map(|end| {
                    let mut path = self.smallest(named);
                    set(&mut path, end, text_node(hidden));
                    set(&mut path, "path", text_node(&format!("by_{hidden}")));
                    (format!("/{end}"), path)
                })
                .collect(),
            _ if above.contains(&name) => Vec::new(),
            _ => self.naming(named, hidden, &[above, &[name]].concat()),
        }
    }

    /// What `of` finds in the schemas that stand for `schema` by one of its members: the type of a
    /// panel, the kind of a choice.
    fn in_branches(&self, schema: Schema<'_>, of: impl Fn(Schema<'_>) -> Vec<Place>) -> Vec<Place> {
        let conditions = items(schema.node, "allOf").iter();
        conditions
            .flat_map(|condition| ["then", "else"].map(|branch| member(condition, branch)))
            .flatten()
            .filter(|branch| text(branch, "$ref").is_some())
            .flat_map(|node| {
                let name = text(node, "$ref").unwrap().rsplit('/').next().unwrap();
                let found = of(Schema { node, ..schema }).into_iter();
                found.map(move |(place, value)| {
                    let kept = place.split('/').nth(1).unwrap().to_owned();
                    let value = self.complete(schema, &value, Some(&kept));
                    (format!("({name}){place}"), value)
                })
            })
            .collect()
    }

    /// Adds to `found` every place of `schema`, itself at `place`, that holds a free text: the
    /// definition it is in and its name.
    pub(super) fn free_texts(&self, schema: Schema<'_>, place: &str, found: &mut Texts) {
        let node = schema.node;
        if let Some(reference) = text(node, "$ref") {
            let (named, name) = self.named(schema.file, reference);
            let is_new = found.entered.insert((named.file, name.to_owned()));
            if named.file != "common.schema.json" && is_new {
                self.free_texts(named, name, found);
            }
            return;
        }
        let bounds = ["enum", "const", "pattern"];
        let is_free = bounds.iter().all(|bound| member(node, bound).is_none());
        if text(node, "type") == Some("string") && is_free {
            found.texts.insert(place.to_owned());
        }
        for (name, node) in member(node, "properties").map_or(&[][..], members) {
            self.free_texts(Schema { node, ..schema }, &format!("{place}.{name}"), found);
        }
        let below = ["items", "additionalProperties"].map(|name| member(node, name));
        let branches = items(node, "allOf")
            .iter()
            .flat_map(|condition| ["then", "else"].map(|branch| member(condition, branch)));
        for node in below
            .into_iter()
            .chain(branches)
            .flatten()
            .chain(items(node, "oneOf"))
        {
            self.free_texts(Schema { node, ..schema }, place, found);
        }
    }
}

/// The members with a free text found, and the definitions entered.
#[derive(Default)]
pub(super) struct Texts {
    /// The members.
    pub(super) texts: BTreeSet<String>,
    /// The definitions.
    entered: BTreeSet<(&'static str, String)>,
}
