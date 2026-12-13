//! The keys of 0.2.0 about Accipiter, the limits of use and the content of the installation:
//! the tables `accipiter` (CFG-4.2), `limits` (CFG-7.6, CFG-7.19), `language` (CFG-9.1,
//! CFG-9.2), `brand` (CFG-9.3) and `help` (CFG-9.5).

use super::spec;
use crate::duration::{Duration, DurationUnit};
use crate::key::KeyPath;
use crate::kind::{KeyDefault, KeySpec, Value, ValueKind};

/// The table of Accipiter (CFG-4).
pub(super) const ACCIPITER: &str = "accipiter";
/// The keys `accipiter` requires when it is written (CFG-1.9, rule 1).
pub(super) const ACCIPITER_REQUIRED: [&str; 1] = ["resource"];
/// The languages of DSG-9, in their order (CFG-9.1).
const LANGUAGES: [&str; 2] = ["es", "en"];
/// The formats of DSG-4.12, in their order (CFG-1.7, CFG-9.2).
const LOCALES: [&str; 10] = [
    "es-ES", "es-MX", "es-AR", "es-BO", "es-CL", "es-CO", "es-PE", "es-US", "en-US", "en-GB",
];
/// The fewest and the most typeface files of the brand (CFG-9.3).
const TYPEFACE_FILES: (u32, u32) = (2, 4);

/// A key of the kind `kind` with no default, and never required by CFG-1.3.
fn optional(table: &'static str, key: &'static str, kind: ValueKind) -> KeySpec {
    spec(KeyPath::known(table, key), kind, KeyDefault::Optional)
}

/// The text of 1 to 64 characters (CFG-1.7).
const fn text() -> ValueKind {
    ValueKind::Text { least: 1, most: 64 }
}

/// The keys of `accipiter` (CFG-4.2) and `limits` (CFG-7.6, CFG-7.19).
pub(super) fn accipiter_and_limit_keys() -> Vec<KeySpec> {
    let of = Duration::whole;
    vec![
        spec(
            KeyPath::known(ACCIPITER, "resource"),
            text(),
            KeyDefault::Required,
        ),
        spec(
            KeyPath::known("limits", "event_streams_per_session"),
            ValueKind::Integer { least: 1, most: 16 },
            KeyDefault::Constant(Value::Integer(4)),
        ),
        spec(
            KeyPath::known("limits", "capabilities_keep"),
            ValueKind::Duration {
                least: of(1, DurationUnit::Minutes),
                most: of(15, DurationUnit::Minutes),
            },
            KeyDefault::Constant(Value::Duration(of(5, DurationUnit::Minutes))),
        ),
    ]
}

/// The keys of `language` (CFG-9.1, CFG-9.2), `brand` (CFG-9.3) and `help` (CFG-9.5). The
/// brand has no default: without it, Ceyx has its own look.
pub(super) fn content_keys() -> Vec<KeySpec> {
    let (fewest_typefaces, most_typefaces) = TYPEFACE_FILES;
    vec![
        spec(
            KeyPath::known("language", "default"),
            ValueKind::Choice(&LANGUAGES),
            KeyDefault::Constant(Value::Choice(LANGUAGES[0])),
        ),
        spec(
            KeyPath::known("language", "locale"),
            ValueKind::Choice(&LOCALES),
            KeyDefault::Constant(Value::Choice(LOCALES[0])),
        ),
        optional("brand", "name", text()),
        optional("brand", "logo_light", ValueKind::Path),
        optional("brand", "logo_dark", ValueKind::Path),
        optional("brand", "color", ValueKind::Color),
        optional(
            "brand",
            "typeface",
            ValueKind::List {
                item: Box::new(ValueKind::Path),
                least: fewest_typefaces,
                most: most_typefaces,
            },
        ),
        optional("help", "address", ValueKind::HttpsAddress),
    ]
}
