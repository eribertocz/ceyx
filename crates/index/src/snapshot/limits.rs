//! The limits of a snapshot and of its parts (CON-54.5, CON-55.4).

use ceyx_contracts::document::ContractName;

use crate::library::read_strict;

/// The most bytes and the greatest depth of a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limits {
    /// The most bytes, a MB being 10^6 bytes.
    pub(super) bytes: u64,
    /// The greatest depth, the root object being 1.
    pub(super) depth: u32,
}

/// The limits of a `ceyx.snapshot` (CON-54.5): 8 MB, depth 4.
pub(super) const SNAPSHOT_LIMITS: Limits = Limits {
    bytes: 8_000_000,
    depth: 4,
};

/// The limits of a `ceyx.snapshot_part` (CON-55.4): 64 MB, depth 16.
pub(super) const PART_LIMITS: Limits = Limits {
    bytes: 64_000_000,
    depth: 16,
};

/// Whether `bytes` read strictly as a `contract` within `limits`.
pub(super) fn fits(bytes: &[u8], contract: ContractName, limits: Limits) -> bool {
    read_strict(bytes, contract, limits.bytes, limits.depth).is_ok()
}
