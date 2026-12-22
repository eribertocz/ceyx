//! The closed list of the routes under `/admin` (CON-67.1), read from the method and the path
//! of a request: a person by the name of their sequence, a session by its `handle`.

use ceyx_http_server::HttpMethod;

/// The part of the path every route of Administration starts with.
const ADMIN: &str = "/admin/";

/// The digits of the name of a person's sequence and of a handle (STO-2.3, CON-44.2).
const NAME_DIGITS: usize = 64;

/// The name of a person's sequence or a session's handle: 64 lowercase hexadecimal digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Digits(String);

impl Digits {
    /// `text` when it is 64 lowercase hexadecimal digits.
    pub(super) fn parse(text: &str) -> Option<Self> {
        let is_digits = text.len() == NAME_DIGITS
            && text
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        is_digits.then(|| Self(text.to_owned()))
    }

    /// The digits.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// A route of CON-67.1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum AdminRoute {
    /// `GET /admin/people`.
    People,
    /// `GET /admin/people/{person}/sessions`; `None` for a `{person}` of another form than a
    /// sequence name, which names nobody (CON-67.8).
    Sessions(Option<Digits>),
    /// `DELETE /admin/people/{person}/sessions/{session}`, with the `{session}` as written.
    EndSession(Option<Digits>, String),
    /// `POST /admin/people/{person}/forget`.
    Forget(Option<Digits>),
    /// `GET /admin/personal_folders`.
    PersonalFolders,
    /// `GET /admin/health`.
    Health,
    /// `POST /admin/activity/verify`.
    Verify,
    /// `GET /admin/activity/download`.
    Download,
}

impl AdminRoute {
    /// The route of `method` and `target`, or `None` when it is no route of CON-67.1.
    pub(super) fn of(method: HttpMethod, target: &str) -> Option<Self> {
        let path = target.split('?').next().unwrap_or_default();
        let (_, rest) = path.split_once(ADMIN)?;
        let parts: Vec<&str> = rest.split('/').collect();
        let person = Digits::parse;
        match (method, parts.as_slice()) {
            (HttpMethod::Get, ["people"]) => Some(Self::People),
            (HttpMethod::Get, ["people", who, "sessions"]) => Some(Self::Sessions(person(who))),
            (HttpMethod::Delete, ["people", who, "sessions", handle]) => {
                Some(Self::EndSession(person(who), (*handle).to_owned()))
            }
            (HttpMethod::Post, ["people", who, "forget"]) => Some(Self::Forget(person(who))),
            (HttpMethod::Get, ["personal_folders"]) => Some(Self::PersonalFolders),
            (HttpMethod::Get, ["health"]) => Some(Self::Health),
            (HttpMethod::Post, ["activity", "verify"]) => Some(Self::Verify),
            (HttpMethod::Get, ["activity", "download"]) => Some(Self::Download),
            _ => None,
        }
    }
}
