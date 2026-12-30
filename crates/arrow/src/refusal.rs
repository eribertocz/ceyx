//! Why bytes are not a whole Arrow stream of a result.

/// The bytes of a stream are not a whole result. It is not a code: the module that reads turns it
/// into its own, `CYX_RCT_INVALID` for a result on its way to a person (RCT-2.5). It holds nothing
/// of the bytes (ENG-3.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamRefusal {
    /// The bytes are not an Arrow stream.
    NotArrow,
    /// A column is of a type Accipiter does not give (CON-10.15).
    ColumnType,
    /// The stream ended without its end marker (RCT-2.7).
    EndMissing,
    /// One message of the stream has more bytes than a request may use (PRF-3.2).
    MessageTooLarge,
}
