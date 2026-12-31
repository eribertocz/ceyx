//! The packing of a state, one field after another, and what gives the fields back in the same
//! order (STO-5.7).

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryStateContentName, EntryStatePerson};

/// The number of an absent text, list or object: no text ends there.
const ABSENT: u32 = u32::MAX;

/// The number of an object that is present, before its fields.
pub(super) const PRESENT: u32 = 0;

/// What packs a document.
#[derive(Default)]
pub(super) struct Packer {
    /// The texts so far.
    pub(super) text: String,
    /// The numbers so far.
    pub(super) shape: Vec<u32>,
    /// Whether a number did not fit, which the limits of the contract exclude (CON-48.5).
    pub(super) too_large: bool,
}

impl Packer {
    /// Packs the number `number`.
    pub(super) fn number(&mut self, number: usize) {
        let number = u32::try_from(number).unwrap_or(ABSENT);
        self.too_large |= number == ABSENT;
        self.shape.push(number);
    }

    /// Packs `text`.
    pub(super) fn text(&mut self, text: &str) {
        self.text.push_str(text);
        self.number(self.text.len());
    }

    /// Packs `value` with `pack`, or that it is absent.
    pub(super) fn optional<T>(&mut self, value: Option<&T>, pack: impl FnOnce(&mut Self, &T)) {
        if let Some(value) = value {
            pack(self, value);
        } else {
            self.shape.push(ABSENT);
        }
    }

    /// Packs the list `items`, each with `pack`.
    pub(super) fn list<T>(&mut self, items: &[T], mut pack: impl FnMut(&mut Self, &T)) {
        self.number(items.len());
        for item in items {
            pack(self, item);
        }
    }

    /// Packs `person`.
    pub(super) fn person(&mut self, person: &EntryStatePerson) {
        self.text(&person.issuer);
        self.text(&person.subject);
    }

    /// Packs the content name `name`.
    pub(super) fn content(&mut self, name: &EntryStateContentName) {
        self.text(&name.sha256);
        self.number(usize::try_from(name.generation.get()).unwrap_or(usize::MAX));
    }
}

/// What gives a packed document back, field after field in the order they were packed.
pub(super) struct Unpacker<'a> {
    /// The texts.
    pub(super) text: &'a str,
    /// Where the last text given ends.
    pub(super) at: usize,
    /// The numbers not given yet.
    pub(super) shape: std::slice::Iter<'a, u32>,
}

impl<'a> Unpacker<'a> {
    /// The next number, `None` for what is absent.
    pub(super) fn number(&mut self) -> Result<Option<usize>, Failure> {
        match self.shape.next() {
            Some(&ABSENT) => Ok(None),
            Some(number) => usize::try_from(*number)
                .map(Some)
                .map_err(|_| Failure::internal()),
            None => Err(Failure::internal()),
        }
    }

    /// The next text, `None` when it is absent.
    pub(super) fn optional_text(&mut self) -> Result<Option<&'a str>, Failure> {
        let Some(end) = self.number()? else {
            return Ok(None);
        };
        let text = self.text.get(self.at..end).ok_or_else(Failure::internal)?;
        self.at = end;
        Ok(Some(text))
    }

    /// The next text.
    pub(super) fn text(&mut self) -> Result<&'a str, Failure> {
        self.optional_text()?.ok_or_else(Failure::internal)
    }

    /// The next text as `parse` reads it.
    pub(super) fn parsed<T>(
        &mut self,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<T, Failure> {
        parse(self.text()?).ok_or_else(Failure::internal)
    }

    /// The next list, each item given by `item`, `None` when it is absent.
    pub(super) fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, Failure>,
    ) -> Result<Option<Vec<T>>, Failure> {
        let Some(length) = self.number()? else {
            return Ok(None);
        };
        (0..length)
            .map(|_| item(self))
            .collect::<Result<_, _>>()
            .map(Some)
    }

    /// The next object, given by `object`, `None` when it is absent.
    pub(super) fn object<T>(
        &mut self,
        object: impl FnOnce(&mut Self) -> Result<T, Failure>,
    ) -> Result<Option<T>, Failure> {
        match self.number()? {
            Some(_) => object(self).map(Some),
            None => Ok(None),
        }
    }

    /// The next person.
    pub(super) fn person(&mut self) -> Result<EntryStatePerson, Failure> {
        Ok(EntryStatePerson {
            issuer: self.text()?.to_owned(),
            subject: self.text()?.to_owned(),
        })
    }

    /// The next content name.
    pub(super) fn content(&mut self) -> Result<EntryStateContentName, Failure> {
        let sha256 = self.text()?.to_owned();
        let generation = self
            .number()?
            .and_then(|generation| i64::try_from(generation).ok())
            .and_then(SafeInteger::new)
            .ok_or_else(Failure::internal)?;
        Ok(EntryStateContentName { generation, sha256 })
    }
}
