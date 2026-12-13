//! Compression (ADM-8.12, CON-29.8): what a caller accepts in `Accept-Encoding` (RFC 9110,
//! 12.5.3), gzip of a JSON answer of 1 KiB or more, and the choice among the files compressed
//! when the application was built.

use std::io::Write;

use ceyx_contracts::error::Failure;
use flate2::Compression;
use flate2::write::GzEncoder;

use crate::request::RequestHead;

/// The smallest JSON answer that is compressed, in bytes: 1 KiB (CON-29.8).
const SMALLEST_COMPRESSED_JSON: usize = 1_024;

/// The header that lists the codings a caller accepts.
const ACCEPT_ENCODING_HEADER: &str = "Accept-Encoding";

/// The weight of a coding listed without one, in thousandths.
const FULL_WEIGHT: u16 = 1_000;

/// A coding of a body (RFC 9110, 8.4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentCoding {
    /// Brotli (RFC 7932): `br`.
    Brotli,
    /// gzip (RFC 1952): `gzip`.
    Gzip,
}

impl ContentCoding {
    /// The name of the coding in `Content-Encoding`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Brotli => "br",
            Self::Gzip => "gzip",
        }
    }

    /// Whether `name`, compared without regard to ASCII case, names this coding; `x-gzip` is
    /// gzip (RFC 9110, 8.4.1.3).
    fn is_named(self, name: &[u8]) -> bool {
        match self {
            Self::Brotli => name.eq_ignore_ascii_case(b"br"),
            Self::Gzip => {
                name.eq_ignore_ascii_case(b"gzip") || name.eq_ignore_ascii_case(b"x-gzip")
            }
        }
    }
}

/// The codings a request accepts, each with its weight in thousandths (RFC 9110, 12.4.2).
/// A request without `Accept-Encoding` accepts none: its answers are not compressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcceptedCodings {
    /// The weight of Brotli.
    brotli: u16,
    /// The weight of gzip.
    gzip: u16,
}

impl AcceptedCodings {
    /// The codings `head` accepts: the weight its `Accept-Encoding` lines give each coding,
    /// else the weight of `*`, else 0. A member whose weight is not in the form of RFC 9110
    /// is ignored.
    #[must_use]
    pub fn of(head: &RequestHead) -> Self {
        let members: Vec<(&[u8], u16)> = head
            .values(ACCEPT_ENCODING_HEADER)
            .flat_map(|line| line.split(|byte| *byte == b','))
            .filter_map(member)
            .collect();
        let weight = |coding: ContentCoding| {
            let named = members
                .iter()
                .find(|(name, _)| coding.is_named(name))
                .or_else(|| members.iter().find(|(name, _)| *name == b"*"));
            named.map_or(0, |(_, weight)| *weight)
        };
        Self {
            brotli: weight(ContentCoding::Brotli),
            gzip: weight(ContentCoding::Gzip),
        }
    }

    /// Whether `coding` is accepted: its weight is above 0.
    #[must_use]
    pub const fn accepts(self, coding: ContentCoding) -> bool {
        self.weight(coding) > 0
    }

    /// The weight of `coding`, in thousandths.
    const fn weight(self, coding: ContentCoding) -> u16 {
        match coding {
            ContentCoding::Brotli => self.brotli,
            ContentCoding::Gzip => self.gzip,
        }
    }

    /// Of the codings of `available`, the accepted one of the greatest weight, Brotli before
    /// gzip at the same weight; `None` when none is accepted.
    #[must_use]
    pub fn choose(self, available: &[ContentCoding]) -> Option<ContentCoding> {
        [ContentCoding::Brotli, ContentCoding::Gzip]
            .into_iter()
            .filter(|coding| available.contains(coding) && self.accepts(*coding))
            .reduce(|best, coding| {
                if self.weight(coding) > self.weight(best) {
                    coding
                } else {
                    best
                }
            })
    }
}

/// The name and the weight of one member of `Accept-Encoding`, or `None` when it is empty or
/// its weight is not in the form `0`, `0.ddd`, `1` or `1.000` (at most three decimals).
fn member(text: &[u8]) -> Option<(&[u8], u16)> {
    let mut parts = text.split(|byte| *byte == b';').map(<[u8]>::trim_ascii);
    let name = parts.next().filter(|name| !name.is_empty())?;
    let mut weight = FULL_WEIGHT;
    for parameter in parts {
        let Some(value) = parameter
            .strip_prefix(b"q=")
            .or_else(|| parameter.strip_prefix(b"Q="))
        else {
            continue;
        };
        weight = parse_weight(value)?;
    }
    Some((name, weight))
}

/// The weight `text` in thousandths, in the form of RFC 9110, 12.4.2.
fn parse_weight(text: &[u8]) -> Option<u16> {
    let (whole, decimals) = match text.split_first()? {
        (b'0', rest) => (0, rest),
        (b'1', rest) => (FULL_WEIGHT, rest),
        _ => return None,
    };
    let decimals = match decimals.split_first() {
        None => return Some(whole),
        Some((b'.', decimals)) => decimals,
        Some(_) => return None,
    };
    if decimals.len() > 3 || !decimals.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let thousandths = decimals
        .iter()
        .chain(std::iter::repeat_n(&b'0', 3 - decimals.len()))
        .fold(0_u16, |total, digit| total * 10 + u16::from(digit - b'0'));
    if whole == FULL_WEIGHT && thousandths != 0 {
        return None;
    }
    Some(whole + thousandths)
}

/// The JSON body `body` as it is sent to a caller that accepts `accepted`: gzip when it is of
/// 1 KiB or more and gzip is accepted, else as it is (CON-29.8). The compression is the same
/// on every platform: no time and no system is written in the gzip header.
///
/// # Errors
///
/// `CYX_INTERNAL` when the compression fails.
pub(crate) fn json_body(
    body: Vec<u8>,
    accepted: AcceptedCodings,
) -> Result<(Vec<u8>, Option<ContentCoding>), Failure> {
    if body.len() < SMALLEST_COMPRESSED_JSON || !accepted.accepts(ContentCoding::Gzip) {
        return Ok((body, None));
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&body).map_err(|_| Failure::internal())?;
    let compressed = encoder.finish().map_err(|_| Failure::internal())?;
    Ok((compressed, Some(ContentCoding::Gzip)))
}
