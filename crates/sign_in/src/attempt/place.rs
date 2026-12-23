//! The fixed return address of each issuer entry and the place the person was going to (SGN-3.3,
//! REL-5.5).

use ceyx_contracts::document::Identifier;

/// The path of the return address of the first issuer entry, and the start of that of every other
/// (CON-27.3, SGN-3.3, REL-5.5).
const RETURN_PATH: &str = "/signin/return";

/// The longest place kept, in bytes.
const LONGEST_PLACE: usize = 2_048;

/// The return address of an issuer entry: the address of Ceyx, `server.address`, and the path
/// `/signin/return` for the first entry, `/signin/return/<id>` for every other (SGN-3.3,
/// REL-5.5). The provider's answer never changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReturnAddress(String);

impl ReturnAddress {
    /// The return address of the first issuer entry of the server whose address is
    /// `server_address`, with or without a final `/`.
    #[must_use]
    pub fn of_server(server_address: &str) -> Self {
        Self(format!(
            "{}{RETURN_PATH}",
            server_address.trim_end_matches('/')
        ))
    }

    /// The return address of the issuer entry `entry`, not the first, of the server whose address
    /// is `server_address` (REL-5.5).
    #[must_use]
    pub fn of_entry(server_address: &str, entry: &Identifier) -> Self {
        let Self(first) = Self::of_server(server_address);
        Self(format!("{first}/{}", entry.as_str()))
    }

    /// The address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The place the person was going to, kept by the server with the attempt as a path inside
/// Ceyx (SGN-3.3): 1 to 2 048 bytes of printable ASCII that start with `/` and whose second
/// byte is neither `/` nor `\`, so that it never names another server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPlace(String);

impl KeptPlace {
    /// The place `path`, or `None` when it is not a path inside Ceyx.
    #[must_use]
    pub fn new(path: &str) -> Option<Self> {
        let bytes = path.as_bytes();
        let inside = bytes.first() == Some(&b'/')
            && !matches!(bytes.get(1), Some(b'/' | b'\\'))
            && bytes.len() <= LONGEST_PLACE
            && bytes.iter().all(u8::is_ascii_graphic);
        inside.then(|| Self(path.to_owned()))
    }

    /// The place kept for the place asked for, `asked`: itself when it is a path inside Ceyx,
    /// otherwise `/` (SGN-3.3).
    #[must_use]
    pub fn asked(asked: &str) -> Self {
        Self::new(asked).unwrap_or_else(Self::start)
    }

    /// The start of Ceyx, `/`: where a person lands when the place asked for is not a path
    /// inside Ceyx.
    #[must_use]
    pub fn start() -> Self {
        Self("/".to_owned())
    }

    /// The path.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
