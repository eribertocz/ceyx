//! `ceyx schema`: the schemas of this version in one canonical JSON object (ADM-7.7).

use ceyx_configuration::{Registry, schema_text};
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, canonical_bytes, read_json_object,
};

use crate::lines::{LastLine, Lines, OutputBroken, Step};
use crate::status::ExitStatus;

include!(concat!(env!("OUT_DIR"), "/schema_files.rs"));

/// The name of the member that holds the schema of the configuration (ADM-7.7).
const CONFIGURATION_SCHEMA: &str = "ceyx.config.schema.json";

/// The largest schema read, in bytes: well above every schema of this version.
const LARGEST_SCHEMA: u64 = 16 * 1024 * 1024;

/// The deepest schema read: the greatest depth of CON-1.13.
const DEEPEST_SCHEMA: u32 = 100;

/// A schema that cannot be read as a JSON object: a defect of the build.
struct SchemaUnreadable;

/// Runs `ceyx schema`: the schemas of `contracts/schemas/` embedded at build time and the
/// schema of `registry` (ADM-7.8).
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn schema(
    registry: &Registry,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    print_schemas(SCHEMA_FILES, registry, lines)
}

/// Prints one canonical object whose members are `files`, each read as a JSON object under
/// its name, and `ceyx.config.schema.json`, the schema of `registry`, then one line feed.
/// A file that cannot be read prints `FAIL schema CYX_INTERNAL` and `not run` instead.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn print_schemas(
    files: &[(&str, &[u8])],
    registry: &Registry,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let Ok(document) = schemas_object(files, registry) else {
        lines.internal(Step::Schema)?;
        lines.last(LastLine::NotRun)?;
        return Ok(ExitStatus::CouldNotRun);
    };
    lines.bytes(&canonical_bytes(&document))?;
    lines.text("\n")?;
    Ok(ExitStatus::Passed)
}

/// The object of `files` and the schema of `registry`.
///
/// # Errors
///
/// [`SchemaUnreadable`] when a file or the schema of `registry` is not a JSON object that
/// strict reading accepts.
fn schemas_object(files: &[(&str, &[u8])], registry: &Registry) -> Result<Node, SchemaUnreadable> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(LARGEST_SCHEMA).ok_or(SchemaUnreadable)?,
        depth: MaxDepth::new(DEEPEST_SCHEMA).ok_or(SchemaUnreadable)?,
    };
    let read = |bytes: &[u8]| read_json_object(bytes, limits).map_err(|_| SchemaUnreadable);
    let mut members = files
        .iter()
        .map(|(name, bytes)| Ok(((*name).to_owned(), read(bytes)?)))
        .collect::<Result<Vec<_>, _>>()?;
    members.push((
        CONFIGURATION_SCHEMA.to_owned(),
        read(schema_text(registry).as_bytes())?,
    ));
    Ok(Node::Object(members))
}
