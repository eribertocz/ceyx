//! The check of a contract schema against the closed subset of JSON Schema of CON-1.26: the
//! table of keywords with the form each accepts, and the table of patterns. No I/O: the build
//! script passes the text of each file, and a test of the crate runs the same check.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

#[path = "check_tables.rs"]
mod tables;

pub use tables::PATTERNS;
use tables::{Place, TYPES};

/// The file of the common forms (CON-1.23), which alone holds `$defs`.
pub const COMMON_FILE: &str = "common.schema.json";

/// The end of the name of every schema file; the rest is the name of its contract.
pub const SCHEMA_SUFFIX: &str = ".schema.json";

/// The start of a `$ref` to a common form; the rest is the name of the form.
pub const FORM_REFERENCE: &str = "common.schema.json#/$defs/";

/// What a schema may name outside itself.
pub struct Known {
    /// The names of `ContractName`, such as `ceyx.step`.
    pub contracts: Vec<String>,
    /// The common forms, each with its `type`.
    pub forms: BTreeMap<String, String>,
}

/// Why a schema is refused: the JSON Pointer of the keyword and what is refused.
pub struct Refusal {
    /// The JSON Pointer of the keyword in the file.
    pub pointer: String,
    /// What is refused.
    pub reason: String,
}

/// The refusal at `pointer` for `reason`.
fn refuse(pointer: &str, reason: &str) -> Refusal {
    Refusal {
        pointer: pointer.to_owned(),
        reason: reason.to_owned(),
    }
}

/// The pointer `pointer` followed by the step `name`, escaped as RFC 6901 says.
pub fn child(pointer: &str, name: &str) -> String {
    format!("{pointer}/{}", name.replace('~', "~0").replace('/', "~1"))
}

/// The common forms of `common`, the value of `common.schema.json`, each with its `type`.
pub fn form_types(common: &Value) -> BTreeMap<String, String> {
    common["$defs"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(name, form)| Some((name.clone(), form["type"].as_str()?.to_owned())))
        .collect()
}

/// The schema of the file `file_name` whose text is `text`, or why it is refused (CON-1.26).
///
/// # Errors
///
/// The refusal names the keyword and what is refused: text that is not JSON, a file that names
/// no contract, a keyword outside the table, a form a keyword does not accept, or a pattern
/// outside the table of patterns.
pub fn check_schema(file_name: &str, text: &str, known: &Known) -> Result<Value, Refusal> {
    let common = file_name == COMMON_FILE;
    let contract = file_name.strip_suffix(SCHEMA_SUFFIX).unwrap_or(file_name);
    if !common && !known.contracts.iter().any(|name| name == contract) {
        return Err(refuse("", "the file names no contract of `ContractName`"));
    }
    let schema: Value = serde_json::from_str(text)
        .map_err(|error| refuse("", &format!("the schema is not valid JSON: {error}")))?;
    let checker = Checker { common, known };
    checker.schema(&schema, "", Place::Root, &[])?;
    Ok(schema)
}

/// The check of one file.
struct Checker<'known> {
    /// Whether the file is `common.schema.json`.
    common: bool,
    /// What the schema may name outside itself.
    known: &'known Known,
}

impl Checker<'_> {
    /// Checks the schema `value` at `pointer`, written at `place`; `outer` are the properties
    /// of the object an `if`, `then`, `else` or `not` speaks of.
    fn schema(
        &self,
        value: &Value,
        pointer: &str,
        place: Place,
        outer: &[String],
    ) -> Result<(), Refusal> {
        let object = value
            .as_object()
            .ok_or_else(|| refuse(pointer, "a schema is an object"))?;
        if let Some(reference) = object.get("$ref") {
            return self.reference(reference, object, pointer, place);
        }
        let fields: Vec<String> = if place.is_value() {
            object
                .get("properties")
                .and_then(Value::as_object)
                .map(|properties| properties.keys().cloned().collect())
                .unwrap_or_default()
        } else {
            outer.to_vec()
        };
        for (keyword, inner) in object {
            let at = child(pointer, keyword);
            if !place.allows(keyword, self.common) {
                return Err(refuse(
                    &at,
                    "a keyword the table of CON-1.26 does not accept here",
                ));
            }
            self.keyword(keyword, inner, &at, place, &fields)?;
        }
        required_keywords(object, pointer, place)
    }

    /// Checks a `$ref`: alone, to `#` in a contract or to a common form.
    fn reference(
        &self,
        reference: &Value,
        object: &Map<String, Value>,
        pointer: &str,
        place: Place,
    ) -> Result<(), Refusal> {
        let at = child(pointer, "$ref");
        if object.len() != 1 {
            return Err(refuse(&at, "`$ref` is alone, with no other keyword"));
        }
        if place != Place::Inner {
            return Err(refuse(
                &at,
                "`$ref` is only the schema of a value inside another",
            ));
        }
        let target = reference.as_str().unwrap_or_default();
        let to_form = target
            .strip_prefix(FORM_REFERENCE)
            .is_some_and(|form| self.known.forms.contains_key(form));
        if to_form || (target == "#" && !self.common) {
            Ok(())
        } else {
            Err(refuse(&at, "`$ref` names a common form or `#`"))
        }
    }

    /// Checks the keyword `keyword` of value `inner`, at `at`, in a schema at `place` whose
    /// fields are `fields`.
    fn keyword(
        &self,
        keyword: &str,
        inner: &Value,
        at: &str,
        place: Place,
        fields: &[String],
    ) -> Result<(), Refusal> {
        let accepted = match keyword {
            "$schema" | "$id" | "title" | "const" => inner.is_string(),
            "$defs" => return self.each_schema(inner, at, Place::Form, &[]),
            "type" => inner.as_str().is_some_and(|name| TYPES.contains(&name)),
            "properties" => return self.properties(inner, at, place, fields),
            "additionalProperties" => inner == &Value::Bool(false),
            "required" => names_of(inner, fields, place == Place::Negation),
            "enum" => inner
                .as_array()
                .is_some_and(|values| !values.is_empty() && values.iter().all(Value::is_string)),
            "minLength" | "maxLength" | "maxItems" => inner.is_u64(),
            "minimum" | "maximum" => inner.is_i64(),
            "items" => return self.schema(inner, at, Place::Inner, &[]),
            "pattern" => inner
                .as_str()
                .is_some_and(|text| PATTERNS.iter().any(|(pattern, _)| *pattern == text)),
            "oneOf" => return self.one_of(inner, at),
            "allOf" => return self.each_schema(inner, at, Place::Condition, fields),
            "if" => return self.schema(inner, at, Place::When, fields),
            "then" | "else" => return self.schema(inner, at, Place::Branch, fields),
            "not" => return self.schema(inner, at, Place::Negation, fields),
            "dependentRequired" => dependencies_valid(inner, fields),
            _ => false,
        };
        if accepted {
            Ok(())
        } else {
            Err(refuse(
                at,
                "a form of the keyword the table of CON-1.26 does not accept",
            ))
        }
    }

    /// Checks `properties`: each a schema of the kind its place gives.
    fn properties(
        &self,
        inner: &Value,
        at: &str,
        place: Place,
        fields: &[String],
    ) -> Result<(), Refusal> {
        let kind = match place {
            Place::When => Place::WhenProperty,
            Place::Branch => Place::BranchProperty,
            _ => Place::Inner,
        };
        let properties = inner
            .as_object()
            .ok_or_else(|| refuse(at, "`properties` is an object"))?;
        for (name, schema) in properties {
            if kind != Place::Inner && !fields.contains(name) {
                return Err(refuse(
                    &child(at, name),
                    "a condition names a property of its object",
                ));
            }
            self.schema(schema, &child(at, name), kind, fields)?;
        }
        Ok(())
    }

    /// Checks every schema of `inner`, an object for `$defs` or a list for `allOf`.
    fn each_schema(
        &self,
        inner: &Value,
        at: &str,
        place: Place,
        fields: &[String],
    ) -> Result<(), Refusal> {
        let schemas: Vec<(String, &Value)> = match inner {
            Value::Object(map) => map
                .iter()
                .map(|(name, value)| (name.clone(), value))
                .collect(),
            Value::Array(list) if !list.is_empty() => list
                .iter()
                .enumerate()
                .map(|(index, value)| (index.to_string(), value))
                .collect(),
            _ => return Err(refuse(at, "a list or an object of schemas")),
        };
        for (step, schema) in schemas {
            self.schema(schema, &child(at, &step), place, fields)?;
        }
        Ok(())
    }

    /// Checks `oneOf`: schemas each of a different `type`.
    fn one_of(&self, inner: &Value, at: &str) -> Result<(), Refusal> {
        self.each_schema(inner, at, Place::Inner, &[])?;
        let mut types: Vec<&str> = Vec::new();
        for alternative in inner.as_array().into_iter().flatten() {
            let value_type = self.type_of(alternative);
            if value_type.is_none_or(|value_type| types.contains(&value_type)) {
                return Err(refuse(
                    at,
                    "the schemas of `oneOf` are each of a different `type`",
                ));
            }
            types.extend(value_type);
        }
        Ok(())
    }

    /// The `type` of `schema`, its own or that of the form or contract its `$ref` names.
    fn type_of<'value>(&'value self, schema: &'value Value) -> Option<&'value str> {
        match schema["$ref"].as_str() {
            Some("#") => Some("object"),
            Some(reference) => {
                let form = reference.strip_prefix(FORM_REFERENCE)?;
                self.known.forms.get(form).map(String::as_str)
            }
            None => schema["type"].as_str(),
        }
    }
}

/// Refuses an object that lacks what its place needs: a `then` or an `else` without `if`, an
/// item of `allOf` without `if` or without `then` and `else`, a property of an `if` without
/// `const` or `enum`, a `not` without `required`.
fn required_keywords(
    object: &Map<String, Value>,
    pointer: &str,
    place: Place,
) -> Result<(), Refusal> {
    let has = |keyword: &str| object.contains_key(keyword);
    for keyword in ["then", "else"] {
        if has(keyword) && !has("if") {
            return Err(refuse(
                &child(pointer, keyword),
                "`then` and `else` go with `if`",
            ));
        }
    }
    let lacking = match place {
        Place::Condition if !has("if") || !(has("then") || has("else")) => {
            Some("an item of `allOf` holds `if` with `then`, `else` or both")
        }
        Place::WhenProperty if !(has("const") || has("enum")) => {
            Some("a property of `if` holds `const` or `enum`")
        }
        Place::Negation if !has("required") => Some("`not` holds `required`"),
        _ => None,
    };
    lacking.map_or(Ok(()), |reason| Err(refuse(pointer, reason)))
}

/// Whether `inner` is a list of names of `fields`, of exactly one name when `one`.
fn names_of(inner: &Value, fields: &[String], one: bool) -> bool {
    inner.as_array().is_some_and(|names| {
        (!one || names.len() == 1)
            && names.iter().all(|name| {
                name.as_str()
                    .is_some_and(|name| fields.iter().any(|field| field == name))
            })
    })
}

/// Whether `inner` maps names of `fields` to lists of names of `fields`.
fn dependencies_valid(inner: &Value, fields: &[String]) -> bool {
    inner.as_object().is_some_and(|dependencies| {
        dependencies
            .iter()
            .all(|(name, needed)| fields.contains(name) && names_of(needed, fields, false))
    })
}
