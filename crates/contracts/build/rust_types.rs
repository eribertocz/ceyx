//! Gives each schema of a contract its Rust type (CON-1.11, CON-1.26): a struct per object, an
//! enum per `const`, `enum` or `oneOf`, a newtype per common form, and the reader and writer of
//! each. The items themselves are written by `rust_items`.

use serde_json::{Map, Value};

use super::check::FORM_REFERENCE;
use super::rust_items::{Field, Items, Variant, pascal_case, snake_case};
use super::schema_static::{IDENTIFIER_FORM, strings};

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
    fn of(name: &str, reader: &str, writer: &str, pass: Pass) -> Self {
        Self {
            name: name.to_owned(),
            reader: Reader::Function(reader.to_owned()),
            writer: writer.to_owned(),
            pass,
        }
    }

    /// The type of a struct, a `oneOf` or a list generated under the name `name`.
    fn generated(name: &str, pass: Pass) -> Self {
        let snake = snake_case(name);
        Self::of(
            name,
            &format!("read_{snake}"),
            &format!("write_{snake}"),
            pass,
        )
    }
}

/// The types of one contract, written as they are found.
pub struct Contract<'schemas> {
    /// The name of the contract, such as `ceyx.step`.
    name: &'schemas str,
    /// The name of the type of the whole document, such as `StepDocument`.
    root_type: String,
    /// The common forms, by name.
    forms: &'schemas Map<String, Value>,
    /// The items written so far.
    pub items: Items,
}

impl<'schemas> Contract<'schemas> {
    /// The types of the contract `contract`, whose base name is `base`, such as `Step`.
    pub fn new(contract: &'schemas str, base: &str, forms: &'schemas Map<String, Value>) -> Self {
        Self {
            name: contract,
            root_type: format!("{base}Document"),
            forms,
            items: Items::default(),
        }
    }

    /// The name of the type of the whole document.
    pub fn root_type(&self) -> &str {
        &self.root_type
    }

    /// The documentation of the schema `schema` at `pointer`: its title, or the contract and
    /// the pointer.
    fn documentation(&self, schema: &Value, pointer: &str) -> String {
        schema["title"].as_str().map_or_else(
            || format!("`{}` at `{pointer}`.", self.name),
            |title| format!("{title}."),
        )
    }

    /// Writes the type of the whole document, `root`, whose fields are named after `base`.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type.
    pub fn write_root(&mut self, root: &Value, base: &str) -> Result<(), String> {
        let object = root.as_object().cloned().unwrap_or_default();
        let name = self.root_type.clone();
        self.structure(&object, &name, base, "")?;
        Ok(())
    }

    /// The type of `schema` at `pointer`, named `name` when it is generated; `in_list` tells
    /// that it is the item of a list, where the contract itself needs no box.
    fn type_of(
        &mut self,
        schema: &Value,
        name: &str,
        pointer: &str,
        in_list: bool,
    ) -> Result<Rust, String> {
        let object = schema.as_object().cloned().unwrap_or_default();
        if let Some(target) = object.get("$ref").and_then(Value::as_str) {
            return self.reference(target, in_list);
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
            Some("object") => self.structure(&object, name, name, pointer),
            Some("array") => self.list(&object, name, pointer),
            Some("string") => Ok(text()),
            Some("integer") => Ok(integer()),
            Some("boolean") => Ok(Rust::of(
                "bool",
                "convert::read_boolean",
                &format!("{NODE}::Boolean"),
                Pass::Value,
            )),
            _ => Ok(Rust {
                name: NODE.to_owned(),
                reader: Reader::Clone,
                writer: format!("{NODE}::clone"),
                pass: Pass::Reference,
            }),
        }
    }

    /// The type of `$ref` to `target`: the contract itself, or a common form.
    fn reference(&self, target: &str, in_list: bool) -> Result<Rust, String> {
        if target == "#" {
            let root = Rust::generated(&self.root_type, Pass::Reference);
            if in_list {
                return Ok(root);
            }
            return Ok(Rust {
                name: format!("Box<{}>", root.name),
                reader: Reader::Boxed(root.reader.as_value()),
                writer: root.writer,
                pass: Pass::Dereference("std::ops::Deref::deref"),
            });
        }
        let form = target.strip_prefix(FORM_REFERENCE).unwrap_or(target);
        form_type(form, &self.forms[form])
    }

    /// The struct of the object schema `object`, named `name`, whose inner types are named
    /// after `prefix`.
    fn structure(
        &mut self,
        object: &Map<String, Value>,
        name: &str,
        prefix: &str,
        pointer: &str,
    ) -> Result<Rust, String> {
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
        let kept = !object.contains_key("additionalProperties");
        let documentation = self.documentation(&Value::Object(object.clone()), pointer);
        self.items.structure(name, &documentation, &fields, kept);
        Ok(Rust::generated(name, Pass::Reference))
    }

    /// The list of the array schema `object`, whose items are named `<name>Item`.
    fn list(
        &mut self,
        object: &Map<String, Value>,
        name: &str,
        pointer: &str,
    ) -> Result<Rust, String> {
        let item_schema = object
            .get("items")
            .cloned()
            .unwrap_or(Value::Object(Map::new()));
        let item = self.type_of(
            &item_schema,
            &format!("{name}Item"),
            &format!("{pointer}/items"),
            true,
        )?;
        let documentation = format!("the list `{}` at `{pointer}`", self.name);
        self.items.list(name, &documentation, &item);
        let mut rust = Rust::generated(name, Pass::Dereference("Vec::as_slice"));
        rust.name = format!("Vec<{}>", item.name);
        Ok(rust)
    }

    /// The enum of `oneOf`: one variant per alternative, named after its type.
    fn one_of(
        &mut self,
        schema: &Value,
        alternatives: &[Value],
        name: &str,
        pointer: &str,
    ) -> Result<Rust, String> {
        let mut variants = Vec::new();
        for (index, alternative) in alternatives.iter().enumerate() {
            let value_type = self.type_name(alternative).unwrap_or_default();
            let variant = variant_of_type(&value_type);
            let at = format!("{pointer}/oneOf/{index}");
            let rust = self.type_of(alternative, &format!("{name}{variant}"), &at, false)?;
            variants.push(Variant {
                name: variant.to_owned(),
                documentation: self.documentation(alternative, &at),
                rust,
            });
        }
        let documentation = self.documentation(schema, pointer);
        self.items.one_of(name, &documentation, &variants);
        Ok(Rust::generated(name, Pass::Reference))
    }

    /// The `type` of `schema`, its own or that of what its `$ref` names.
    fn type_name(&self, schema: &Value) -> Option<String> {
        match schema["$ref"].as_str() {
            Some("#") => Some("object".to_owned()),
            Some(target) => {
                let form = target.strip_prefix(FORM_REFERENCE)?;
                Some(self.forms.get(form)?["type"].as_str()?.to_owned())
            }
            None => Some(schema["type"].as_str()?.to_owned()),
        }
    }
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
pub fn form_type(form: &str, schema: &Value) -> Result<Rust, String> {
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
        _ => Err(format!(
            "the common form `{form}` is neither a string nor an integer"
        )),
    }
}

/// The variant of a `oneOf` alternative of the `type` `value_type`, which is also the variant
/// of the tree that has that type.
fn variant_of_type(value_type: &str) -> &'static str {
    match value_type {
        "object" => "Object",
        "integer" => "Integer",
        "boolean" => "Boolean",
        "array" => "List",
        _ => "Text",
    }
}
