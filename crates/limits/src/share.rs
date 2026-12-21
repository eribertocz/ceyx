//! The share of a limit of requests that one server takes (ADM-5.3).

use std::num::NonZeroU32;

/// The share of `limit` that one of `servers_alive` servers takes: the limit divided by the
/// servers alive, rounded up, never below 1, as Accipiter LIM-4.5 does (ADM-5.3).
///
/// ```
/// use std::num::NonZeroU32;
///
/// use ceyx_limits::share_of;
///
/// let servers = NonZeroU32::new(7).unwrap_or(NonZeroU32::MIN);
/// assert_eq!(share_of(300, servers), 43);
/// ```
#[must_use]
pub const fn share_of(limit: u32, servers_alive: NonZeroU32) -> u32 {
    let share = limit.div_ceil(servers_alive.get());
    if share == 0 { 1 } else { share }
}
