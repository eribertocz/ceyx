//! The view state of a dashboard: the one that applies to a version, from what is asked (CON-8.2,
//! CON-8.4, CON-8.16, CON-8.17), which panels it shows (CON-9.6), and its limits (CON-8.18).

mod applied;
mod limits;
pub(crate) mod node;
mod shown;

pub(crate) use applied::applied;
pub use limits::check_view_limits;
pub(crate) use shown::ShownPanels;

#[cfg(test)]
mod tests;
