//! The kinds of value of a key, the checked values and the keys of a registry (CFG-1.2,
//! CFG-1.3).

use crate::duration::Duration;
use crate::key::KeyPath;
use crate::secret::SecretReference;
use crate::size::Size;

/// The kind of value a key holds, with its bounds; every bound is inclusive (CFG-1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueKind {
    /// A TOML boolean.
    Boolean,
    /// A TOML integer from `least` to `most`; a TOML float is the wrong type.
    Integer {
        /// The least value accepted.
        least: i64,
        /// The greatest value accepted.
        most: i64,
    },
    /// A TOML string whose length in Unicode code points is from `least` to `most`.
    Text {
        /// The least length accepted.
        least: u32,
        /// The greatest length accepted.
        most: u32,
    },
    /// A TOML string in the form of a [`Duration`], from `least` to `most`.
    Duration {
        /// The least duration accepted.
        least: Duration,
        /// The greatest duration accepted.
        most: Duration,
    },
    /// A TOML string in the form of a [`Size`], from `least` to `most`.
    Size {
        /// The least size accepted.
        least: Size,
        /// The greatest size accepted.
        most: Size,
    },
    /// A TOML string equal to one of the words, given in their order.
    Choice(&'static [&'static str]),
    /// A TOML array of at most `most` items, each of the kind `item`.
    List {
        /// The kind of every item.
        item: Box<ValueKind>,
        /// The greatest number of items accepted.
        most: u32,
    },
    /// A reference to a secret, `{ file = "<path>" }` or `{ env = "<NAME>" }` (CFG-1.4).
    Secret,
}

impl ValueKind {
    /// The texts a finding about this kind gives as accepted (issue #28, 2.3): the bounds of a
    /// range, the words of a choice, the greatest length of a list, the two booleans, or the
    /// two forms of a secret.
    pub(crate) fn accepted(&self) -> Vec<String> {
        match self {
            Self::Boolean => vec!["false".to_owned(), "true".to_owned()],
            Self::Integer { least, most } => vec![least.to_string(), most.to_string()],
            Self::Text { least, most } => vec![least.to_string(), most.to_string()],
            Self::Duration { least, most } => {
                vec![least.as_text().to_owned(), most.as_text().to_owned()]
            }
            Self::Size { least, most } => {
                vec![least.as_text().to_owned(), most.as_text().to_owned()]
            }
            Self::Choice(words) => words.iter().map(|word| (*word).to_owned()).collect(),
            Self::List { most, .. } => vec![most.to_string()],
            Self::Secret => vec!["env".to_owned(), "file".to_owned()],
        }
    }
}

/// A checked value: one variant for each [`ValueKind`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// The value of a [`ValueKind::Boolean`].
    Boolean(bool),
    /// The value of a [`ValueKind::Integer`].
    Integer(i64),
    /// The value of a [`ValueKind::Text`].
    Text(String),
    /// The value of a [`ValueKind::Duration`].
    Duration(Duration),
    /// The value of a [`ValueKind::Size`].
    Size(Size),
    /// The value of a [`ValueKind::Choice`]: one of its words.
    Choice(&'static str),
    /// The value of a [`ValueKind::List`]: its items in their order.
    List(Vec<Value>),
    /// The value of a [`ValueKind::Secret`]: the reference, never the secret.
    Secret(SecretReference),
}

/// One key of a registry: its path, its kind and its default. A key without a default is
/// required when its table is used, that is when the file holds that table with at least one
/// key (CFG-1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySpec {
    /// The path of the key.
    pub path: KeyPath,
    /// The kind of its value, with its bounds.
    pub kind: ValueKind,
    /// The value it takes when the file leaves it out, if any.
    pub default: Option<Value>,
}
