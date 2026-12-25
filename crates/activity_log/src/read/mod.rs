//! Reading the activity log, with its filters and its limits (CON-15.4, CON-15.5, CON-15.15,
//! STO-8.2).
//!
//! [`delivered`] derives the outcome a reader receives from the record alone and the sequence
//! its act changes (CON-15.4). [`read_page`] reads a page of the log, newest first, with the
//! filters of `GET /activity`: from the joined days, and from the chains of a day not joined
//! yet; [`read_page_keeping`] does it without reading again the steps of the pages before, which
//! a [`KeptSteps`] holds. Who may read what is the door's to decide (CON-15.5).

mod day;
mod days;
mod item_step;
mod kept;
mod outcome;
mod page;

pub use kept::KeptSteps;
pub(crate) use outcome::outcomes;
pub use outcome::{Delivered, delivered};
pub use page::{Filters, MOST_PER_PAGE, Page, Position, ReadRecord, read_page, read_page_keeping};

#[cfg(test)]
mod tests;
