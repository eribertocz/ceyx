//! The limits of a document checked before it is read further (CON-1.13).

/// The greatest depth a contract may set (CON-1.13).
const DEEPEST: u32 = 100;

/// The maximum size of a document in bytes: never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaxDocumentBytes(u64);

impl MaxDocumentBytes {
    /// The limit of `bytes` bytes, or `None` for 0.
    #[must_use]
    pub const fn new(bytes: u64) -> Option<Self> {
        if bytes == 0 { None } else { Some(Self(bytes)) }
    }

    /// The number of bytes.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// The maximum depth of nested objects and lists: 1 to 100. The root object has depth 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaxDepth(u32);

impl MaxDepth {
    /// The depth `depth`, or `None` outside 1 to 100.
    #[must_use]
    pub const fn new(depth: u32) -> Option<Self> {
        if depth >= 1 && depth <= DEEPEST {
            Some(Self(depth))
        } else {
            None
        }
    }

    /// The depth.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// The limits of the document of one contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DocumentLimits {
    /// The maximum size, in bytes.
    pub bytes: MaxDocumentBytes,
    /// The maximum depth.
    pub depth: MaxDepth,
}
