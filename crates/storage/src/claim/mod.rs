//! Name claims in storage: a name that must be unique is claimed and released (STO-3.12,
//! CON-52).
//!
//! A claim is the sequence `names/<name>` of a name of a kind in a folder ([`ClaimName`],
//! STO-2.3, CON-52.1), named from the name in the form of CNV-4.2 that the caller gives
//! ([`FoldedName`]): storage never folds or compares a name itself. [`claim_name`] reads the
//! claim as free, held, pending or over (STO-3.12 step 1), settles an old pending claim with a
//! void step in its item's sequence (step 2), and creates the step `claimed` that the item's
//! step names at the commit point (step 3); [`release_name`] releases the name the item left.
//! Whether an item's state has a folder and a name is the caller's ([`ClaimHolders`]).
//!
//! Nothing here logs a step, a body or a name.

mod body;
mod give;
mod name;

pub use give::{ClaimHolders, claim_name, release_name};
pub use name::{ClaimKind, ClaimName, FoldedName};

#[cfg(test)]
mod tests;
