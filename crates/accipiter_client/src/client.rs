//! The client: what a server knows of its own calls to Accipiter, and how it makes one.

use std::sync::Arc;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_http_client::{HttpClient, Method, OutboundCall};
use ceyx_text::collation::InterfaceLanguage;

use crate::ask::Ask;
use crate::brake::Brake;
use crate::caller::Caller;
use crate::catalog::{Catalog, CatalogPages};
use crate::course::{Course, unreadable};
use crate::document::MOST_LARGE_BYTES;
use crate::failure::CallFailure;
use crate::outcome::Called;
use crate::retry_budget::RetryBudget;

/// The page of the catalog, of as many elements as Accipiter gives at once (Accipiter DIS-2.4a).
const CATALOG_PAGE: &str = "/v1/catalog?limit=500";

/// The most pages of a catalog read: pages that never end are no catalog.
const MOST_CATALOG_PAGES: u32 = 1_000;

/// The one Accipiter of the installation, reached over HTTP. It holds what a server must know of its
/// own calls: the tokens refused (SGN-5.7) and the retries made (PRF-5.4). A server has one.
pub struct AccipiterClient {
    /// The address, without its last `/`.
    pub(crate) address: String,
    /// The door of the calls.
    pub(crate) http: HttpClient,
    /// The clock of the limits, the waits and the windows.
    pub(crate) clock: Arc<dyn Clock>,
    /// The randomness of the waits (PRF-5.5).
    pub(crate) randomness: Arc<dyn Randomness>,
    /// What keeps a call from leaving.
    pub(crate) brake: Brake,
    /// The retries it may make.
    pub(crate) budget: RetryBudget,
}

impl AccipiterClient {
    /// The client of the Accipiter at `address` (CFG-4.1), whose calls leave through `http`, which
    /// counts its limits on `clock` too.
    #[must_use]
    pub fn new(
        address: &str,
        http: HttpClient,
        clock: Arc<dyn Clock>,
        randomness: Arc<dyn Randomness>,
    ) -> Self {
        Self {
            address: address.strip_suffix('/').unwrap_or(address).to_owned(),
            http,
            clock,
            randomness,
            brake: Brake::default(),
            budget: RetryBudget::default(),
        }
    }

    /// Makes the one request `ask`, reads its whole answer with `read` and gives what came of it.
    pub(crate) async fn read<T>(
        &self,
        ask: Result<Ask<'_>, CallFailure>,
        read: impl FnOnce(&[u8]) -> Option<T> + Send,
    ) -> Called<T> {
        let mut course = Course::new(self);
        let outcome = match ask {
            Err(failure) => Err(failure),
            Ok(ask) => course
                .whole(&ask)
                .await
                .and_then(|body| read(&body).ok_or_else(|| unreadable(ask.call))),
        };
        course.end(outcome)
    }

    /// Every page of the catalog of `caller` in `language`, from the first.
    pub(crate) async fn catalog_pages(
        &self,
        course: &mut Course<'_>,
        caller: &Caller,
        language: InterfaceLanguage,
    ) -> Result<Catalog, CallFailure> {
        let not_a_page = || unreadable(OutboundCall::Accipiter);
        let ask = |path: String| {
            Ask::new(OutboundCall::Accipiter, Method::Get, path, Some(caller))
                .in_language(language)
                .at_most(MOST_LARGE_BYTES)
        };
        let body = course.whole(&ask(CATALOG_PAGE.to_owned())).await?;
        let mut pages = CatalogPages::first(&body).ok_or_else(not_a_page)?;
        for _ in 1..MOST_CATALOG_PAGES {
            let Some(cursor) = pages.cursor.take() else {
                return Ok(pages.whole());
            };
            let path = format!("{CATALOG_PAGE}&cursor={}", percent_encoded(&cursor));
            let body = course.whole(&ask(path)).await?;
            pages.next(&body).ok_or_else(not_a_page)?;
        }
        Err(not_a_page())
    }
}

/// `text` as the value of a parameter of an address: every byte but the unreserved ones escaped
/// (RFC 3986).
fn percent_encoded(text: &str) -> String {
    let escaped = text.bytes().map(|byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            char::from(byte).to_string()
        } else {
            format!("%{byte:02X}")
        }
    });
    escaped.collect()
}
