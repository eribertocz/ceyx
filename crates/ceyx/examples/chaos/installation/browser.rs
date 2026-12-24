//! The browser of the invented people: it signs one in as the application does (SGN-3) and sends
//! the requests of the web door (CON-26, CON-27), each once.

use ceyx_contracts::document::Node;
use ceyx_http_client::{HttpClient, Method, OutboundCall, OutboundFailure, OutboundRequest};

use super::session::Session;
use super::{HOST, ISSUER, json, provider};

/// The start of the paths of the web door.
const API: &str = "/api/v1";

/// The most bytes of an answer: a page of a list (CON-64.6).
const MOST_ANSWER_BYTES: u64 = 16 * 1_024 * 1_024;

/// The cookie of a session (ADM-8.5).
const SESSION_COOKIE: &str = "__Host-Http-ceyx-session";

/// The statuses of an answer of a server that did what was asked.
const DONE: std::ops::Range<u16> = 200..300;

/// Why a request has no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Silence {
    /// No server took the connection: nothing was asked.
    NotAsked,
    /// The request left and no whole answer came: what it asked may have been done.
    NotAnswered,
}

/// An answer of a server.
#[derive(Clone, Debug)]
pub(crate) struct Answer {
    /// The status.
    pub(crate) status: u16,
    /// The headers, their names in lowercase.
    headers: Vec<(String, Vec<u8>)>,
    /// The body.
    pub(crate) body: Vec<u8>,
}

impl Answer {
    /// Whether the server did what was asked.
    pub(crate) fn is_done(&self) -> bool {
        DONE.contains(&self.status)
    }

    /// The JSON of the body.
    pub(crate) fn json(&self) -> Option<Node> {
        json::read(&self.body)
    }

    /// The code of the error (CON-13); empty when the body holds none.
    pub(crate) fn code(&self) -> String {
        self.json()
            .and_then(|error| json::text(&error, "code").map(str::to_owned))
            .unwrap_or_default()
    }

    /// The values of the header `name`, written in lowercase.
    pub(crate) fn header<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.headers
            .iter()
            .filter(move |(found, _)| found == name)
            .filter_map(|(_, value)| std::str::from_utf8(value).ok())
    }

    /// The value of the cookie `name` the answer sets.
    fn cookie(&self, name: &str) -> Option<&str> {
        self.header("set-cookie").find_map(|line| {
            let (found, rest) = line.split_once('=')?;
            (found == name).then(|| rest.split(';').next().unwrap_or_default())
        })
    }
}

/// A browser at the server of one port.
#[derive(Clone)]
pub(crate) struct Browser {
    /// The door of outbound calls, whose connections are kept as a browser keeps them.
    http: HttpClient,
    /// The origin of the server.
    origin: String,
}

/// The body of a request and its media type.
pub(crate) type Body<'a> = Option<(&'a str, Vec<u8>)>;

impl Browser {
    /// The browser at the server that listens on `port`, calling through `http`.
    pub(crate) fn new(http: HttpClient, port: u16) -> Self {
        Self {
            http,
            origin: format!("https://{HOST}:{port}"),
        }
    }

    /// Sends one request.
    ///
    /// # Errors
    ///
    /// The [`Silence`] of a request without an answer.
    async fn send(
        &self,
        method: Method,
        target: &str,
        headers: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Result<Answer, Silence> {
        let address = format!("{}{target}", self.origin);
        let mut request = OutboundRequest::new(method, &address, MOST_ANSWER_BYTES)
            .map_err(|_| Silence::NotAsked)?;
        for (name, value) in headers {
            request = request
                .with_header(name, value.as_bytes())
                .map_err(|_| Silence::NotAsked)?;
        }
        // The limit of a list of storage, 10 seconds, is the longest of the door.
        let answer = self
            .http
            .send(OutboundCall::StorageList, request.with_body(body))
            .await
            .map_err(|failure| match failure {
                OutboundFailure::Unreachable => Silence::NotAsked,
                _ => Silence::NotAnswered,
            })?;
        Ok(Answer {
            status: answer.status(),
            headers: answer.headers().to_vec(),
            body: answer.into_body(),
        })
    }

    /// `GET path` outside the web door, without a session.
    pub(crate) async fn open(&self, path: &str) -> Result<Answer, Silence> {
        self.send(Method::Get, path, &[], Vec::new()).await
    }

    /// The request `method` of the route `path` of the web door, by the person of `session`.
    pub(crate) async fn ask(
        &self,
        method: Method,
        path: &str,
        session: &Session,
        body: Body<'_>,
    ) -> Result<Answer, Silence> {
        self.ask_at(method, &format!("{API}{path}"), session, body)
            .await
    }

    /// As [`Browser::ask`], of the whole path `target`.
    async fn ask_at(
        &self,
        method: Method,
        target: &str,
        session: &Session,
        body: Body<'_>,
    ) -> Result<Answer, Silence> {
        let cookie = format!("{SESSION_COOKIE}={}", session.cookie());
        let mut headers = vec![
            ("cookie", cookie.as_str()),
            ("ceyx-request", "act"),
            ("origin", self.origin.as_str()),
            ("sec-fetch-site", "same-origin"),
        ];
        let (media_type, bytes) = body.unwrap_or_default();
        if !media_type.is_empty() {
            headers.push(("content-type", media_type));
        }
        self.send(method, target, &headers, bytes).await
    }

    /// Every item of the list `path`, whose address already holds a parameter, page by page.
    ///
    /// # Errors
    ///
    /// The code of the answer that is not a page; empty when no answer came.
    pub(crate) async fn list(&self, path: &str, session: &Session) -> Result<Vec<Node>, String> {
        let mut items = Vec::new();
        let mut after = String::new();
        loop {
            let asked = format!("{path}{after}");
            let answer = self.ask(Method::Get, &asked, session, None).await;
            let answer = answer.map_err(|_| String::new())?;
            let page = answer.is_done().then(|| answer.json()).flatten();
            let Some(page) = page else {
                return Err(answer.code());
            };
            items.extend(json::list(&page, "items").iter().cloned());
            match json::text(&page, "after") {
                Some(cursor) => after = format!("&after={cursor}"),
                None => return Ok(items),
            }
        }
    }

    /// Signs the person `subject` of `groups` in, or answers `None` when it did not end with a
    /// session.
    pub(crate) async fn sign_in(&self, subject: &str, groups: &[&str]) -> Option<Session> {
        const ATTEMPT_COOKIE: &str = "__Host-ceyx-signin";
        let navigation = [("sec-fetch-site", "same-origin")];
        let started = self
            .send(Method::Get, "/signin", &navigation, Vec::new())
            .await
            .ok()?;
        let location = started.header("location").next()?.to_owned();
        let parameter = |name: &str| {
            let (_, query) = location.split_once('?')?;
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find_map(|(found, value)| (found == name).then_some(value))
        };
        let state = parameter("state")?;
        let code = provider::code_of(subject, groups, parameter("nonce")?);
        let issuer = ISSUER.replace(':', "%3A").replace('/', "%2F");
        let target = format!("/signin/return?state={state}&code={code}&iss={issuer}");
        let cookie = format!("{ATTEMPT_COOKIE}={}", started.cookie(ATTEMPT_COOKIE)?);
        let returned = self
            .send(Method::Get, &target, &[("cookie", &cookie)], Vec::new())
            .await
            .ok()?;
        returned
            .cookie(SESSION_COOKIE)
            .map(|value| Session::new(value.to_owned()))
    }

    /// Signs `session` out.
    pub(crate) async fn sign_out(&self, session: &Session) -> Result<Answer, Silence> {
        self.ask_at(Method::Post, "/signout", session, None).await
    }
}
