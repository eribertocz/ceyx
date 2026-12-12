//! Generates the error registry from `spec/reference/error-codes.md` (ERR-1.2): one static
//! table with one row per code, in the order of the file, and one constant per code on the
//! type of its kind. Writes `$OUT_DIR/error_codes.rs`; a row it cannot read fails the build,
//! naming the line.
//!
//! Then generates the contracts from `contracts/schemas/` (CON-1.11, CON-1.26), in the modules
//! of `build/`: writes `$OUT_DIR/contracts.rs`; a schema outside the closed subset of JSON
//! Schema fails the build, naming the file and the keyword.

#[path = "build/check.rs"]
mod check;
#[path = "build/contracts.rs"]
mod contracts;
#[path = "build/names.rs"]
mod names;
#[path = "build/references.rs"]
mod references;
#[path = "build/rust_items.rs"]
mod rust_items;
#[path = "build/rust_shapes.rs"]
mod rust_shapes;
#[path = "build/rust_types.rs"]
mod rust_types;
#[path = "build/schema_static.rs"]
mod schema_static;
#[path = "build/source.rs"]
mod source;

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// The registry, from the folder of this crate.
const REGISTRY_PATH: &str = "../../spec/reference/error-codes.md";

/// The start of every row of the registry.
const ROW_START: &str = "| `CYX_";

/// The prefix every code starts with, left out of the name of its constant.
const CODE_PREFIX: &str = "CYX_";

/// The classes of ERR-2.3: their name in the registry and their variant of `ErrorClass`.
const CLASSES: [(&str, &str); 14] = [
    ("invalid_document", "InvalidDocument"),
    ("not_signed_in", "NotSignedIn"),
    ("not_allowed", "NotAllowed"),
    ("not_found", "NotFound"),
    ("conflict", "Conflict"),
    ("model_changed", "ModelChanged"),
    ("limit", "Limit"),
    ("too_many_requests", "TooManyRequests"),
    ("timeout", "Timeout"),
    ("cancelled", "Cancelled"),
    ("unavailable", "Unavailable"),
    ("receipt_invalid", "ReceiptInvalid"),
    ("not_yet_available", "NotYetAvailable"),
    ("internal", "Internal"),
];

/// The severities of a finding: their Class cell and their variant of `FindingSeverity`.
const SEVERITIES: [(&str, &str); 3] = [
    ("finding: blocks", "Blocks"),
    ("finding: warning", "Warning"),
    ("finding: advice", "Advice"),
];

/// The class of the codes `x-ceyx-code` may give (CON-1.26), as the Rust path of its variant.
const INVALID_DOCUMENT: &str = "ErrorClass::InvalidDocument";

/// The classes whose codes always carry a wait (ERR-2.2).
const RETRY_AFTER_CLASSES: [&str; 2] = ["too_many_requests", "unavailable"];

/// The kind of a code, which decides its type.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `ErrorCode`.
    Error,
    /// `RetryAfterErrorCode`.
    RetryAfter,
    /// `FindingCode`.
    Finding,
}

impl Kind {
    /// Every kind, in the order the constants are written.
    const ALL: [Self; 3] = [Self::Error, Self::RetryAfter, Self::Finding];

    /// The name of the type of the code, which is also the variant of `RegistryRow`.
    fn type_name(self) -> &'static str {
        match self {
            Self::Error => "ErrorCode",
            Self::RetryAfter => "RetryAfterErrorCode",
            Self::Finding => "FindingCode",
        }
    }

    /// The variant of `RegistryRow` that holds a code of this kind.
    fn row_variant(self) -> &'static str {
        match self {
            Self::Error => "Error",
            Self::RetryAfter => "RetryAfter",
            Self::Finding => "Finding",
        }
    }
}

/// One row of the registry.
struct Row {
    /// The code, `CYX_…`.
    code: String,
    /// The kind of the code.
    kind: Kind,
    /// The class or severity, as the Rust path of its variant.
    kind_value: String,
    /// The When cell.
    when: String,
    /// The fixed English message.
    message: String,
    /// The rule identifiers of the Rule cell.
    rules: Vec<String>,
}

fn main() -> ExitCode {
    println!("cargo::rustc-check-cfg=cfg({})", contracts::MAPS_CFG);
    println!("cargo::rustc-check-cfg=cfg({})", contracts::VALUES_CFG);
    let codes = match generate() {
        Ok(codes) => codes,
        Err(failure) => {
            eprintln!("error registry: {failure}");
            return ExitCode::FAILURE;
        }
    };
    match generate_contracts(codes) {
        Ok(()) => ExitCode::SUCCESS,
        Err(line) => {
            eprintln!("{line}");
            ExitCode::FAILURE
        }
    }
}

/// Generates the contracts from their schemas, into `$OUT_DIR/contracts.rs`; `codes` are the
/// codes of class `invalid_document`, which `x-ceyx-code` may give.
fn generate_contracts(codes: Vec<String>) -> Result<(), String> {
    let manifest = env::var("CARGO_MANIFEST_DIR").map_err(|error| error.to_string())?;
    let output = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    contracts::generate(&PathBuf::from(manifest), &PathBuf::from(output), codes)
}

/// Reads the registry and writes the generated source; answers the codes of class
/// `invalid_document`.
fn generate() -> Result<Vec<String>, String> {
    let manifest = env::var("CARGO_MANIFEST_DIR").map_err(|error| error.to_string())?;
    let output = env::var("OUT_DIR").map_err(|error| error.to_string())?;
    let path = PathBuf::from(manifest).join(REGISTRY_PATH);
    println!("cargo::rerun-if-changed={}", path.display());
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let rows = read_rows(&text)?;
    let source = write_source(&rows).map_err(|error| error.to_string())?;
    let target = PathBuf::from(output).join("error_codes.rs");
    fs::write(&target, source).map_err(|error| format!("{}: {error}", target.display()))?;
    Ok(rows
        .into_iter()
        .filter(|row| row.kind_value == INVALID_DOCUMENT)
        .map(|row| row.code)
        .collect())
}

/// Reads every row of the registry, refusing a malformed row or a code given twice.
fn read_rows(text: &str) -> Result<Vec<Row>, String> {
    let mut rows: Vec<Row> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if !line.starts_with(ROW_START) {
            continue;
        }
        let row =
            read_row(line).map_err(|reason| format!("line {}: {reason}: {line}", index + 1))?;
        if rows.iter().any(|known| known.code == row.code) {
            return Err(format!(
                "line {}: the code appears twice: {line}",
                index + 1
            ));
        }
        rows.push(row);
    }
    Ok(rows)
}

/// Reads one row: Code, Class, When, Message, Rule, Defined in.
fn read_row(line: &str) -> Result<Row, String> {
    let inner = line
        .strip_prefix('|')
        .and_then(|rest| rest.strip_suffix('|'))
        .ok_or("a row starts and ends with `|`")?;
    let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
    let [code, class, when, message, rule, _defined_in] = cells[..] else {
        return Err(format!("a row has 6 cells, not {}", cells.len()));
    };
    let code = in_backticks(code).ok_or("the code is not in backticks")?;
    let is_code = code.len() > CODE_PREFIX.len()
        && code.starts_with(CODE_PREFIX)
        && code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_');
    if !is_code {
        return Err(format!("`{code}` is not a code"));
    }
    if message.is_empty() {
        return Err("the message is empty".to_owned());
    }
    let (kind, kind_value) = read_kind(class)?;
    Ok(Row {
        code: code.to_owned(),
        kind,
        kind_value,
        when: when.to_owned(),
        message: message.to_owned(),
        rules: rule.split(", ").map(str::to_owned).collect(),
    })
}

/// The text between the backticks of `cell`, when the cell is one item in backticks.
fn in_backticks(cell: &str) -> Option<&str> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.is_empty() && !inner.contains('`')).then_some(inner)
}

/// Reads the Class cell: a class of ERR-2.3 in backticks, or the severity of a finding.
fn read_kind(cell: &str) -> Result<(Kind, String), String> {
    if let Some((_, variant)) = SEVERITIES.iter().find(|(name, _)| *name == cell) {
        return Ok((Kind::Finding, format!("FindingSeverity::{variant}")));
    }
    let name = in_backticks(cell).ok_or_else(|| format!("`{cell}` is not a class"))?;
    let (_, variant) = CLASSES
        .iter()
        .find(|(class, _)| *class == name)
        .ok_or_else(|| format!("`{name}` is not a class of ERR-2.3"))?;
    let kind = if RETRY_AFTER_CLASSES.contains(&name) {
        Kind::RetryAfter
    } else {
        Kind::Error
    };
    Ok((kind, format!("ErrorClass::{variant}")))
}

/// The name of the constant of a code: the code without `CYX_`.
fn constant_name(code: &str) -> &str {
    code.strip_prefix(CODE_PREFIX).unwrap_or(code)
}

/// Writes the table and the constants of every kind.
fn write_source(rows: &[Row]) -> Result<String, std::fmt::Error> {
    let mut source = String::new();
    writeln!(
        source,
        "/// Every row of the registry, in the order of the file."
    )?;
    writeln!(
        source,
        "pub(super) static REGISTRY: [RegistryRow; {}] = [",
        rows.len()
    )?;
    for row in rows {
        let (variant, type_name) = (row.kind.row_variant(), row.kind.type_name());
        let name = constant_name(&row.code);
        writeln!(source, "    RegistryRow::{variant}({type_name}::{name}),")?;
    }
    writeln!(source, "];")?;
    for kind in Kind::ALL {
        write_constants(&mut source, kind, rows)?;
    }
    Ok(source)
}

/// Writes one constant per code of `kind`, and `ALL`, in the order of the file.
fn write_constants(source: &mut String, kind: Kind, rows: &[Row]) -> std::fmt::Result {
    let of_kind: Vec<&Row> = rows.iter().filter(|row| row.kind == kind).collect();
    writeln!(source, "impl {} {{", kind.type_name())?;
    for row in &of_kind {
        let documentation = format!("`{}`: {}", row.code, row.when);
        let rules: Vec<String> = row.rules.iter().map(|rule| format!("{rule:?}")).collect();
        writeln!(source, "    #[doc = {documentation:?}]")?;
        writeln!(
            source,
            "    pub const {}: Self = Self(&RegistryEntry {{ code: {:?}, kind: {}, message: {:?}, rules: &[{}] }});",
            constant_name(&row.code),
            row.code,
            row.kind_value,
            row.message,
            rules.join(", "),
        )?;
    }
    writeln!(
        source,
        "    /// Every code of this type, in the order of the registry."
    )?;
    let names: Vec<String> = of_kind
        .iter()
        .map(|row| format!("Self::{}", constant_name(&row.code)))
        .collect();
    writeln!(
        source,
        "    pub const ALL: &'static [Self] = &[{}];",
        names.join(", ")
    )?;
    writeln!(source, "}}")
}
