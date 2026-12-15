//! Parsing a document with `serde_json` into a private raw tree that keeps the order of
//! properties and lists, refuses repeated property names and stops at the depth limit
//! (CON-1.2, CON-1.12, CON-1.13).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::fmt;

use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};

use super::accipiter_value::AccipiterNumber;
use super::pointer::JsonPointer;
use super::tree::SafeInteger;

/// One value of the raw tree, with its rank in document order and the rank of the last value
/// inside it.
#[derive(Debug)]
pub(super) struct Raw {
    /// The value.
    pub(super) kind: RawKind,
    /// The rank of the value in document order; the root is 0.
    pub(super) rank: u64,
    /// The rank of the last value inside this one: its own rank for a scalar or an empty
    /// container.
    pub(super) last: u64,
}

/// The kinds of value of the raw tree: every JSON value, `null` and refused numbers included.
#[derive(Debug)]
pub(super) enum RawKind {
    /// `null`.
    Null,
    /// `true` or `false`.
    Boolean(bool),
    /// A number.
    Number(RawNumber),
    /// A string.
    Text(String),
    /// A list, in its order.
    List(Vec<Raw>),
    /// An object, its properties in document order, each name once.
    Object(Vec<(String, Raw)>),
}

/// A number as read: the safe integer it is, if it is one (CON-1.9), and the finite binary64
/// value `serde_json` gives for it (CON-1.27).
#[derive(Debug)]
pub(super) struct RawNumber {
    /// The safe integer, or `None` when the number is not one.
    pub(super) integer: Option<SafeInteger>,
    /// The nearest binary64 value.
    pub(super) binary: AccipiterNumber,
}

/// Why the bytes did not give a raw tree.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ParseFailure {
    /// Not UTF-8, not JSON, trailing content or a repeated property name.
    NotJson,
    /// The first object or list, in document order, deeper than the limit.
    TooDeep(JsonPointer),
}

/// What parsing shares while it walks the document.
struct Context {
    /// The deepest object or list accepted.
    deepest: u32,
    /// The rank of the next value.
    next_rank: Cell<u64>,
    /// The place of the first object or list over the depth limit.
    too_deep: RefCell<Option<JsonPointer>>,
}

impl Context {
    /// The rank of the value that starts now.
    fn take_rank(&self) -> u64 {
        let rank = self.next_rank.get();
        self.next_rank.set(rank.saturating_add(1));
        rank
    }

    /// The rank of the last value read so far.
    fn last_rank(&self) -> u64 {
        self.next_rank.get().saturating_sub(1)
    }
}

/// Reads `bytes` as one JSON value whose objects and lists are at most `deepest` deep.
pub(super) fn parse(bytes: &[u8], deepest: u32) -> Result<Raw, ParseFailure> {
    let context = Context {
        deepest,
        next_rank: Cell::new(0),
        too_deep: RefCell::new(None),
    };
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let seed = ValueSeed {
        context: &context,
        place: JsonPointer::root(),
        parent_depth: 0,
    };
    let parsed = seed.deserialize(&mut deserializer);
    let parsed = parsed.and_then(|raw| deserializer.end().map(|()| raw));
    parsed.map_err(|_| match context.too_deep.take() {
        Some(place) => ParseFailure::TooDeep(place),
        None => ParseFailure::NotJson,
    })
}

/// Reads one value at `place`, inside a container of depth `parent_depth` (0 for the root).
struct ValueSeed<'context> {
    /// What parsing shares.
    context: &'context Context,
    /// The place of the value.
    place: JsonPointer,
    /// The depth of the object or list that holds the value; 0 for the root.
    parent_depth: u32,
}

impl ValueSeed<'_> {
    /// The scalar `kind`, with its rank.
    fn scalar(&self, kind: RawKind) -> Raw {
        let rank = self.context.take_rank();
        Raw {
            kind,
            rank,
            last: rank,
        }
    }

    /// The depth of the container this value is, or the error that stops parsing when it is
    /// over the limit.
    fn container_depth<E: de::Error>(&self) -> Result<u32, E> {
        let depth = self.parent_depth.saturating_add(1);
        if depth > self.context.deepest {
            self.context.too_deep.replace(Some(self.place.clone()));
            return Err(E::custom("too deep"));
        }
        Ok(depth)
    }

    /// The seed of a value inside this container, of depth `depth`, at `place`.
    const fn child(&self, place: JsonPointer, depth: u32) -> ValueSeed<'_> {
        ValueSeed {
            context: self.context,
            place,
            parent_depth: depth,
        }
    }
}

impl<'de> DeserializeSeed<'de> for ValueSeed<'_> {
    type Value = Raw;

    fn deserialize<D: de::Deserializer<'de>>(self, deserializer: D) -> Result<Raw, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for ValueSeed<'_> {
    type Value = Raw;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Raw, E> {
        Ok(self.scalar(RawKind::Null))
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Raw, E> {
        Ok(self.scalar(RawKind::Boolean(value)))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Raw, E> {
        let integer = SafeInteger::new(value);
        let binary = AccipiterNumber::nearest_to_signed(value);
        Ok(self.scalar(RawKind::Number(RawNumber { integer, binary })))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Raw, E> {
        let integer = i64::try_from(value).ok().and_then(SafeInteger::new);
        let binary = AccipiterNumber::nearest_to_unsigned(value);
        Ok(self.scalar(RawKind::Number(RawNumber { integer, binary })))
    }

    /// A number that is not an integer; `serde_json` gives only finite ones, and refuses a
    /// number out of the range of binary64 as not JSON.
    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Raw, E> {
        let binary = AccipiterNumber::new(value).ok_or_else(|| E::custom("not finite"))?;
        let number = RawNumber {
            integer: None,
            binary,
        };
        Ok(self.scalar(RawKind::Number(number)))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Raw, E> {
        Ok(self.scalar(RawKind::Text(value.to_owned())))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Raw, A::Error> {
        let depth = self.container_depth()?;
        let rank = self.context.take_rank();
        let mut read_items = Vec::new();
        while let Some(item) =
            items.next_element_seed(self.child(self.place.index(read_items.len()), depth))?
        {
            read_items.push(item);
        }
        let last = self.context.last_rank();
        Ok(Raw {
            kind: RawKind::List(read_items),
            rank,
            last,
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut properties: A) -> Result<Raw, A::Error> {
        let depth = self.container_depth()?;
        let rank = self.context.take_rank();
        let mut object = Vec::new();
        let mut names = BTreeSet::new();
        while let Some(name) = properties.next_key::<String>()? {
            if !names.insert(name.clone()) {
                return Err(de::Error::custom("repeated property name"));
            }
            let value =
                properties.next_value_seed(self.child(self.place.property(&name), depth))?;
            object.push((name, value));
        }
        let last = self.context.last_rank();
        Ok(Raw {
            kind: RawKind::Object(object),
            rank,
            last,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde::de::value::{BytesDeserializer, Error, F64Deserializer};

    use super::*;

    /// What parsing shares, for one value at the root.
    fn context() -> Context {
        Context {
            deepest: 4,
            next_rank: Cell::new(0),
            too_deep: RefCell::new(None),
        }
    }

    /// The seed of the root value.
    fn root(context: &Context) -> ValueSeed<'_> {
        ValueSeed {
            context,
            place: JsonPointer::root(),
            parent_depth: 0,
        }
    }

    #[test]
    fn con_1_27_a_number_that_is_not_finite_stops_parsing() {
        let context = context();
        let deserializer = F64Deserializer::<Error>::new(f64::INFINITY);
        assert!(root(&context).deserialize(deserializer).is_err());
        let deserializer = F64Deserializer::<Error>::new(2.5);
        assert!(root(&context).deserialize(deserializer).is_ok());
    }

    #[test]
    fn con_1_2_bytes_are_not_a_json_value() {
        let context = context();
        let deserializer = BytesDeserializer::<Error>::new(b"a");
        let error = root(&context).deserialize(deserializer).unwrap_err();
        assert!(
            error.to_string().ends_with("expected a JSON value"),
            "{error}"
        );
    }
}
