//! One page of `ListObjectsV2` (STO-4.8, STO-4.18): whether it is truncated, its token and its
//! keys. Every other element is skipped with what it holds.

use ceyx_contracts::error::Failure;

use super::failures::unavailable;
use super::xml_reader::{XmlEvent, read_events};

/// The root of a page.
const ROOT: &str = "ListBucketResult";

/// The element that says whether more pages follow.
const IS_TRUNCATED: &str = "IsTruncated";

/// The element of the token of the next page.
const NEXT_TOKEN: &str = "NextContinuationToken";

/// The element of one object.
const CONTENTS: &str = "Contents";

/// The element of the key of an object.
const KEY: &str = "Key";

/// A page read.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ListPage {
    /// The keys of the page, in its order.
    pub(super) keys: Vec<String>,
    /// The token of the next page; `None` on the last page.
    pub(super) next_token: Option<String>,
}

/// The text a page gives for each element it reads.
#[derive(Default)]
struct Read {
    /// The text of `IsTruncated`, once met.
    is_truncated: Option<String>,
    /// The text of `NextContinuationToken`, once met.
    next_token: Option<String>,
    /// The text of each `Key` of a `Contents`.
    keys: Vec<String>,
}

/// The page of `document`.
///
/// # Errors
///
/// `CYX_STO_UNAVAILABLE` when the reader refuses `document`, its root is not
/// `ListBucketResult`, `IsTruncated` is missing, repeated or neither `true` nor `false`, or the
/// page is truncated without a token.
pub(super) fn read_list_page(document: &[u8]) -> Result<ListPage, Failure> {
    let mut path: Vec<String> = Vec::new();
    let mut read = Read::default();
    for event in read_events(document)? {
        match event {
            XmlEvent::Start(name) => {
                path.push(name);
                start(&path, &mut read)?;
            }
            XmlEvent::End => {
                path.pop();
            }
            XmlEvent::Text(text) => {
                if let Some(target) = text_target(&path, &mut read) {
                    target.push_str(&text);
                }
            }
        }
    }
    let next_token = read.next_token.filter(|token| !token.is_empty());
    match read.is_truncated.as_deref() {
        Some("true") => Ok(ListPage {
            keys: read.keys,
            next_token: Some(next_token.ok_or_else(unavailable)?),
        }),
        Some("false") => Ok(ListPage {
            keys: read.keys,
            next_token: None,
        }),
        _ => Err(unavailable()),
    }
}

/// Opens what the element that ends `path` gives.
fn start(path: &[String], read: &mut Read) -> Result<(), Failure> {
    let names: Vec<&str> = path.iter().map(String::as_str).collect();
    match names.as_slice() {
        [root] if *root != ROOT => Err(unavailable()),
        [ROOT, IS_TRUNCATED] => opened(&mut read.is_truncated),
        [ROOT, NEXT_TOKEN] => opened(&mut read.next_token),
        [ROOT, CONTENTS, KEY] => {
            read.keys.push(String::new());
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Opens `field`, which a page gives once.
fn opened(field: &mut Option<String>) -> Result<(), Failure> {
    if field.is_some() {
        return Err(unavailable());
    }
    *field = Some(String::new());
    Ok(())
}

/// Where the text directly inside the element that ends `path` goes; `None` when it is
/// skipped.
fn text_target<'a>(path: &[String], read: &'a mut Read) -> Option<&'a mut String> {
    let names: Vec<&str> = path.iter().map(String::as_str).collect();
    match names.as_slice() {
        [ROOT, IS_TRUNCATED] => read.is_truncated.as_mut(),
        [ROOT, NEXT_TOKEN] => read.next_token.as_mut(),
        [ROOT, CONTENTS, KEY] => read.keys.last_mut(),
        _ => None,
    }
}
