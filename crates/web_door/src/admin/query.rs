//! The parameters of a route of Administration (CON-31.5): each at most once, each of the names
//! the route takes, percent-decoded.

use std::collections::BTreeMap;

use ceyx_http_server::Reply;

use crate::activity::refusal::parameter_invalid;
use crate::sign_in::query::percent_decoded;

/// The parameters of a request, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Query(BTreeMap<String, String>);

impl Query {
    /// The parameters of the request target `target`, each named in `names`.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_PARAMETER_INVALID` at the first parameter that is unknown, given twice or not
    /// decodable.
    pub(super) fn read(target: &str, names: &[&str]) -> Result<Self, Reply> {
        let mut read = BTreeMap::new();
        let query = target.split_once('?').map_or("", |(_, query)| query);
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let decoded = percent_decoded(value);
            match decoded {
                Some(value) if names.contains(&name) && !read.contains_key(name) => {
                    read.insert(name.to_owned(), value);
                }
                _ => return Err(parameter_invalid(name)),
            }
        }
        Ok(Self(read))
    }

    /// The value of `name`, if given.
    pub(super) fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}
