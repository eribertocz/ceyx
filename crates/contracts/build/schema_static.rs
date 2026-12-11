//! Writes the schema of a contract as the static value its generated reader applies
//! (`src/generated/schema.rs`): every keyword the check of CON-1.26 accepted, in Rust.

use serde_json::{Map, Value};

use super::check::{FORM_REFERENCE, PATTERNS};

/// The path of the functions of the table of patterns.
const PATTERNS_PATH: &str = "crate::document::patterns";

/// The common form whose findings are `CYX_CON_ID_INVALID` (CON-1.6).
pub const IDENTIFIER_FORM: &str = "id";

/// The name of the static of the common form `form`.
pub fn form_static(form: &str) -> String {
    format!("FORM_{}", form.to_uppercase())
}

/// The static of the common form `form`, whose schema is `schema`.
pub fn write_form_static(form: &str, schema: &Value) -> String {
    let failure = if form == IDENTIFIER_FORM {
        "CON_ID_INVALID"
    } else {
        "CON_VALUE_INVALID"
    };
    let body = literal(schema, failure);
    format!(
        "/// The schema of the common form `{form}`.\nstatic {}: schema::Schema = {body};\n",
        form_static(form)
    )
}

/// The static `name` of the schema `schema` of the contract `contract`.
pub fn write_contract_static(contract: &str, name: &str, schema: &Value) -> String {
    let body = literal(schema, "CON_VALUE_INVALID");
    format!("/// The schema of `{contract}`.\nstatic {name}: schema::Schema = {body};\n")
}

/// A reference to the schema `schema`: a common form, the contract itself or a literal.
fn reference(schema: &Value) -> String {
    match schema["$ref"].as_str() {
        Some("#") => "&schema::Schema::CONTRACT_ROOT".to_owned(),
        Some(target) => format!(
            "&{}",
            form_static(target.strip_prefix(FORM_REFERENCE).unwrap_or(target))
        ),
        None => format!("&{}", literal(schema, "CON_VALUE_INVALID")),
    }
}

/// The literal of the schema `schema`, whose wrong `type` or broken `pattern` is `failure`.
fn literal(schema: &Value, failure: &str) -> String {
    let object = schema.as_object().cloned().unwrap_or_default();
    let mut fields: Vec<String> = Vec::new();
    if let Some(value_type) = object.get("type").and_then(Value::as_str) {
        fields.push(format!(
            "value_type: Some(schema::ValueType::{})",
            type_variant(value_type)
        ));
    }
    fields.push(format!("failure: crate::error::ErrorCode::{failure}"));
    let accepted = closed_list(&object);
    if !accepted.is_empty() {
        fields.push(format!("accepted: {}", texts(&accepted)));
    }
    for (keyword, field) in [
        ("minLength", "min_length"),
        ("maxLength", "max_length"),
        ("minimum", "minimum"),
        ("maximum", "maximum"),
        ("maxItems", "max_items"),
    ] {
        if let Some(number) = object.get(keyword) {
            fields.push(format!("{field}: Some({})", integer_literal(number)));
        }
    }
    if let Some(pattern) = object.get("pattern").and_then(Value::as_str) {
        fields.push(format!("pattern: Some({})", pattern_function(pattern)));
    }
    if let Some(items) = object.get("items") {
        fields.push(format!("items: Some({})", reference(items)));
    }
    fields.extend(object_fields(&object));
    if let Some(alternatives) = object.get("oneOf").and_then(Value::as_array) {
        let references: Vec<String> = alternatives.iter().map(reference).collect();
        fields.push(format!("one_of: &[{}]", references.join(", ")));
    }
    format!(
        "schema::Schema {{ {}, ..schema::Schema::EMPTY }}",
        fields.join(", ")
    )
}

/// The fields of the keywords of an object: `properties`, `additionalProperties`, `required`,
/// `dependentRequired` and the conditions.
fn object_fields(object: &Map<String, Value>) -> Vec<String> {
    let mut fields = Vec::new();
    if let Some(properties) = object.get("properties").and_then(Value::as_object) {
        let entries: Vec<String> = properties
            .iter()
            .map(|(name, property)| format!("({name:?}, {})", reference(property)))
            .collect();
        fields.push(format!("properties: &[{}]", entries.join(", ")));
    }
    if object.get("additionalProperties") == Some(&Value::Bool(false)) {
        fields.push("closed: true".to_owned());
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
    let mut conditions: Vec<String> = object
        .get("allOf")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .map(condition)
        .collect();
    if object.contains_key("if") {
        conditions.push(condition(object));
    }
    if !conditions.is_empty() {
        fields.push(format!("conditions: &[{}]", conditions.join(", ")));
    }
    fields
}

/// The condition of an object holding `if`, with its `then` and `else`.
fn condition(object: &Map<String, Value>) -> String {
    let when = &object["if"];
    let values: Vec<String> = when["properties"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, property)| {
            let accepted = property.as_object().map(closed_list).unwrap_or_default();
            format!("({name:?}, {})", texts(&accepted))
        })
        .collect();
    format!(
        "schema::Condition {{ when_present: {}, when_values: &[{}], then: {}, otherwise: {} }}",
        texts(&strings(&when["required"])),
        values.join(", "),
        branch(object.get("then")),
        branch(object.get("else")),
    )
}

/// The `then` or `else` `branch`, when present.
fn branch(branch: Option<&Value>) -> String {
    let Some(branch) = branch else {
        return "None".to_owned();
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
        "Some(schema::Branch {{ required: {}, forbidden: {}, patterns: &[{}] }})",
        texts(&strings(&branch["required"])),
        texts(&strings(&branch["not"]["required"])),
        patterns.join(", ")
    )
}

/// The texts of `const` or `enum`, in their order.
fn closed_list(object: &Map<String, Value>) -> Vec<String> {
    match (object.get("const"), object.get("enum")) {
        (Some(Value::String(value)), _) => vec![value.clone()],
        (_, Some(values)) => strings(values),
        _ => Vec::new(),
    }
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
