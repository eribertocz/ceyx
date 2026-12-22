//! A page of a list of the library, `ceyx.page`: at most `limit` items after the cursor, and
//! the cursor of the next page when more remain (CON-64.1, CON-64.2, CON-31).

use std::cmp::Ordering;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    PageContract, PageDocument, PageItem, PageItemContract, write_page,
};
use ceyx_http_server::{Reply, ReplyBody, Status};

use crate::cursor::{CursorKeys, CursorPlace, read_cursor, write_cursor};

/// The version of `ceyx.page` written (CON-64).
const PAGE_VERSION: &str = "1.0.0";

/// The order of a list: of two items, each its order key and its `id`.
pub(super) type Order<'o> = dyn Fn((&str, &str), (&str, &str)) -> Ordering + 'o;

/// An item of a list, in the order of the list: its order key, its `id` and its document.
pub(super) struct PageEntry {
    /// The order key (CON-31.2).
    pub(super) key: String,
    /// The `id`.
    pub(super) id: String,
    /// The document, whole.
    pub(super) document: Node,
}

/// How a page is cut: the cursor asked, the parameters it was made with, the limit and the
/// instant.
pub(super) struct Cut<'a> {
    /// The keys of the cursors.
    pub(super) keys: &'a CursorKeys,
    /// The cursor `after`, if given.
    pub(super) after: Option<&'a str>,
    /// The parameters of the list in their fixed form (CON-31.1).
    pub(super) checked: &'a [u8],
    /// The most items of the page.
    pub(super) limit: usize,
    /// The instant of the request.
    pub(super) now: WallTime,
}

impl Cut<'_> {
    /// The place in the order after which the page starts, that the cursor names, `None` for the
    /// first page.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_CURSOR_INVALID` for a cursor that is not one of these parameters (CON-31.2).
    pub(super) fn start(&self) -> Result<Option<CursorPlace>, Failure> {
        self.after
            .map(|text| read_cursor(self.keys, text, self.checked, self.now))
            .transpose()
    }

    /// The answer 200 whose page is `kept`, items `contract`, with the cursor of the next one
    /// when `more` remain.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the cursor cannot be written.
    pub(super) fn reply(
        &self,
        kept: Vec<PageEntry>,
        more: bool,
        contract: PageItemContract,
    ) -> Result<Reply, Failure> {
        let after = match kept.last() {
            Some(last) if more => {
                let place = CursorPlace {
                    order_key: last.key.clone(),
                    id: last.id.clone(),
                };
                Some(write_cursor(self.keys, &place, self.checked, self.now)?)
            }
            _ => None,
        };
        let document = PageDocument {
            after,
            contract: PageContract::CeyxPage,
            contract_version: PAGE_VERSION.to_owned(),
            items: kept
                .into_iter()
                .map(|entry| PageItem {
                    contract,
                    as_read: entry.document,
                })
                .collect(),
        };
        let bytes = canonical_bytes(&write_page(&document));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }
}

/// The page of `entries`, in the order `order` gives, that starts after the cursor of `cut`,
/// as the answer 200 (CON-31.3: paging is by key, never by position).
///
/// # Errors
///
/// The failures of [`Cut::start`] and of [`Cut::reply`].
pub(super) fn page_reply(
    entries: Vec<PageEntry>,
    contract: PageItemContract,
    cut: &Cut<'_>,
    order: &Order<'_>,
) -> Result<Reply, Failure> {
    let start = cut.start()?;
    let mut remaining = entries.into_iter().filter(|entry| {
        start.as_ref().is_none_or(|place| {
            order((&entry.key, &entry.id), (&place.order_key, &place.id)) == Ordering::Greater
        })
    });
    let kept: Vec<PageEntry> = remaining.by_ref().take(cut.limit).collect();
    let more = remaining.next().is_some();
    cut.reply(kept, more, contract)
}
