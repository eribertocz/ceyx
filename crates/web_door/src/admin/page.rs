//! A page of a list of Administration, `ceyx.page`: at most a page of items after the cursor,
//! and the cursor of the next page when more remain (CON-64.1, CON-31). The items come already
//! in the order of the list; a cursor holds the order key and the name of the last item
//! delivered, and paging is by key, never by position (CON-31.3).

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

/// An item of a list: its order key, its name and its document.
pub(super) struct Listed {
    /// The order key (CON-31.2).
    pub(super) key: String,
    /// The name that breaks ties: the name of the person's sequence, or the folder's `id`.
    pub(super) id: String,
    /// The document, whole.
    pub(super) document: Node,
}

/// The order of a list: of two items, each its order key and its name.
pub(super) type Order<'o> = dyn Fn((&str, &str), (&str, &str)) -> Ordering + 'o;

/// How a page is cut.
pub(super) struct Cut<'a> {
    /// The keys of the cursors.
    pub(super) keys: &'a CursorKeys,
    /// The cursor `after`, if given.
    pub(super) after: Option<&'a str>,
    /// The list the cursor serves: its route, its person and its parameters (CON-31.2).
    pub(super) list: CursorList<'a>,
    /// The most items of a page.
    pub(super) size: usize,
    /// The instant of the request.
    pub(super) now: WallTime,
}

/// The page of `listed`, already in the order `order` gives, after the cursor of `cut`.
///
/// # Errors
///
/// `CYX_HTTP_CURSOR_INVALID` for a cursor that is not one of this list (CON-31.2);
/// [`Failure::internal`] when a cursor cannot be written.
pub(super) fn page_reply(
    listed: Vec<Listed>,
    contract: PageItemContract,
    cut: &Cut<'_>,
    order: &Order<'_>,
) -> Result<Reply, Failure> {
    let start = cut
        .after
        .map(|text| read_cursor(cut.keys, text, &cut.list, cut.now))
        .transpose()?;
    let mut remaining = listed.into_iter().filter(|item| {
        start.as_ref().is_none_or(|place| {
            order((&item.key, &item.id), (&place.order_key, &place.id)) == Ordering::Greater
        })
    });
    let kept: Vec<Listed> = remaining.by_ref().take(cut.size).collect();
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
            .map(|item| PageItem {
                contract,
                as_read: item.document,
            })
            .collect(),
    };
    let bytes = canonical_bytes(&write_page(&document));
    Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
}
