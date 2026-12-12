//! Gives each schema of a contract its Rust type (CON-1.11, CON-1.26): a struct per object, a
//! map per object of entries, an enum per `const`, `enum` or `oneOf`, a newtype per common form, `AccipiterValue`
//! per value of Accipiter (CON-1.27), and the reader and writer of
//! each. The items themselves are written by `rust_items`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::check::{Refusal, VALUES_KEYWORD};
use super::names::{Generated, Names};
use super::references::{CONTRACT_PREFIX, Target};
use super::rust_items::{Field, Items, pascal_case, snake_case};
use super::rust_shapes::accipiter_value;
use super::schema_static::{IDENTIFIER_FORM, conditions_of, strings};

/// The path of the tree of a document.
pub const NODE: &str = "crate::document::Node";

/// How a writer takes a value of a type.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pass {
    /// By value: the type is `Copy`.
    Value,
    /// By reference.
    Reference,
    /// By the reference its `as_deref` gives: `&str`, a slice or the boxed value.
    Dereference(&'static str),
}

/// How a reader converts a node to a value of a type.
#[derive(Clone, PartialEq, Eq)]
pub enum Reader {
    /// A function `fn(&Node) -> Option<T>`.
    Function(String),
    /// A clone of the node itself.
    Clone,
    /// A function whose value is boxed.
    Boxed(String),
}

impl Reader {
    /// The reader as a value that converts a node.
    pub fn as_value(&self) -> String {
        match self {
            Self::Function(path) => path.clone(),
            Self::Clone => format!("|node: &{NODE}| Some(node.clone())"),
            Self::Boxed(path) => format!("|node: &{NODE}| {path}(node).map(Box::new)"),
        }
    }

    /// The call of the reader on `node`.
    pub fn call(&self, node: &str) -> String {
        match self {
            Self::Function(path) => format!("{path}({node})"),
            Self::Clone => format!("Some({node}.clone())"),
            Self::Boxed(path) => format!("{path}({node}).map(Box::new)"),
        }
    }
}

/// The Rust type of a schema, with its reader and writer.
#[derive(Clone)]
pub struct Rust {
    /// The type, as Rust.
    pub name: String,
    /// The reader.
    pub reader: Reader,
    /// The writer: a function from the value, as `pass` says, to a node.
    pub writer: String,
    /// How the writer takes the value.
    pub pass: Pass,
}

impl Rust {
    /// The type whose reader and writer are functions.
    pub fn of(name: &str, reader: &str, writer: &str, pass: Pass) -> Self {
        Self {
            name: name.to_owned(),
            reader: Reader::Function(reader.to_owned()),
            writer: writer.to_owned(),
            pass,
        }
    }

    /// The type of a struct, a `oneOf` or a list generated under the name `name`.
    pub fn generated(name: &str, pass: Pass) -> Self {
        let snake = snake_case(name);
        Self::of(
            name,
            &format!("read_{snake}"),
            &format!("write_{snake}"),
            pass,
        )
    }
}

/// The types of one schema file, written as they are found.
pub struct Contract<'schemas> {
    /// The name of the contract, such as `ceyx.step`, or of the test schema.
    pub name: &'schemas str,
    /// The base of the names of its types, such as `Step`.
    pub base: String,
    /// The name of the type of the whole document, such as `StepDocument`.
    pub root_type: String,
    /// The whole schema, whose `$defs` a `$ref` may name.
    pub root: &'schemas Value,
    /// The common forms, by name.
    pub forms: &'schemas Map<String, Value>,
    /// The static of the whole schema and the start of the statics of its `$defs` entries.
    pub statics: (String, String),
    /// The `$defs` entries whose types are written, with their types.
    pub entries: BTreeMap<String, Rust>,
    /// The `$defs` entries whose types are being written.
    pub in_progress: BTreeSet<String>,
    /// The items written so far.
    pub items: Items,
    /// The generated names kept so far, with their parts.
    pub names: Names,
}

impl<'schemas> Contract<'schemas> {
    /// The types of the schema `root` of `name`, whose types are named after `base`, such as
    /// `Step`, and whose statics are `statics`.
    pub fn new(
        name: &'schemas str,
        base: &str,
        root: &'schemas Value,
        forms: &'schemas Map<String, Value>,
        statics: (String, String),
    ) -> Self {
        Self {
            name,
            base: base.to_owned(),
            root_type: format!("{base}Document"),
            root,
            forms,
            statics,
            entries: BTreeMap::new(),
            in_progress: BTreeSet::new(),
            items: Items::default(),
            names: Names::default(),
        }
    }

    /// The name of the type of the whole document.
    pub fn root_type(&self) -> &str {
        &self.root_type
    }

    /// The documentation of the schema `schema` at `pointer`: its title, or the contract and
    /// the pointer.
    pub fn documentation(&self, schema: &Value, pointer: &str) -> String {
        match (schema["title"].as_str(), pointer) {
            (Some(title), _) => format!("{title}."),
            (None, "") => format!("The whole document of `{}`.", self.name),
            (None, _) => format!("`{}` at `{pointer}`.", self.name),
        }
    }

    /// Writes the type of the whole document, `root`, whose fields are named after `base`.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type, or a generated name already kept (CON-1.26).
    pub fn write_root(&mut self) -> Result<(), Refusal> {
        let object = self.root.as_object().cloned().unwrap_or_default();
        let name = self.root_type.clone();
        let base = self.base.clone();
        self.structure(&object, &name, &base, "")?;
        Ok(())
    }

    /// The type of `schema` at `pointer`, named `name` when it is generated; `in_list` tells
    /// that it is the item of a list, where the contract itself needs no box.
    pub fn type_of(
        &mut self,
        schema: &Value,
        name: &str,
        pointer: &str,
        in_list: bool,
    ) -> Result<Rust, Refusal> {
        let object = schema.as_object().cloned().unwrap_or_default();
        if object.contains_key(VALUES_KEYWORD) {
            return Ok(accipiter_value());
        }
        if let Some(target) = object.get("$ref").and_then(Value::as_str) {
            return self.reference(target, in_list);
        }
        if let Some(Value::Bool(_)) = object.get("const") {
            return Ok(boolean());
        }
        if let Some(alternatives) = object.get("oneOf").and_then(Value::as_array) {
            return self.one_of(schema, alternatives, name, pointer);
        }
        let closed = match (object.get("const"), object.get("enum")) {
            (Some(Value::String(value)), _) => vec![value.clone()],
            (_, Some(values)) => strings(values),
            _ => Vec::new(),
        };
        if !closed.is_empty() {
            self.names.claim(name, pointer, Generated::Type)?;
            let documentation = self.documentation(schema, pointer);
            self.items.enumeration(name, &documentation, &closed);
            return Ok(Rust::of(
                name,
                &format!("{name}::from_node"),
                &format!("{name}::to_node"),
                Pass::Value,
            ));
        }
        match object.get("type").and_then(Value::as_str) {
            Some("object")
                if object
                    .get("additionalProperties")
                    .is_some_and(Value::is_object) =>
            {
                self.map(&object["additionalProperties"], name, pointer)
            }
            Some("object") => self.structure(&object, name, name, pointer),
            Some("array") => self.list(&object, name, pointer),
            Some("string") => Ok(text()),
            Some("integer") => Ok(integer()),
            Some("boolean") => Ok(boolean()),
            _ => Ok(Rust {
                name: NODE.to_owned(),
                reader: Reader::Clone,
                writer: format!("{NODE}::clone"),
                pass: Pass::Reference,
            }),
        }
    }

    /// The type of `$ref` to `target`: a common form, an entry of `$defs`, the contract itself
    /// or another contract, boxed outside a list.
    pub fn reference(&mut self, target: &str, in_list: bool) -> Result<Rust, Refusal> {
        let root_type = match Target::of(target) {
            Target::Form(form) => return form_type(form, &self.forms[form]),
            Target::Local(entry) => return self.entry(entry, in_list),
            Target::Itself => self.root_type.clone(),
            Target::Contract(contract) => {
                let short = contract.strip_prefix(CONTRACT_PREFIX).unwrap_or(contract);
                format!("{}Document", pascal_case(short))
            }
        };
        let root = Rust::generated(&root_type, Pass::Reference);
        Ok(if in_list { root } else { boxed(root) })
    }

    /// The type of the entry `entry` of `$defs`, written once; an entry that names itself
    /// is boxed there, outside a list.
    fn entry(&mut self, entry: &str, in_list: bool) -> Result<Rust, Refusal> {
        if let Some(rust) = self.entries.get(entry) {
            let recursive = self.in_progress.contains(entry) && !in_list;
            return Ok(if recursive {
                boxed(rust.clone())
            } else {
                rust.clone()
            });
        }
        let name = format!("{}{}", self.base, pascal_case(entry));
        let schema = self.root["$defs"][entry].clone();
        let provisional = Rust::generated(&name, Pass::Reference);
        self.entries.insert(entry.to_owned(), provisional);
        self.in_progress.insert(entry.to_owned());
        let rust = self.type_of(&schema, &name, &format!("/$defs/{entry}"), false)?;
        self.in_progress.remove(entry);
        self.entries.insert(entry.to_owned(), rust.clone());
        Ok(rust)
    }

    /// The struct of the object schema `object`, named `name`, whose inner types are named
    /// after `prefix`.
    pub fn structure(
        &mut self,
        object: &Map<String, Value>,
        name: &str,
        prefix: &str,
        pointer: &str,
    ) -> Result<Rust, Refusal> {
        if let Some(choice) = self.choice(object, name, pointer)? {
            return Ok(choice);
        }
        let required = object.get("required").map(strings).unwrap_or_default();
        let mut fields = Vec::new();
        for (property, schema) in object
            .get("properties")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let at = format!("{pointer}/properties/{property}");
            let rust = self.type_of(
                schema,
                &format!("{prefix}{}", pascal_case(property)),
                &at,
                false,
            )?;
            fields.push(Field {
                name: property.clone(),
                documentation: self.documentation(schema, &at),
                rust,
                optional: !required.contains(property),
            });
        }
        let branch_reference = conditions_of(object).iter().any(|condition| {
            ["then", "else"].iter().any(|branch| {
                condition
                    .get(*branch)
                    .is_some_and(|value| value.get("$ref").is_some())
            })
        });
        let kept = !object.contains_key("additionalProperties") || branch_reference;
        self.names
            .claim(name, pointer, Generated::TypeAndFunctions)?;
        let documentation = self.documentation(&Value::Object(object.clone()), pointer);
        self.items.structure(name, &documentation, &fields, kept);
        Ok(Rust::generated(name, Pass::Reference))
    }
}

/// The type of a map whose entries are of the type `entry`.
pub fn map_type(entry: &str) -> String {
    format!("std::collections::BTreeMap<crate::document::Identifier, {entry}>")
}

/// The type `String`.
fn text() -> Rust {
    Rust::of(
        "String",
        "convert::read_text",
        "convert::text_node",
        Pass::Dereference("String::as_str"),
    )
}

/// The box of the generated type `rust`, for a type that holds itself.
fn boxed(rust: Rust) -> Rust {
    Rust {
        name: format!("Box<{}>", rust.name),
        reader: Reader::Boxed(rust.reader.as_value()),
        writer: rust.writer,
        pass: Pass::Dereference("std::ops::Deref::deref"),
    }
}

/// The type `bool`.
fn boolean() -> Rust {
    Rust::of(
        "bool",
        "convert::read_boolean",
        &format!("{NODE}::Boolean"),
        Pass::Value,
    )
}

/// The type `SafeInteger`.
fn integer() -> Rust {
    Rust::of(
        "crate::document::SafeInteger",
        "convert::read_integer",
        "convert::integer_node",
        Pass::Value,
    )
}

/// The type of the common form `form`, whose schema is `schema`: `Identifier` for `id`,
/// `SafeInteger` for an integer, its newtype for a string.
///
/// # Errors
///
/// A form that is neither a string nor an integer.
pub fn form_type(form: &str, schema: &Value) -> Result<Rust, Refusal> {
    if form == IDENTIFIER_FORM {
        return Ok(Rust::of(
            "crate::document::Identifier",
            "convert::read_identifier",
            "convert::identifier_node",
            Pass::Reference,
        ));
    }
    match schema["type"].as_str() {
        Some("integer") => Ok(integer()),
        Some("string") => {
            let name = pascal_case(form);
            Ok(Rust::of(
                &name,
                &format!("{name}::from_node"),
                &format!("{name}::to_node"),
                Pass::Reference,
            ))
        }
        _ => Err(Refusal {
            pointer: String::new(),
            reason: format!("the common form `{form}` is neither a string nor an integer"),
        }),
    }
}
