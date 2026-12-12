//! The check of a contract schema against the closed subset of JSON Schema of CON-1.26: the
//! table of keywords with the form each accepts, and the table of patterns. No I/O: the build
//! script passes the text of each file, and a test of the crate runs the same check.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

#[path = "check_tables.rs"]
mod tables;
#[path = "check_text.rs"]
mod text;

pub use tables::{
    IDENTIFIER_FAILURE_FORMS, PATTERNS, RAW_IDENTIFIER_KEYWORDS, VALUES_FORM, VALUES_KEYWORD,
};
use tables::{
    Place, TYPES, combinations, dependencies_valid, field_name, is_identifier_names, names_of,
    required_keywords,
};

/// The file of the common forms (CON-1.23).
pub const COMMON_FILE: &str = "common.schema.json";

/// The end of the name of every schema file; the rest is the name of its contract.
pub const SCHEMA_SUFFIX: &str = ".schema.json";

/// The start of a `$ref` to a common form; the rest is the name of the form.
pub const FORM_REFERENCE: &str = "common.schema.json#/$defs/";

/// The start of a `$ref` to an entry of the `$defs` of the same schema.
pub const LOCAL_REFERENCE: &str = "#/$defs/";

/// What a schema may name outside itself.
pub struct Known {
    /// The names of `ContractName`, such as `ceyx.step`.
    pub contracts: Vec<String>,
    /// The contracts that have a schema file, which a `$ref` may name.
    pub schemas: Vec<String>,
    /// The common forms, each with its `type`.
    pub forms: BTreeMap<String, String>,
    /// The codes of the registry of class `invalid_document`, which `x-ceyx-code` may give.
    pub codes: Vec<String>,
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
    check_text(text, (common, (!common).then_some(contract)), known)
}

/// The schema of a test schema, which names no contract, whose text is `text`, or why it is
/// refused (CON-1.26).
///
/// # Errors
///
/// As [`check_schema`], but for the name of the file.
pub fn check_sample(text: &str, known: &Known) -> Result<Value, Refusal> {
    check_text(text, (false, None), known)
}

/// The schema whose text is `text`, or why it is refused; `file` tells whether it is the file
/// of the common forms, and names its contract when it is the file of one.
fn check_text(text: &str, file: (bool, Option<&str>), known: &Known) -> Result<Value, Refusal> {
    let schema: Value = serde_json::from_str(text)
        .map_err(|error| refuse("", &format!("the schema is not valid JSON: {error}")))?;
    if let Some(pointer) = text::repeated_name(text) {
        return Err(refuse(
            &pointer,
            "a property name is repeated in its object",
        ));
    }
    let (common, own) = file;
    let checker = Checker {
        common,
        own,
        known,
        root: &schema,
    };
    checker.schema(&schema, "", Place::Root, &[])?;
    Ok(schema)
}

/// The check of one file.
struct Checker<'known> {
    /// Whether the file is `common.schema.json`.
    common: bool,
    /// The contract of the file, which names itself only by `#`.
    own: Option<&'known str>,
    /// What the schema may name outside itself.
    known: &'known Known,
    /// The whole schema, whose `$defs` a `$ref` may name.
    root: &'known Value,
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
        if place.allows(VALUES_KEYWORD) && object.contains_key(VALUES_KEYWORD) && object.len() > 1 {
            return Err(refuse(
                &child(pointer, VALUES_KEYWORD),
                "`x-ceyx-values` stands alone in its schema",
            ));
        }
        if let Some(reference) = object.get("$ref") {
            return self.reference(reference, object, pointer, place);
        }
        let fields: Vec<String> = if place.is_value() {
            self.fields_of(object)
        } else {
            outer.to_vec()
        };
        for (keyword, inner) in object {
            let at = child(pointer, keyword);
            if !place.allows(keyword) {
                return Err(refuse(
                    &at,
                    "a keyword the table of CON-1.26 does not accept here",
                ));
            }
            self.keyword(keyword, inner, &at, place, &fields)?;
        }
        required_keywords(object, pointer, place)?;
        combinations(object, pointer)
    }

    /// The fields of the object schema `object`: its `properties`, and those of the `$defs`
    /// entries its `then` and `else` name, the forms of a tagged choice.
    fn fields_of(&self, object: &Map<String, Value>) -> Vec<String> {
        let mut schemas = vec![object];
        let conditions = object
            .get("allOf")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .chain(std::iter::once(object))
            .flat_map(|condition| [condition.get("then"), condition.get("else")])
            .flatten()
            .filter_map(|branch| branch["$ref"].as_str()?.strip_prefix(LOCAL_REFERENCE))
            .filter_map(|entry| self.root.get("$defs")?.get(entry)?.as_object());
        schemas.extend(conditions);
        schemas
            .into_iter()
            .filter_map(|schema| schema.get("properties").and_then(Value::as_object))
            .flat_map(|properties| properties.keys().cloned())
            .collect()
    }

    /// Checks a `$ref`: alone, to a schema that exists: a common form, an entry of `$defs`, `#`
    /// in a contract, or another contract.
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
        if !place.allows_reference() {
            return Err(refuse(&at, "`$ref` is not accepted here"));
        }
        if self
            .target_type(reference.as_str().unwrap_or_default())
            .is_some()
        {
            Ok(())
        } else {
            Err(refuse(
                &at,
                "`$ref` names a schema or a `$defs` entry that does not exist",
            ))
        }
    }

    /// The `type` of the schema `target` names, or `None` when it names none that exists; a
    /// schema without `type` has the empty type.
    fn target_type(&self, target: &str) -> Option<&str> {
        if let Some(form) = target.strip_prefix(FORM_REFERENCE) {
            return self.known.forms.get(form).map(String::as_str);
        }
        if let Some(name) = target.strip_prefix(LOCAL_REFERENCE) {
            let entry = self.root.get("$defs")?.get(name)?;
            return Some(entry["type"].as_str().unwrap_or_default());
        }
        if target == "#" {
            return (!self.common).then_some("object");
        }
        let contract = target.strip_suffix(SCHEMA_SUFFIX)?;
        let exists = self.known.schemas.iter().any(|name| name == contract);
        let other = self.own != Some(contract);
        (!self.common && exists && other).then_some("object")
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
            "$schema" | "$id" | "title" => inner.is_string(),
            "const" => inner.is_string() || inner.is_boolean(),
            "$defs" if inner.is_object() => return self.each_schema(inner, at, Place::Form, &[]),
            "type" => inner.as_str().is_some_and(|name| TYPES.contains(&name)),
            "properties" => return self.properties(inner, at, place, fields),
            "additionalProperties" if inner.is_object() => {
                return self.schema(inner, at, Place::Inner, &[]);
            }
            "additionalProperties" => inner == &Value::Bool(false),
            "propertyNames" => is_identifier_names(inner),
            "required" => names_of(inner, fields, place == Place::Negation),
            "enum" => inner
                .as_array()
                .is_some_and(|values| !values.is_empty() && values.iter().all(Value::is_string)),
            "minLength" | "maxLength" | "maxItems" | "minItems" | "minProperties"
            | "maxProperties" => inner.is_u64(),
            "x-ceyx-code" => inner
                .as_str()
                .is_some_and(|code| self.known.codes.iter().any(|known| known == code)),
            "minimum" | "maximum" => inner.is_i64(),
            "items" => return self.schema(inner, at, Place::Inner, &[]),
            "pattern" => inner
                .as_str()
                .is_some_and(|text| PATTERNS.iter().any(|(pattern, _)| *pattern == text)),
            "oneOf" if inner.is_array() => return self.one_of(inner, at),
            "allOf" if inner.is_array() => {
                return self.each_schema(inner, at, Place::Condition, fields);
            }
            "if" => return self.schema(inner, at, Place::When, fields),
            "then" | "else" => return self.schema(inner, at, Place::Branch, fields),
            "not" => return self.schema(inner, at, Place::Negation, fields),
            "dependentRequired" => dependencies_valid(inner, fields),
            VALUES_KEYWORD => inner.as_str() == Some(VALUES_FORM),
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

    /// Checks `properties`: each a schema of the kind its place gives, and each field of a value
    /// a name a Rust identifier can write.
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
            if kind == Place::Inner {
                field_name(name, &child(at, name))?;
            }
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

    /// The `type` of `schema`, its own or that of the schema its `$ref` names.
    fn type_of<'value>(&'value self, schema: &'value Value) -> Option<&'value str> {
        match schema["$ref"].as_str() {
            Some(target) => self.target_type(target).filter(|name| !name.is_empty()),
            None => schema["type"].as_str(),
        }
    }
}
