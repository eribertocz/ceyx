//! A column of a result.

use ceyx_contracts::generated::PanelResultElement;

/// A column of a result of Accipiter: its name, its type with the parameters of the type, and
/// whether it may hold `null` (CON-10.7, CON-10.15). It is the same for a result in `json` and in
/// `arrow`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultColumn {
    /// The name of the column.
    pub name: String,
    /// The type of its values, with its parameters, unchanged from Accipiter's result.
    pub form: PanelResultElement,
    /// Whether a value may be `null` (CON-1.27).
    pub nullable: bool,
}
