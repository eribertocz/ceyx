//! The tree of a document that strict reading accepted: no `null` and no number that is not
//! a safe integer (CON-1.9, CON-1.12), except inside a value of Accipiter (CON-1.27) and in
//! a JSON object read by [`read_open_json_object`](super::read_open_json_object) (SGN-3.6).

use super::accipiter_value::AccipiterValue;

/// The largest integer a contract holds: 2^53 − 1 (CON-1.9).
const LARGEST_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// An integer from −(2^53 − 1) to 2^53 − 1 (CON-1.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SafeInteger(i64);

impl SafeInteger {
    /// The integer `value`, or `None` outside −(2^53 − 1) to 2^53 − 1.
    ///
    /// ```
    /// use ceyx_contracts::document::SafeInteger;
    ///
    /// assert!(SafeInteger::new(9_007_199_254_740_991).is_some());
    /// assert!(SafeInteger::new(-9_007_199_254_740_991).is_some());
    /// assert!(SafeInteger::new(9_007_199_254_740_992).is_none());
    /// ```
    #[must_use]
    pub const fn new(value: i64) -> Option<Self> {
        if value >= -LARGEST_SAFE_INTEGER && value <= LARGEST_SAFE_INTEGER {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The integer.
    ///
    /// ```
    /// use ceyx_contracts::document::SafeInteger;
    ///
    /// assert_eq!(SafeInteger::new(-7).unwrap().get(), -7);
    /// ```
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<u32> for SafeInteger {
    fn from(value: u32) -> Self {
        Self(i64::from(value))
    }
}

/// One value of a document.
///
/// Two trees are equal when their scalars are equal, their lists hold equal items in the same
/// order and their objects hold the same names with equal values, in any order: the order of
/// a list is meaningful, the order of properties is not (CON-1.12).
#[derive(Clone, Debug, Eq)]
pub enum Node {
    /// `true` or `false`.
    Boolean(bool),
    /// A safe integer.
    Integer(SafeInteger),
    /// A string.
    Text(String),
    /// A list, in its order.
    List(Vec<Node>),
    /// An object: its properties in document order, each name once.
    Object(Vec<(String, Node)>),
    /// A value of Accipiter, at a place its schema marks (CON-1.27); or, in a JSON object read
    /// by [`read_open_json_object`](super::read_open_json_object), `null` or a number that is
    /// not a safe integer (SGN-3.6).
    Value(AccipiterValue),
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Boolean(left), Self::Boolean(right)) => left == right,
            (Self::Integer(left), Self::Integer(right)) => left == right,
            (Self::Text(left), Self::Text(right)) => left == right,
            (Self::List(left), Self::List(right)) => left == right,
            (Self::Value(left), Self::Value(right)) => left == right,
            (Self::Object(left), Self::Object(right)) => {
                left.len() == right.len()
                    && left.iter().all(|(name, value)| {
                        right.iter().any(|(other_name, other_value)| {
                            other_name == name && other_value == value
                        })
                    })
            }
            _ => false,
        }
    }
}
