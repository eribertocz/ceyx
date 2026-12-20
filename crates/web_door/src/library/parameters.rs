//! The parameters of the lists of the library and of an import: each at most once, each in its
//! form, refused before any item is read (CON-64.3, CON-31.5, EXP-7.8).

use ceyx_contracts::document::Identifier;

use crate::sign_in::query::percent_decoded;

/// The items a page holds by default (CON-31.3).
const DEFAULT_LIMIT: usize = 50;

/// The most items a page holds (CON-31.3, CON-64.6).
const MOST_LIMIT: usize = 200;

/// The parameter that is unknown, repeated or outside its form: the name the error names in
/// `location.pointer` (CON-31.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InvalidParameter(pub(super) String);

/// The parameters of a request target, each read once by its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Query(Vec<(String, String)>);

impl Query {
    /// The parameters of `target`, decoded, when each of them is in `known` and given once.
    ///
    /// # Errors
    ///
    /// The first parameter that is unknown, given twice or not decodable.
    pub(super) fn read(target: &str, known: &[&str]) -> Result<Self, InvalidParameter> {
        let mut pairs: Vec<(String, String)> = Vec::new();
        let query = target.split_once('?').map_or("", |(_, query)| query);
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let invalid = || InvalidParameter(name.to_owned());
            if !known.contains(&name) || pairs.iter().any(|(seen, _)| seen == name) {
                return Err(invalid());
            }
            pairs.push((name.to_owned(), percent_decoded(value).ok_or_else(invalid)?));
        }
        Ok(Self(pairs))
    }

    /// The value of `name`, if given.
    pub(super) fn value(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value.as_str())
    }

    /// The `id` of `name`, if given.
    ///
    /// # Errors
    ///
    /// `name` when it is not an `id` (CON-31.5).
    pub(super) fn id(&self, name: &str) -> Result<Option<Identifier>, InvalidParameter> {
        self.value(name)
            .map(|value| Identifier::parse(value).ok_or_else(|| InvalidParameter(name.to_owned())))
            .transpose()
    }

    /// Whether the boolean `name` is given: its value is `true` only, since `false` is written
    /// by leaving it out (CON-64.3).
    ///
    /// # Errors
    ///
    /// `name` for any other value.
    pub(super) fn flag(&self, name: &str) -> Result<bool, InvalidParameter> {
        match self.value(name) {
            None => Ok(false),
            Some("true") => Ok(true),
            Some(_) => Err(InvalidParameter(name.to_owned())),
        }
    }

    /// `limit`: the decimal digits of an integer 1 to 200, 50 when absent (CON-64.3).
    ///
    /// # Errors
    ///
    /// `limit` for any other value.
    pub(super) fn limit(&self) -> Result<usize, InvalidParameter> {
        let Some(value) = self.value("limit") else {
            return Ok(DEFAULT_LIMIT);
        };
        let invalid = || InvalidParameter("limit".to_owned());
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) || value.len() > 3 {
            return Err(invalid());
        }
        let limit: usize = value.parse().map_err(|_| invalid())?;
        if (1..=MOST_LIMIT).contains(&limit) {
            Ok(limit)
        } else {
            Err(invalid())
        }
    }

    /// The value of `name` when it is one of `values`.
    ///
    /// # Errors
    ///
    /// `name` for another value.
    pub(super) fn one_of<'a>(
        &self,
        name: &str,
        values: &[&'a str],
    ) -> Result<Option<&'a str>, InvalidParameter> {
        self.value(name)
            .map(|value| {
                values
                    .iter()
                    .find(|known| **known == value)
                    .copied()
                    .ok_or_else(|| InvalidParameter(name.to_owned()))
            })
            .transpose()
    }

    /// The parameters but `after`, in one fixed form, which a cursor is checked against
    /// (CON-31.1).
    pub(super) fn checked_form(&self, language: &str) -> Vec<u8> {
        let mut pairs: Vec<&(String, String)> =
            self.0.iter().filter(|(name, _)| name != "after").collect();
        pairs.sort();
        let mut form = format!("language={language}");
        for (name, value) in pairs {
            form.push('\n');
            form.push_str(name);
            form.push('=');
            form.push_str(value);
        }
        form.into_bytes()
    }
}
