//! The administrator at a server, whose requests are timed as a person feels them (PRF-8.4): from
//! the first time they are sent until they are done.

use std::time::Duration;

use ceyx_contracts::document::Node;
use ceyx_http_client::Method;

use crate::installation::browser::{Answer, Browser, Silence};
use crate::installation::json::{library_request, list, member, text, with_text};
use crate::installation::session::Session;
use crate::site::Site;

/// The longest a request may take, with everything it was asked again: far above every bound.
const LONGEST_REQUEST: Duration = Duration::from_mins(2);

/// The code of a server whose index is behind, and how long it asks to be left alone (STO-4.16).
const BEHIND: &str = "CYX_STO_INDEX_BEHIND";
const BEHIND_WAIT: Duration = Duration::from_secs(2);

/// The media type of a request.
const JSON: &str = "application/json";

/// The administrator at a server, whose requests are timed.
pub(crate) struct Person<'a> {
    /// The site.
    pub(crate) site: &'a Site,
    /// The browser.
    pub(crate) browser: &'a Browser,
    /// The session.
    pub(crate) session: Session,
}

impl Person<'_> {
    /// The answer to a request that changes nothing, and the time until it came. A server that
    /// does not answer, or whose index is behind, is asked again as the application asks it, and
    /// the time runs on: what a person waits is what is measured. Any other answer that is not
    /// "done" is an error: a time of something else is never a record.
    async fn timed(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<(Answer, Duration), String> {
        let start = self.site.now();
        loop {
            let sent = body.clone().map(|body| (JSON, body));
            match self.browser.ask(method, path, &self.session, sent).await {
                Ok(answer) if answer.is_done() => return Ok((answer, self.site.since(start))),
                again if self.site.since(start) < LONGEST_REQUEST => {
                    self.may_ask_again(path, again).await?;
                }
                _ => return Err(format!("{path}: not done in {LONGEST_REQUEST:?}")),
            }
        }
    }

    /// Waits as long as a server that did not do what `path` asked must be left alone.
    ///
    /// # Errors
    ///
    /// An answer after which nothing is asked again, or a server that takes no connection.
    async fn may_ask_again(
        &self,
        path: &str,
        answer: Result<Answer, Silence>,
    ) -> Result<(), String> {
        match answer {
            Ok(answer) if answer.code() == BEHIND => {
                self.site.wait(BEHIND_WAIT).await;
                Ok(())
            }
            Ok(answer) => Err(format!("{path} answered {}", answer.code())),
            Err(Silence::NotAnswered) => Ok(()),
            Err(Silence::NotAsked) => Err(format!("{path}: no connection")),
        }
    }

    /// The time of a read that must hold at least `least` items.
    pub(crate) async fn read(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        least: usize,
    ) -> Result<Duration, String> {
        let (answer, took) = self.timed(method, path, body).await?;
        let page = answer.json().ok_or("an answer that is no page")?;
        let items = list(&page, "items").len();
        if items < least {
            return Err(format!("{path} answered {items} items, not {least}"));
        }
        Ok(took)
    }

    /// The identity of the item at `path`, on which the next act on it is made.
    async fn identity(&self, path: &str) -> Result<String, String> {
        let (item, _) = self.timed(Method::Get, path, None).await?;
        let item = item.json().ok_or("an answer that is no item")?;
        let identity = text(&item, "identity").ok_or("an item without its identity")?;
        Ok(identity.to_owned())
    }

    /// The time of the act `request` of the item at `path`, on its state now, with `members`. An
    /// act without an answer may have been done: the item is read, and says it.
    pub(crate) async fn act(
        &self,
        path: &str,
        request: &str,
        members: Vec<(String, Node)>,
    ) -> Result<Duration, String> {
        let on = self.identity(path).await?;
        let mut all = vec![with_text("on", &on)];
        all.extend(members);
        let body = library_request(request, all);
        let acts = format!("{path}/acts");
        let start = self.site.now();
        while self.site.since(start) < LONGEST_REQUEST {
            let sent = Some((JSON, body.clone()));
            match self
                .browser
                .ask(Method::Post, &acts, &self.session, sent)
                .await
            {
                Ok(answer) if answer.is_done() => {
                    let took = self.site.since(start);
                    let item = answer.json().ok_or("an answer that is no item")?;
                    let is_item = member(&item, "id").is_some();
                    return is_item.then_some(took).ok_or("no item answered".to_owned());
                }
                again => self.may_ask_again(&acts, again).await?,
            }
            if self.identity(path).await? != on {
                return Ok(self.site.since(start));
            }
        }
        Err(format!("{acts}: not done in {LONGEST_REQUEST:?}"))
    }
}
