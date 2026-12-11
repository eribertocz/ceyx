//! Writes the Rust items of the generated contracts: structs, enums, lists, maps and newtypes, each
//! with its documentation, its reader and its writer.

use std::fmt::Write as _;

use super::rust_types::{NODE, Pass, Rust, map_type};

/// The words Rust reserves, written `r#<word>` as field names.
const KEYWORDS: [&str; 38] = [
    "as", "async", "await", "box", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "priv", "pub", "ref", "return", "static", "struct", "trait", "true", "try",
    "type", "unsafe", "use", "where",
];

/// The variants of the tree, to complete the arms of a `oneOf`.
const NODE_VARIANTS: [&str; 5] = ["Object", "Text", "Integer", "Boolean", "List"];

/// One field of a struct.
pub struct Field {
    /// The name of the field in the schema.
    pub name: String,
    /// Its documentation.
    pub documentation: String,
    /// Its type.
    pub rust: Rust,
    /// Whether it may be absent.
    pub optional: bool,
}

/// One variant of the enum of a `oneOf`.
pub struct Variant {
    /// The name of the variant, which is also that of the variant of the tree of its type.
    pub name: String,
    /// Its documentation.
    pub documentation: String,
    /// The type it holds.
    pub rust: Rust,
}

/// The items written so far.
#[derive(Default)]
pub struct Items {
    /// The Rust source.
    pub source: String,
}

/// The Rust name of the field `name`.
fn field_name(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_owned()
    }
}

impl Items {
    /// Appends `text` to the source.
    fn push(&mut self, text: &str) {
        self.source.push_str(text);
        self.source.push('\n');
    }

    /// Writes the enum `name` of the texts `values`, in their order (ENG-3.8).
    pub fn enumeration(&mut self, name: &str, documentation: &str, values: &[String]) {
        let mut source = format!(
            "#[doc = {documentation:?}]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum {name} {{\n"
        );
        let variants: Vec<String> = values.iter().map(|value| pascal_case(value)).collect();
        for (value, variant) in values.iter().zip(&variants) {
            let _ = writeln!(
                source,
                "    #[doc = {:?}]\n    {variant},",
                format!("`{value}`.")
            );
        }
        let all: Vec<String> = variants
            .iter()
            .map(|variant| format!("Self::{variant}"))
            .collect();
        let arms: Vec<String> = values
            .iter()
            .zip(&variants)
            .map(|(value, variant)| format!("Self::{variant} => {value:?},"))
            .collect();
        let _ = write!(
            source,
            "}}\n\nimpl {name} {{\n    /// Every value, in the order of the schema.\n    pub const ALL: [Self; {}] = [{}];\n\n    /// The text of this value.\n    #[must_use]\n    pub const fn as_str(self) -> &'static str {{\n        match self {{ {} }}\n    }}\n\n    /// The value whose text is exactly `text`, or `None`.\n    #[must_use]\n    pub fn from_text(text: &str) -> Option<Self> {{\n        Self::ALL.into_iter().find(|value| value.as_str() == text)\n    }}\n\n    /// The value of `node`, or `None` when it is not one of the texts.\n    #[must_use]\n    pub fn from_node(node: &{NODE}) -> Option<Self> {{\n        match node {{\n            {NODE}::Text(text) => Self::from_text(text),\n            _ => None,\n        }}\n    }}\n\n    /// The node of this value.\n    #[must_use]\n    pub fn to_node(self) -> {NODE} {{\n        {NODE}::Text(self.as_str().to_owned())\n    }}\n}}\n",
            values.len(),
            all.join(", "),
            arms.join(" "),
        );
        self.push(&source);
    }

    /// Writes the newtype `name` of a common form held in a text, which `condition`, an
    /// expression of `text`, accepts.
    pub fn newtype(&mut self, name: &str, documentation: &str, condition: &str) {
        let parse = if condition.is_empty() {
            "Some(Self(text.to_owned()))".to_owned()
        } else {
            format!("({condition}).then(|| Self(text.to_owned()))")
        };
        let source = format!(
            "#[doc = {documentation:?}]\n#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub struct {name}(String);\n\nimpl {name} {{\n    /// The value `text`, or `None` when it does not have the form.\n    #[must_use]\n    pub fn parse(text: &str) -> Option<Self> {{\n        {parse}\n    }}\n\n    /// The text of this value.\n    #[must_use]\n    pub fn as_str(&self) -> &str {{\n        &self.0\n    }}\n\n    /// The value of `node`, or `None` when it is not a text of the form.\n    #[must_use]\n    pub fn from_node(node: &{NODE}) -> Option<Self> {{\n        match node {{\n            {NODE}::Text(text) => Self::parse(text),\n            _ => None,\n        }}\n    }}\n\n    /// The node of this value.\n    #[must_use]\n    pub fn to_node(&self) -> {NODE} {{\n        {NODE}::Text(self.0.clone())\n    }}\n}}\n"
        );
        self.push(&source);
    }

    /// Writes the struct `name` of `fields`, with the whole object as read when `kept`, and its
    /// reader and writer.
    pub fn structure(&mut self, name: &str, documentation: &str, fields: &[Field], kept: bool) {
        let mut source = format!(
            "#[doc = {documentation:?}]\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct {name} {{\n"
        );
        for field in fields {
            let rust_type = if field.optional {
                format!("Option<{}>", field.rust.name)
            } else {
                field.rust.name.clone()
            };
            let _ = writeln!(
                source,
                "    #[doc = {:?}]\n    pub {}: {rust_type},",
                field.documentation,
                field_name(&field.name)
            );
        }
        if kept {
            let _ = writeln!(
                source,
                "    /// The whole object as it was read, with the fields the schema does not name (CON-1.26).\n    pub as_read: {NODE},"
            );
        }
        source.push_str("}\n");
        self.push(&source);
        self.push(&struct_reader(name, fields, kept));
        self.push(&struct_writer(name, fields, kept));
    }

    /// Writes the reader and writer of the list `name` of `item`.
    pub fn list(&mut self, name: &str, documentation: &str, item: &Rust) {
        let snake = snake_case(name);
        let items = match item.pass {
            Pass::Value => "items.iter().copied()".to_owned(),
            Pass::Reference => "items.iter()".to_owned(),
            Pass::Dereference(dereference) => format!("items.iter().map({dereference})"),
        };
        let source = format!(
            "/// Reads {documentation}.\nfn read_{snake}(node: &{NODE}) -> Option<Vec<{item_type}>> {{\n    convert::read_list(node, {reader})\n}}\n\n/// Writes {documentation}.\nfn write_{snake}(items: &[{item_type}]) -> {NODE} {{\n    {NODE}::List({items}.map({writer}).collect())\n}}\n",
            item_type = item.name,
            reader = item.reader.as_value(),
            writer = item.writer,
        );
        self.push(&source);
    }

    /// Writes the reader and writer of the map `name` of `entry`.
    pub fn map(&mut self, name: &str, documentation: &str, entry: &Rust) {
        let snake = snake_case(name);
        let write = match entry.pass {
            Pass::Value => format!("|value| {}(*value)", entry.writer),
            Pass::Reference => entry.writer.clone(),
            Pass::Dereference(dereference) => {
                format!("|value| {}({dereference}(value))", entry.writer)
            }
        };
        let source = format!(
            "/// Reads {documentation}.\nfn read_{snake}(node: &{NODE}) -> Option<{map}> {{\n    convert::read_map(node, {reader})\n}}\n\n/// Writes {documentation}.\nfn write_{snake}(entries: &{map}) -> {NODE} {{\n    convert::map_node(entries, {write})\n}}\n",
            map = map_type(&entry.name),
            reader = entry.reader.as_value(),
        );
        self.push(&source);
    }

    /// Writes the enum `name` of a `oneOf` of `variants`, and its reader and writer.
    pub fn one_of(&mut self, name: &str, documentation: &str, variants: &[Variant]) {
        let mut source = format!(
            "#[doc = {documentation:?}]\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum {name} {{\n"
        );
        for variant in variants {
            let _ = writeln!(
                source,
                "    #[doc = {:?}]\n    {}({}),",
                variant.documentation, variant.name, variant.rust.name
            );
        }
        source.push_str("}\n");
        self.push(&source);
        self.push(&one_of_reader(name, variants));
        self.push(&one_of_writer(name, variants));
    }

    /// Writes the enum `name` of a tagged choice between two `variants`, the first when the
    /// condition `condition`, a static name and its source, holds; and its reader and writer.
    pub fn choice(
        &mut self,
        name: &str,
        documentation: &str,
        condition: (&str, &str),
        variants: &[Variant],
    ) {
        let snake = snake_case(name);
        let mut source = format!(
            "#[doc = {documentation:?}]\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum {name} {{\n"
        );
        for variant in variants {
            let _ = writeln!(
                source,
                "    #[doc = {:?}]\n    {}({}),",
                variant.documentation, variant.name, variant.rust.name
            );
        }
        let (condition_name, condition_source) = condition;
        let calls: Vec<String> = variants
            .iter()
            .map(|variant| {
                format!(
                    "{}.map({name}::{})",
                    variant.rust.reader.call("node"),
                    variant.name
                )
            })
            .collect();
        let [then, otherwise] = calls.as_slice() else {
            return;
        };
        let _ = write!(
            source,
            "}}\n\n/// The condition that chooses the form of a `{name}`.\nstatic {condition_name}: schema::Condition = {condition_source};\n\n/// Reads a `{name}`.\nfn read_{snake}(node: &{NODE}) -> Option<{name}> {{\n    if check::holds(&{condition_name}, node) {{\n        {then}\n    }} else {{\n        {otherwise}\n    }}\n}}\n"
        );
        self.push(&source);
        self.push(&one_of_writer(name, variants));
    }
}

/// The reader of the enum `name` of a `oneOf` of `variants`.
fn one_of_reader(name: &str, variants: &[Variant]) -> String {
    let snake = snake_case(name);
    let mut source = String::new();
    let _ = writeln!(
        source,
        "/// Reads the value of a `{name}`.\nfn read_{snake}(node: &{NODE}) -> Option<{name}> {{\n    match node {{"
    );
    for variant in variants {
        let call = variant.rust.reader.call("node");
        let _ = writeln!(
            source,
            "        {NODE}::{}(_) => {call}.map({name}::{}),",
            variant.name, variant.name
        );
    }
    let others: Vec<String> = NODE_VARIANTS
        .iter()
        .filter(|node_variant| {
            !variants
                .iter()
                .any(|variant| variant.name == **node_variant)
        })
        .map(|node_variant| format!("{NODE}::{node_variant}(_)"))
        .collect();
    if !others.is_empty() {
        let _ = writeln!(source, "        {} => None,", others.join(" | "));
    }
    source.push_str("    }\n}\n");
    source
}

/// The writer of the enum `name` of a `oneOf` of `variants`.
fn one_of_writer(name: &str, variants: &[Variant]) -> String {
    let snake = snake_case(name);
    let mut source = String::new();
    let _ = writeln!(
        source,
        "/// Writes a `{name}`.\nfn write_{snake}(value: &{name}) -> {NODE} {{\n    match value {{"
    );
    for variant in variants {
        let argument = if variant.rust.pass == Pass::Value {
            "*inner"
        } else {
            "inner"
        };
        let _ = writeln!(
            source,
            "        {name}::{}(inner) => {}({argument}),",
            variant.name, variant.rust.writer
        );
    }
    source.push_str("    }\n}\n");
    source
}

/// The reader of the struct `name`.
fn struct_reader(name: &str, fields: &[Field], kept: bool) -> String {
    let snake = snake_case(name);
    let mut source =
        format!("/// Reads a `{name}`.\nfn read_{snake}(node: &{NODE}) -> Option<{name}> {{\n");
    if fields.is_empty() {
        source.push_str("    convert::object(node)?;\n");
    } else {
        source.push_str("    let fields = convert::object(node)?;\n");
    }
    let _ = writeln!(source, "    Some({name} {{");
    for field in fields {
        let reader = field.rust.reader.as_value();
        let read = if field.optional {
            format!(
                "convert::optional(fields, {:?}, {reader}).ok()?",
                field.name
            )
        } else {
            format!("convert::required(fields, {:?}, {reader})?", field.name)
        };
        let _ = writeln!(source, "        {}: {read},", field_name(&field.name));
    }
    if kept {
        source.push_str("        as_read: node.clone(),\n");
    }
    source.push_str("    })\n}\n");
    source
}

/// The writer of the struct `name`.
fn struct_writer(name: &str, fields: &[Field], kept: bool) -> String {
    let snake = snake_case(name);
    let entries: Vec<String> = fields
        .iter()
        .map(|field| {
            let access = format!("value.{}", field_name(&field.name));
            let writer = &field.rust.writer;
            let written = match (field.optional, field.rust.pass) {
                (false, Pass::Value) => format!("Some({writer}({access}))"),
                (false, _) => format!("Some({writer}(&{access}))"),
                (true, Pass::Value) => format!("{access}.map({writer})"),
                (true, Pass::Reference) => format!("{access}.as_ref().map({writer})"),
                (true, Pass::Dereference(_)) => format!("{access}.as_deref().map({writer})"),
            };
            format!("        ({:?}, {written}),", field.name)
        })
        .collect();
    let build = if kept {
        "convert::kept_object_node(&value.as_read, vec![".to_owned()
    } else {
        "convert::object_node(vec![".to_owned()
    };
    format!(
        "/// Writes a `{name}`.\nfn write_{snake}(value: &{name}) -> {NODE} {{\n    {build}\n{}\n    ])\n}}\n",
        entries.join("\n")
    )
}

/// `text` in `PascalCase`: each run of letters and digits with its first letter in upper case
/// and the rest in lower case; a name that starts with a digit starts with `Value`.
pub fn pascal_case(text: &str) -> String {
    let mut name: String = text
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let lower = word.to_ascii_lowercase();
            let mut characters = lower.chars();
            characters.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + characters.as_str()
            })
        })
        .collect();
    if name
        .chars()
        .next()
        .is_none_or(|first| first.is_ascii_digit())
    {
        name.insert_str(0, "Value");
    }
    name
}

/// `name`, in `PascalCase`, in `snake_case`.
pub fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for character in name.chars() {
        if character.is_ascii_uppercase() && !snake.is_empty() {
            snake.push('_');
        }
        snake.push(character.to_ascii_lowercase());
    }
    snake
}
