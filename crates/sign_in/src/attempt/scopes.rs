//! The scopes of Accipiter a sign-in asks for, and those its token answer did not give (SGN-5.1,
//! SGN-12.5).

use super::start::SCOPE;

/// A scope of Accipiter (SGN-2.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccipiterScope {
    /// `accipiter:discover`.
    Discover,
    /// `accipiter:query`.
    Query,
    /// `accipiter:background`, not asked for yet (SGN-5.1).
    Background,
}

impl AccipiterScope {
    /// The scopes, in the order they are asked for.
    pub const IN_ORDER: [Self; 3] = [Self::Discover, Self::Query, Self::Background];

    /// The text of the scope.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Discover => "accipiter:discover",
            Self::Query => "accipiter:query",
            Self::Background => "accipiter:background",
        }
    }

    /// The name of the log line of a sign-in the scope was not given to (SGN-12.5).
    #[must_use]
    pub const fn missing_line(self) -> &'static str {
        match self {
            Self::Discover => "sign_in_scope_missing.accipiter_discover",
            Self::Query => "sign_in_scope_missing.accipiter_query",
            Self::Background => "sign_in_scope_missing.accipiter_background",
        }
    }
}

/// The scopes of Accipiter that were asked for and that `given`, the `scope` of a token answer, does
/// not hold; none without a `scope`, which means that what was asked was given (RFC 6749 section
/// 5.1).
pub(super) fn missing_scopes(given: Option<&str>) -> Vec<AccipiterScope> {
    let holds = |scopes: &str, scope: AccipiterScope| {
        scopes.split(' ').any(|found| found == scope.as_str())
    };
    given.map_or_else(Vec::new, |given| {
        AccipiterScope::IN_ORDER
            .into_iter()
            .filter(|scope| holds(SCOPE, *scope) && !holds(given, *scope))
            .collect()
    })
}
