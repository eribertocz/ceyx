//! The fingerprint `acc-fp1` of a result (Accipiter RCP-3.3b), which a receipt signs. It is
//! written from Accipiter's published construction and tested against Accipiter's own vectors;
//! Ceyx's own, which the receipt check brings, shares no code with it, so neither hides a defect
//! of the other.

use std::fmt;

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::hkdf::{HKDF_SHA512, KeyType, Salt};

use crate::column::Column;
use crate::rows::Rows;

/// The lanes of the sum `LtHash32`.
const LANES: usize = 1_024;

/// The bytes of an element hash: four for each lane.
const ELEMENT_BYTES: usize = LANES * 4;

/// The salt of the element hash.
const SALT: &[u8] = b"acc-fp1";

/// The context of the element hash.
const INFO: &[&[u8]] = &[b"acc-fp1 lthash32"];

/// The fingerprint could not be computed: the cryptographic library refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FingerprintFailure;

impl fmt::Display for FingerprintFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the fingerprint could not be computed")
    }
}

impl std::error::Error for FingerprintFailure {}

/// The length of an element hash, as the library asks for it.
struct ElementLength;

impl KeyType for ElementLength {
    fn len(&self) -> usize {
        ELEMENT_BYTES
    }
}

/// The fingerprint of the result with `columns` and `rows`, with every processor of the machine.
///
/// # Errors
///
/// [`FingerprintFailure`] when the library refuses, or a thread ends without its sum.
pub fn fingerprint(columns: &[Column], rows: &dyn Rows) -> Result<String, FingerprintFailure> {
    let total = rows.count();
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let share = total.div_ceil(workers).max(1);
    let sums: Vec<_> = std::thread::scope(|scope| {
        let started: Vec<_> = (0..total)
            .step_by(share)
            .map(|first| scope.spawn(move || sum_of(rows, first, (first + share).min(total))))
            .collect();
        started
            .into_iter()
            .map(|thread| thread.join().map_err(|_| FingerprintFailure)?)
            .collect::<Result<_, _>>()
    })?;
    let mut sum = vec![0_u32; LANES];
    for part in &sums {
        add(&mut sum, part);
    }
    let mut bytes = schema_hash(columns).as_ref().to_vec();
    bytes.extend((total as u64).to_be_bytes());
    bytes.extend(sum.iter().flat_map(|lane| lane.to_le_bytes()));
    Ok(format!(
        "acc-fp1:{}",
        hexadecimal(digest(&SHA256, &bytes).as_ref())
    ))
}

/// The sum of the element hashes of the rows from `first` to before `last`.
fn sum_of(rows: &dyn Rows, first: usize, last: usize) -> Result<Vec<u32>, FingerprintFailure> {
    let salt = Salt::new(HKDF_SHA512, SALT);
    let mut sum = vec![0_u32; LANES];
    let mut hash = vec![0_u8; ELEMENT_BYTES];
    let mut encoded = Vec::new();
    for place in first..last {
        encoded.clear();
        for cell in rows.row(place) {
            cell.encode(&mut encoded);
        }
        salt.extract(&encoded)
            .expand(INFO, ElementLength)
            .and_then(|element| element.fill(&mut hash))
            .map_err(|_| FingerprintFailure)?;
        let (lanes, _) = hash.as_chunks::<4>();
        for (lane, bytes) in sum.iter_mut().zip(lanes) {
            *lane = lane.wrapping_add(u32::from_le_bytes(*bytes));
        }
    }
    Ok(sum)
}

/// Adds `part` to `sum`, lane by lane.
fn add(sum: &mut [u32], part: &[u32]) {
    for (lane, more) in sum.iter_mut().zip(part) {
        *lane = lane.wrapping_add(*more);
    }
}

/// The hash of the names, the types and the nullability of `columns`.
fn schema_hash(columns: &[Column]) -> aws_lc_rs::digest::Digest {
    let mut bytes = length(columns.len()).to_vec();
    for column in columns {
        let logical_type = serde_json::Value::Object(column.logical_type.members()).to_string();
        for text in [&column.name, &logical_type] {
            bytes.extend(length(text.len()));
            bytes.extend(text.as_bytes());
        }
        bytes.push(u8::from(column.nullable));
    }
    digest(&SHA256, &bytes)
}

/// A count or a length, in four bytes in network order.
fn length(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_be_bytes()
}

/// `bytes` in lower-case hexadecimal.
#[must_use]
pub fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a `String` never fails.
        let _ = write!(text, "{byte:02x}");
        text
    })
}
