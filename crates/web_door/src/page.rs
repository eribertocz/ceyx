//! A page of a list, `ceyx.page`: at most `limit` items after the cursor and at most 16 MiB, and
//! the cursor of the next page when more remain (CON-64.1, CON-64.2, CON-64.6, CON-31). The lists
//! of the library and of Administration are cut by [`Cut`]; the activity log, which its
//! module cuts, ends its page with [`within_size`].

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

/// The most bytes of a page: 16 MiB (CON-64.6).
const MOST_BYTES: usize = 16 * 1_024 * 1_024;

/// The bytes kept for what a page holds besides its items: its longest cursor, of 2 048
/// characters, its contract and its version.
const ENVELOPE_BYTES: usize = 4 * 1_024;

/// How many of `documents`, from the first, a page holds within its size (CON-64.6): it ends
/// before the one that would pass it, and holds at least one when there is one.
pub(crate) fn within_size<'a>(documents: impl Iterator<Item = &'a Node>) -> usize {
    let mut left = MOST_BYTES - ENVELOPE_BYTES;
    let mut count = 0;
    for document in documents {
        let bytes = canonical_bytes(document).len() + 1;
        if count > 0 && bytes > left {
            break;
        }
        left = left.saturating_sub(bytes);
        count += 1;
    }
    count
}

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

impl Cut<'_> {
    /// The place in the order after which the page starts, that the cursor names, `None` for the
    /// first page.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_CURSOR_INVALID` for a cursor that is not one of this list (CON-31.2).
    pub(crate) fn start(&self) -> Result<Option<CursorPlace>, Failure> {
        self.after
            .map(|text| read_cursor(self.keys, text, &self.list, self.now))
            .transpose()
    }

    /// The answer 200 whose page is `taken`, items `contract`, or as many of them as its size
    /// holds (CON-64.6), with the cursor of the next one when `more` remain or one was left.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the cursor cannot be written.
    pub(crate) fn reply(
        &self,
        mut taken: Vec<PageEntry>,
        more: bool,
        contract: PageItemContract,
    ) -> Result<Reply, Failure> {
        let count = within_size(taken.iter().map(|entry| &entry.document));
        let more = more || count < taken.len();
        taken.truncate(count);
        let after = match taken.last() {
            Some(last) if more => {
                let place = CursorPlace {
                    order_key: last.key.clone(),
                    id: last.id.clone(),
                };
                Some(write_cursor(self.keys, &place, &self.list, self.now)?)
            }
            _ => None,
        };
        let document = PageDocument {
            after,
            contract: PageContract::CeyxPage,
            contract_version: PAGE_VERSION.to_owned(),
            items: taken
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
pub(crate) fn page_reply(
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
    let taken: Vec<PageEntry> = remaining.by_ref().take(cut.limit).collect();
    let more = remaining.next().is_some();
    cut.reply(taken, more, contract)
}

#[cfg(test)]
mod tests {
    use ceyx_contracts::document::Node;

    use super::within_size;

    #[test]
    fn con_64_6_a_page_holds_at_least_one_item_and_ends_before_the_one_that_passes_16_mib() {
        let of = |mebibytes: usize| Node::Text("a".repeat(mebibytes * 1_024 * 1_024));
        let count = |sizes: &[usize]| {
            let documents: Vec<Node> = sizes.iter().map(|size| of(*size)).collect();
            within_size(documents.iter())
        };
        assert_eq!(count(&[]), 0);
        assert_eq!(count(&[5, 5, 5]), 3);
        assert_eq!(count(&[5, 5, 6, 1]), 2, "nothing is left out in between");
        assert_eq!(count(&[17, 1]), 1);
    }
}
