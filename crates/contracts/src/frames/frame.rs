//! One frame: its header and its payload (CON-32.2).

use std::fmt;

/// The bytes of the header of a frame: 1 of its kind, 4 of its ask and 4 of its length.
pub const FRAME_HEADER_BYTES: usize = 9;

/// The most bytes of the payload of a frame: 1 MiB.
pub const MOST_PAYLOAD_BYTES: usize = 1024 * 1024;

/// The position of an ask in `asks`, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AskPosition(pub u32);

/// The kind of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    /// A whole `ceyx.panel_result` as JSON: the only frame of its ask.
    Result,
    /// The fields of the answer known before its rows.
    Head,
    /// The next bytes of the Arrow stream of the ask, exactly as Accipiter sent them.
    Rows,
    /// The rest of the answer, and the verdict.
    Tail,
    /// Nothing: the call is alive.
    Beat,
    /// The last frame of a call.
    End,
}

impl FrameKind {
    /// Every kind, in the order of its byte.
    pub const ALL: [Self; 6] = [
        Self::Result,
        Self::Head,
        Self::Rows,
        Self::Tail,
        Self::Beat,
        Self::End,
    ];

    /// The byte of the kind in the header.
    ///
    /// ```
    /// use ceyx_contracts::frames::FrameKind;
    ///
    /// assert_eq!(FrameKind::ALL.map(FrameKind::byte), [1, 2, 3, 4, 5, 6]);
    /// ```
    #[must_use]
    pub const fn byte(self) -> u8 {
        match self {
            Self::Result => 1,
            Self::Head => 2,
            Self::Rows => 3,
            Self::Tail => 4,
            Self::Beat => 5,
            Self::End => 6,
        }
    }
}

/// A frame, ready to be written: its header, then its payload. Its `Debug` shows nothing of the
/// payload, which may hold the values of a result (ENG-3.10).
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    /// The kind.
    kind: FrameKind,
    /// The ask.
    ask: AskPosition,
    /// The length of the payload.
    length: u32,
    /// The payload.
    payload: Vec<u8>,
}

impl Frame {
    /// The frame of `kind` for `ask` with `payload`, or `None` when it is over
    /// [`MOST_PAYLOAD_BYTES`].
    pub(super) fn new(kind: FrameKind, ask: AskPosition, payload: Vec<u8>) -> Option<Self> {
        let fits = payload.len() <= MOST_PAYLOAD_BYTES;
        let length = u32::try_from(payload.len()).ok().filter(|_| fits)?;
        Some(Self {
            kind,
            ask,
            length,
            payload,
        })
    }

    /// The kind of the frame.
    ///
    /// ```
    /// use ceyx_contracts::frames::{CallFrames, FrameKind};
    ///
    /// assert_eq!(CallFrames::new(1).unwrap().beat().unwrap().kind(), FrameKind::Beat);
    /// ```
    #[must_use]
    pub const fn kind(&self) -> FrameKind {
        self.kind
    }

    /// The 9 bytes of its header: the kind, the ask and the length of the payload, the numbers
    /// unsigned and big-endian.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert_eq!(CallFrames::new(1).unwrap().beat().unwrap().header(), [5, 0, 0, 0, 0, 0, 0, 0, 0]);
    /// ```
    #[must_use]
    pub const fn header(&self) -> [u8; FRAME_HEADER_BYTES] {
        let ask = self.ask.0.to_be_bytes();
        let length = self.length.to_be_bytes();
        [
            self.kind.byte(),
            ask[0],
            ask[1],
            ask[2],
            ask[3],
            length[0],
            length[1],
            length[2],
            length[3],
        ]
    }

    /// Its payload.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(1).unwrap().beat().unwrap().payload().is_empty());
    /// ```
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Its payload, taken: what is written after the header, without copying it.
    ///
    /// ```
    /// use ceyx_contracts::frames::CallFrames;
    ///
    /// assert!(CallFrames::new(1).unwrap().beat().unwrap().into_payload().is_empty());
    /// ```
    #[must_use]
    pub fn into_payload(self) -> Vec<u8> {
        self.payload
    }
}

impl fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Frame")
            .field("kind", &self.kind)
            .field("ask", &self.ask)
            .field("length", &self.length)
            .finish_non_exhaustive()
    }
}
