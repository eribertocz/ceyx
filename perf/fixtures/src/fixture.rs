//! The fixtures by their names.

use crate::dashboards::Dashboard;
use crate::large;
use crate::question::Question;

/// A fixture of PRF-2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    /// PRF-2.7.
    DashboardA,
    /// PRF-2.8.
    DashboardB,
    /// PRF-2.9.
    ReferenceTable,
    /// PRF-2.10.
    ReferencePivot,
    /// PRF-2.11.
    ReferenceMap,
}

impl Fixture {
    /// Every fixture.
    pub const ALL: [Self; 5] = [
        Self::DashboardA,
        Self::DashboardB,
        Self::ReferenceTable,
        Self::ReferencePivot,
        Self::ReferenceMap,
    ];

    /// The name, as a command asks for it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::DashboardA => "dashboard_a",
            Self::DashboardB => "dashboard_b",
            Self::ReferenceTable => "reference_table",
            Self::ReferencePivot => "reference_pivot",
            Self::ReferenceMap => "reference_map",
        }
    }

    /// The fixture `name`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fixture| fixture.name() == name)
    }

    /// Its questions.
    #[must_use]
    pub fn questions(self) -> Vec<Question> {
        match self {
            Self::DashboardA => Dashboard::A.questions(),
            Self::DashboardB => Dashboard::B.questions(),
            Self::ReferenceTable => large::table(),
            Self::ReferencePivot => vec![large::pivot()],
            Self::ReferenceMap => large::map(),
        }
    }
}
