//! A page of a list, `ceyx.page`: at most `limit` items after the cursor, and the cursor of the
//! next page when more remain (CON-64.1, CON-64.2, CON-31): the lists of the library and of
//! Administration.

use std::cmp::Ordering;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    PageContract, PageDocument, PageItem, PageItemContract, write_page,
};
use ceyx_http_server::{Reply, ReplyBody, Status};

use crate::cursor::{CursorKeys, CursorList, CursorPlace, read_cursor, write_cursor};

/// The version of `ceyx.page` written (CON-64).
const PAGE_VERSION: &str = "1.0.0";

/// The order of a list: of two items, each its order key and its `id`.
pub(crate) type Order<'o> = dyn Fn((&str, &str), (&str, &str)) -> Ordering + 'o;

/// An item of a list, in the order of the list: its order key, its `id` and its document.
pub(crate) struct PageEntry {
    /// The order key (CON-31.2).
    pub(crate) key: String,
    /// The `id`.
    pub(crate) id: String,
    /// The document, whole.
    pub(crate) document: Node,
}

/// How a page is cut: the cursor asked, the parameters it was made with, the limit and the
/// instant.
pub(crate) struct Cut<'a> {
    /// The keys of the cursors.
    pub(crate) keys: &'a CursorKeys,
    /// The cursor `after`, if given.
    pub(crate) after: Option<&'a str>,
    /// The list the cursor serves: its route, its person and its parameters (CON-31.2).
    pub(crate) list: CursorList<'a>,
    /// The most items of the page.
    pub(crate) limit: usize,
    /// The instant of the request.
    pub(crate) now: WallTime,
}

/// The page of `entries`, in the order `order` gives, that starts after the cursor of `cut`,
/// as the answer 200 (CON-31.3: paging is by key, never by position).
///
/// # Errors
///
/// `CYX_HTTP_CURSOR_INVALID` for a cursor that is not one of this list (CON-31.2);
/// [`Failure::internal`] when a cursor cannot be written.
pub(crate) fn page_reply(
    entries: Vec<PageEntry>,
    contract: PageItemContract,
    cut: &Cut<'_>,
    order: &Order<'_>,
) -> Result<Reply, Failure> {
    let start = cut
        .after
        .map(|text| read_cursor(cut.keys, text, &cut.list, cut.now))
        .transpose()?;
    let mut remaining = entries.into_iter().filter(|entry| {
        start.as_ref().is_none_or(|place| {
            order((&entry.key, &entry.id), (&place.order_key, &place.id)) == Ordering::Greater
        })
    });
    let kept: Vec<PageEntry> = remaining.by_ref().take(cut.limit).collect();
    let after = match (kept.last(), remaining.next()) {
        (Some(last), Some(_)) => {
            let place = CursorPlace {
                order_key: last.key.clone(),
                id: last.id.clone(),
            };
            Some(write_cursor(cut.keys, &place, &cut.list, cut.now)?)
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
