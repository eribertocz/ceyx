//! The Rust types of the schemas that hold others: a list, a map, a `oneOf` and a tagged choice
//! between two forms of an object (an `if` with a `$ref` in `then` and in `else`).

use serde_json::{Map, Value};

use super::check::Refusal;
use super::names::Generated;
use super::references::{Target, upper_name};
use super::rust_items::{Variant, pascal_case, snake_case};
use super::rust_types::{Contract, Pass, Rust, map_type};
use super::schema_static::{Statics, conditions_of};

impl Contract<'_> {
    /// The list of the array schema `object`, whose items are named `<name>Item`.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type, or a generated name already kept (CON-1.26).
    pub fn list(
        &mut self,
        object: &Map<String, Value>,
        name: &str,
        pointer: &str,
    ) -> Result<Rust, Refusal> {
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
        self.names.claim(name, pointer, Generated::Functions)?;
        let documentation = format!("the list `{}` at `{pointer}`", self.name);
        self.items.list(name, &documentation, &item);
        let mut rust = Rust::generated(name, Pass::Dereference("Vec::as_slice"));
        rust.name = format!("Vec<{}>", item.name);
        Ok(rust)
    }

    /// The map whose entries are of the schema `entries`, named `<name>Entry`: a `BTreeMap`
    /// by identifier, never a struct.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type, or a generated name already kept (CON-1.26).
    pub fn map(&mut self, entries: &Value, name: &str, pointer: &str) -> Result<Rust, Refusal> {
        let at = format!("{pointer}/additionalProperties");
        let entry = self.type_of(entries, &format!("{name}Entry"), &at, true)?;
        self.names.claim(name, pointer, Generated::Functions)?;
        let documentation = format!("the map `{}` at `{pointer}`", self.name);
        self.items.map(name, &documentation, &entry);
        let mut rust = Rust::generated(name, Pass::Reference);
        rust.name = map_type(&entry.name);
        Ok(rust)
    }

    /// The enum of `oneOf`: one variant per alternative, named after its type.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type, or a generated name already kept (CON-1.26).
    pub fn one_of(
        &mut self,
        schema: &Value,
        alternatives: &[Value],
        name: &str,
        pointer: &str,
    ) -> Result<Rust, Refusal> {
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
        self.names
            .claim(name, pointer, Generated::TypeAndFunctions)?;
        let documentation = self.documentation(schema, pointer);
        self.items.one_of(name, &documentation, &variants);
        Ok(Rust::generated(name, Pass::Reference))
    }

    /// The `type` of `schema`, its own or that of the schema its `$ref` names.
    fn type_name(&self, schema: &Value) -> Option<String> {
        let Some(target) = schema["$ref"].as_str() else {
            return Some(schema["type"].as_str()?.to_owned());
        };
        let named = match Target::of(target) {
            Target::Form(form) => self.forms.get(form)?,
            Target::Local(entry) => self.root["$defs"].get(entry)?,
            Target::Itself | Target::Contract(_) => return Some("object".to_owned()),
        };
        Some(named["type"].as_str()?.to_owned())
    }

    /// The enum of a tagged choice, when the object schema `object` is one: no `properties`
    /// of its own and one `if` whose `then` and `else` are each a `$ref`. Its variants are
    /// named after the schemas they name.
    ///
    /// # Errors
    ///
    /// A common form the generator cannot type, or a generated name already kept (CON-1.26).
    pub fn choice(
        &mut self,
        object: &Map<String, Value>,
        name: &str,
        pointer: &str,
    ) -> Result<Option<Rust>, Refusal> {
        let conditions = conditions_of(object);
        let ([condition], false) = (conditions.as_slice(), object.contains_key("properties"))
        else {
            return Ok(None);
        };
        let (Some(then), Some(otherwise)) = (
            condition
                .get("then")
                .and_then(|branch| branch["$ref"].as_str()),
            condition
                .get("else")
                .and_then(|branch| branch["$ref"].as_str()),
        ) else {
            return Ok(None);
        };
        let mut variants = Vec::new();
        for (target, branch) in [(then, "then"), (otherwise, "else")] {
            variants.push(Variant {
                name: variant_of_target(target),
                documentation: format!("`{}` at `{pointer}`, by its `{branch}`.", self.name),
                rust: self.reference(target, false)?,
            });
        }
        self.names
            .claim(name, pointer, Generated::TypeAndFunctions)?;
        let condition_static = format!("{}_CHOICE", upper_name(&snake_case(name)));
        let statics = Statics {
            own: &self.statics.0,
            prefix: &self.statics.1,
        };
        let condition_source = statics.condition(condition);
        let documentation = self.documentation(&Value::Object(object.clone()), pointer);
        self.items.choice(
            name,
            &documentation,
            (&condition_static, &condition_source),
            &variants,
        );
        Ok(Some(Rust::generated(name, Pass::Reference)))
    }
}

/// The type of a value of Accipiter, at a place marked by `x-ceyx-values` (CON-1.27).
pub fn accipiter_value() -> Rust {
    Rust::of(
        "crate::document::AccipiterValue",
        "convert::read_accipiter_value",
        "convert::accipiter_value_node",
        Pass::Reference,
    )
}

/// The variant of a choice whose branch is a `$ref` to `target`.
fn variant_of_target(target: &str) -> String {
    match Target::of(target) {
        Target::Form(name) | Target::Local(name) | Target::Contract(name) => pascal_case(name),
        Target::Itself => "Itself".to_owned(),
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
