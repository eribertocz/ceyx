//! Context calculations (8.5, number 26): the four calculations of PRI-2, in exact decimal
//! arithmetic (ENG-4.5), for the screen and for exports alike.
//!
//! [`Calculate`] works only on a [`HeldResult`]: a result within the bound of PRF-3.4, held whole
//! (CON-10.10). [`ExactCalculations`] is the one that computes.

mod calculate;
mod calculations;
mod exact;
mod held;
mod pairs;
mod wide;

pub use calculate::{Calculate, CalculationRefusal};
pub use calculations::ExactCalculations;
pub use held::{HeldResult, MOST_ROWS};

#[cfg(test)]
mod tests;
