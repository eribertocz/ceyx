//! The layout sequence (STO-11.2, STO-11.15, CON-42): the version of the layout of a store.
//!
//! It is the sequence [`LAYOUT_SEQUENCE`]; each step is a `state` holding a `ceyx.layout`
//! (CON-42). This version knows and writes layout 1 only. [`read_layout_sequence`] reads its
//! state and writes nothing; [`ensure_layout`] creates step 1 with layout 1 when the sequence
//! has no state, and reads the step another server created first (STO-3.3).

mod body;
mod sequence;

pub use sequence::{ensure_layout, read_layout_sequence};

/// The name of the layout sequence (STO-11.15).
pub const LAYOUT_SEQUENCE: &str = "layout";

/// A layout this version knows (STO-11.15): layout 1 only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnownLayout {
    /// Layout 1.
    One,
}

/// What the layout sequence of a store holds (STO-11.15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutRead {
    /// The sequence has no state: a new store.
    NoStep,
    /// Its state names a layout this version knows.
    Known(KnownLayout),
}

#[cfg(test)]
mod tests;
