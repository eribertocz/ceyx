//! The register of the names the generator gives to the items of one schema (CON-1.26): two
//! parts of a schema that would give the generated code one name fail the build, with both
//! JSON Pointers, before any Rust is written. A clash is refused, never resolved.

use std::collections::BTreeMap;

use super::check::Refusal;
use super::rust_items::snake_case;

/// The items the generator writes under one name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Generated {
    /// A type alone: the enum of a `const` or an `enum`.
    Type,
    /// The functions `read_<snake>` and `write_<snake>` alone: a list or a map.
    Functions,
    /// A type and its functions: a struct, a `oneOf` or a tagged choice.
    TypeAndFunctions,
}

/// Every generated name of one schema, with the JSON Pointer of the part that gave it.
#[derive(Default)]
pub struct Names {
    /// The Rust item name (a type, or the reader of a type, a list or a map), to the pointer of
    /// its part.
    kept: BTreeMap<String, String>,
}

impl Names {
    /// Keeps the items `generated` of the name `name`, given by the part at `pointer`.
    ///
    /// # Errors
    ///
    /// The refusal at `pointer` when one of these items is already kept for another pointer.
    pub fn claim(
        &mut self,
        name: &str,
        pointer: &str,
        generated: Generated,
    ) -> Result<(), Refusal> {
        let items = match generated {
            Generated::Type => vec![name.to_owned()],
            Generated::Functions => vec![reader_of(name)],
            Generated::TypeAndFunctions => vec![name.to_owned(), reader_of(name)],
        };
        for item in &items {
            if let Some(first) = self.kept.get(item).filter(|first| *first != pointer) {
                return Err(Refusal {
                    pointer: pointer.to_owned(),
                    reason: format!("the generated name `{name}` is also that of {first}"),
                });
            }
        }
        for item in items {
            self.kept.insert(item, pointer.to_owned());
        }
        Ok(())
    }
}

/// The reader of the name `name`, whose writer differs from it only by its first word.
fn reader_of(name: &str) -> String {
    format!("read_{}", snake_case(name))
}
