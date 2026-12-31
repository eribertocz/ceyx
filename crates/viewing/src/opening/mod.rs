//! The openings of a server: what each one holds while calls use it, and its session of Accipiter,
//! opened and opened again (CON-9.10, CON-9.15).

mod registry;
mod session;

pub(crate) use registry::{CallPlace, Control, LiveOpening, Registry};
pub(crate) use session::{NotCurrent, Reopened, ends_a_session, open_session, reopened};
