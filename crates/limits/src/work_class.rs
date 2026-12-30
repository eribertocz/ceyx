//! The classes of work a server refuses before it is full, and their order (PRF-6.5).

/// A class of work that is refused from a share of the most requests in progress (PRF-6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkClass {
    /// Blocks asked ahead of the view and detail windows (PRF-6.6).
    ReadAhead,
    /// "What changed" (PRF-6.7).
    WhatChanged,
    /// The search of the members of a filter (PRF-6.8).
    MemberSearch,
    /// A new export (PRF-6.9).
    Exports,
    /// The requests of public links (PRF-6.10).
    PublicLinks,
    /// The requests of panels (PRF-6.11).
    Panels,
}

/// The one table of the order of refusal (PRF-6.5): each class, the first refused first, and the
/// percentage of the most requests in progress from which it is refused by default.
pub const REFUSAL_ORDER: [(WorkClass, u32); 6] = [
    (WorkClass::ReadAhead, 70),
    (WorkClass::WhatChanged, 75),
    (WorkClass::MemberSearch, 80),
    (WorkClass::Exports, 85),
    (WorkClass::PublicLinks, 90),
    (WorkClass::Panels, 100),
];

impl WorkClass {
    /// The place of the class in [`REFUSAL_ORDER`], from 0.
    fn place(self) -> usize {
        REFUSAL_ORDER
            .iter()
            .take_while(|(class, _)| *class != self)
            .count()
    }

    /// The order number of the class in PRF-6.5, from 1, the first refused, to 6.
    ///
    /// ```
    /// use ceyx_limits::WorkClass;
    ///
    /// assert_eq!(WorkClass::ReadAhead.order(), 1);
    /// assert_eq!(WorkClass::Panels.order(), 6);
    /// ```
    #[must_use]
    pub fn order(self) -> usize {
        self.place() + 1
    }
}

/// The percentage of the most requests in progress from which each class is refused
/// (`server.shed_thresholds`, CFG-2.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefusalShares([u32; 6]);

impl RefusalShares {
    /// The percentages `shares`, in the order of [`REFUSAL_ORDER`].
    ///
    /// ```
    /// use ceyx_limits::{RefusalShares, WorkClass};
    ///
    /// let shares = RefusalShares::new([50, 60, 70, 80, 90, 100]);
    /// assert_eq!(shares.of(WorkClass::WhatChanged), 60);
    /// ```
    #[must_use]
    pub const fn new(shares: [u32; 6]) -> Self {
        Self(shares)
    }

    /// The percentage from which `class` is refused.
    ///
    /// ```
    /// use ceyx_limits::{RefusalShares, WorkClass};
    ///
    /// assert_eq!(RefusalShares::default().of(WorkClass::MemberSearch), 80);
    /// ```
    #[must_use]
    pub fn of(self, class: WorkClass) -> u32 {
        self.0.get(class.place()).copied().unwrap_or(WHOLE)
    }
}

/// The percentages of [`REFUSAL_ORDER`].
impl Default for RefusalShares {
    fn default() -> Self {
        Self(REFUSAL_ORDER.map(|(_, share)| share))
    }
}

/// The whole of a maximum, in percent.
pub(crate) const WHOLE: u32 = 100;
