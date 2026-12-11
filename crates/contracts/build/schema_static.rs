//! Writes the schema of a contract as the static values its generated reader applies
//! (`src/generated/schema.rs`): every keyword the check of CON-1.26 accepted, in Rust.

use serde_json::{Map, Value};

use super::check::PATTERNS;
use super::references::{FORM_PREFIX, Target, contract_static, entry_static};

/// The path of the functions of the table of patterns.
const PATTERNS_PATH: &str = "crate::document::patterns";

/// The common form `id` (CON-1.6), whose Rust type is `Identifier`.
pub const IDENTIFIER_FORM: &str = "id";

/// The common forms whose findings of a wrong `type` or a broken `pattern` are
/// `CYX_CON_ID_INVALID` whatever the value (CON-1.26): `id` and `draft_id`.
const IDENTIFIER_FAILURE_FORMS: [&str; 2] = [IDENTIFIER_FORM, "draft_id"];

/// The prefix every code of the registry starts with, left out of the name of its constant.
const CODE_PREFIX: &str = "CYX_";

/// The statics of one schema file.
pub struct Statics<'names> {
    /// The static of the whole schema, which `#` names.
    pub own: &'names str,
    /// The start of the statics of its `$defs` entries.
    pub prefix: &'names str,
}

impl Statics<'_> {
    /// The static `name`, documented by `documentation`, of `schema`; the findings of a wrong
    /// `type` or a broken `pattern` are `CYX_CON_ID_INVALID` when `identifier`.
    pub fn write(
        &self,
        name: &str,
        documentation: &str,
        schema: &Value,
        identifier: bool,
    ) -> String {
        let failure = if identifier {
            "CON_ID_INVALID"
        } else {
            "CON_VALUE_INVALID"
        };
        let body = self.literal(schema, failure);
        format!("#[doc = {documentation:?}]\nstatic {name}: schema::Schema = {body};\n")
    }

    /// The static of the common form `form`, whose schema is `schema`.
    pub fn write_form(&self, form: &str, schema: &Value) -> String {
        let documentation = format!("The schema of the common form `{form}`.");
        let name = entry_static(FORM_PREFIX, form);
        self.write(
            &name,
            &documentation,
            schema,
            gives_identifier_failure(form),
        )
    }

    /// A reference to the schema `schema`: the static of what its `$ref` names, or a literal.
    fn reference(&self, schema: &Value) -> String {
        let Some(target) = schema["$ref"].as_str() else {
            return format!("&{}", self.literal(schema, "CON_VALUE_INVALID"));
        };
        let name = match Target::of(target) {
            Target::Form(form) => entry_static(FORM_PREFIX, form),
            Target::Local(entry) => entry_static(self.prefix, entry),
            Target::Itself => self.own.to_owned(),
            Target::Contract(contract) => contract_static(contract),
        };
        format!("&{name}")
    }

    /// The literal of the schema `schema`, whose wrong `type` or broken `pattern` is `failure`.
    fn literal(&self, schema: &Value, failure: &str) -> String {
        let object = schema.as_object().cloned().unwrap_or_default();
        let mut fields: Vec<String> = Vec::new();
        if let Some(value_type) = object.get("type").and_then(Value::as_str) {
            let variant = type_variant(value_type);
            fields.push(format!("value_type: Some(schema::ValueType::{variant})"));
        }
        fields.push(format!("failure: crate::error::ErrorCode::{failure}"));
        if let Some(code) = object.get("x-ceyx-code").and_then(Value::as_str) {
            let constant = code.strip_prefix(CODE_PREFIX).unwrap_or(code);
            fields.push(format!("code: Some(crate::error::ErrorCode::{constant})"));
        }
        let accepted = closed_list(&object);
        if !accepted.is_empty() {
            fields.push(format!("accepted: {accepted}"));
        }
        fields.extend(numbers(&object));
        if let Some(pattern) = object.get("pattern").and_then(Value::as_str) {
            fields.push(format!("pattern: Some({})", pattern_function(pattern)));
        }
        if let Some(items) = object.get("items") {
            fields.push(format!("items: Some({})", self.reference(items)));
        }
        fields.extend(self.object_fields(&object));
        if let Some(alternatives) = object.get("oneOf").and_then(Value::as_array) {
            let references: Vec<String> = alternatives
                .iter()
                .map(|item| self.reference(item))
                .collect();
            fields.push(format!("one_of: &[{}]", references.join(", ")));
        }
        format!(
            "schema::Schema {{ {}, ..schema::Schema::EMPTY }}",
            fields.join(", ")
        )
    }

    /// The fields of the keywords of an object: `properties`, `additionalProperties` (with the
    /// `propertyNames` of a map), `required`, `dependentRequired` and the conditions.
    fn object_fields(&self, object: &Map<String, Value>) -> Vec<String> {
        let mut fields = Vec::new();
        if let Some(properties) = object.get("properties").and_then(Value::as_object) {
            let entries: Vec<String> = properties
                .iter()
                .map(|(name, property)| format!("({name:?}, {})", self.reference(property)))
                .collect();
            fields.push(format!("properties: &[{}]", entries.join(", ")));
        }
        match object.get("additionalProperties") {
            Some(Value::Bool(false)) => fields.push("closed: true".to_owned()),
            Some(entries @ Value::Object(_)) => {
                fields.push(format!("entries: Some({})", self.reference(entries)));
                if let Some(names) = object.get("propertyNames") {
                    fields.push(format!("names: Some({})", self.reference(names)));
                }
            }
            _ => {}
        }
        if let Some(required) = object.get("required") {
            fields.push(format!("required: {}", texts(&strings(required))));
        }
        if let Some(dependencies) = object.get("dependentRequired").and_then(Value::as_object) {
            let entries: Vec<String> = dependencies
                .iter()
                .map(|(name, needed)| format!("({name:?}, {})", texts(&strings(needed))))
                .collect();
            fields.push(format!("dependent_required: &[{}]", entries.join(", ")));
        }
        let conditions: Vec<String> = conditions_of(object)
            .into_iter()
            .map(|condition| self.condition(condition))
            .collect();
        if !conditions.is_empty() {
            fields.push(format!("conditions: &[{}]", conditions.join(", ")));
        }
        fields
    }

    /// The condition of an object holding `if`, with its `then` and `else`.
    pub fn condition(&self, object: &Map<String, Value>) -> String {
        let when = &object["if"];
        let values: Vec<String> = when["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, property)| {
                let accepted = property.as_object().map(closed_list).unwrap_or_default();
                format!("({name:?}, {accepted})")
            })
            .collect();
        format!(
            "schema::Condition {{ when_present: {}, when_values: &[{}], then: {}, otherwise: {} }}",
            texts(&strings(&when["required"])),
            values.join(", "),
            self.branch(object.get("then")),
            self.branch(object.get("else")),
        )
    }

    /// The `then` or `else` `branch`, when present.
    fn branch(&self, branch: Option<&Value>) -> String {
        let Some(branch) = branch else {
            return "None".to_owned();
        };
        let schema = if branch.get("$ref").is_some() {
            format!("Some({})", self.reference(branch))
        } else {
            "None".to_owned()
        };
        let patterns: Vec<String> = branch["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(name, property)| {
                let pattern = property["pattern"].as_str()?;
                Some(format!("({name:?}, {})", pattern_function(pattern)))
            })
            .collect();
        format!(
            "Some(schema::Branch {{ schema: {schema}, required: {}, forbidden: {}, patterns: &[{}] }})",
            texts(&strings(&branch["required"])),
            texts(&strings(&branch["not"]["required"])),
            patterns.join(", ")
        )
    }
}

/// Whether the findings of a wrong `type` or a broken `pattern` of the common form `form` are
/// `CYX_CON_ID_INVALID` (CON-1.26), as for `id` and `draft_id`.
pub fn gives_identifier_failure(form: &str) -> bool {
    IDENTIFIER_FAILURE_FORMS.contains(&form)
}

/// The objects of `object` that hold an `if`: those of its `allOf`, then itself.
pub fn conditions_of(object: &Map<String, Value>) -> Vec<&Map<String, Value>> {
    let mut conditions: Vec<&Map<String, Value>> = object
        .get("allOf")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .collect();
    if object.contains_key("if") {
        conditions.push(object);
    }
    conditions
}

/// The fields of the integer keywords of `object`.
fn numbers(object: &Map<String, Value>) -> Vec<String> {
    [
        ("minLength", "min_length"),
        ("maxLength", "max_length"),
        ("minimum", "minimum"),
        ("maximum", "maximum"),
        ("minItems", "min_items"),
        ("maxItems", "max_items"),
        ("minProperties", "min_properties"),
        ("maxProperties", "max_properties"),
    ]
    .iter()
    .filter_map(|(keyword, field)| {
        let number = object.get(*keyword)?;
        Some(format!("{field}: Some({})", integer_literal(number)))
    })
    .collect()
}

/// The Rust value of `const` or `enum`, in their order; empty when there is none.
fn closed_list(object: &Map<String, Value>) -> String {
    let (values, boolean) = match (object.get("const"), object.get("enum")) {
        (Some(Value::Bool(boolean)), _) => (Vec::new(), format!("Some({boolean})")),
        (Some(Value::String(text)), _) => (vec![text.clone()], "None".to_owned()),
        (_, Some(values)) => (strings(values), "None".to_owned()),
        _ => return String::new(),
    };
    format!(
        "schema::Closed {{ texts: {}, boolean: {boolean} }}",
        texts(&values)
    )
}

/// The strings of the list `value`; none when it is not a list.
pub fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// The Rust slice of the texts `values`.
fn texts(values: &[String]) -> String {
    let quoted: Vec<String> = values.iter().map(|value| format!("{value:?}")).collect();
    format!("&[{}]", quoted.join(", "))
}

/// The function of the table of patterns that matches `pattern`, which the check accepted.
pub fn pattern_function(pattern: &str) -> String {
    let name = PATTERNS
        .iter()
        .find(|(text, _)| *text == pattern)
        .map_or("is_identifier", |(_, function)| function);
    format!("{PATTERNS_PATH}::{name}")
}

/// The Rust literal of the integer `number`, its digits in groups of three.
fn integer_literal(number: &Value) -> String {
    let text = number.to_string();
    let (sign, digits) = text.split_at(usize::from(text.starts_with('-')));
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push('_');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped}")
}

/// The variant of `schema::ValueType` of the `type` `value_type`.
fn type_variant(value_type: &str) -> &'static str {
    match value_type {
        "object" => "Object",
        "integer" => "Integer",
        "boolean" => "Boolean",
        "array" => "List",
        _ => "Text",
    }
}
