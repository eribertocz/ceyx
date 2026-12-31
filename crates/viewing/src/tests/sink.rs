//! A browser: it keeps the frames of a call in the order they are written.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ceyx_contracts::document::Node;
use ceyx_contracts::frames::{Frame, FrameKind};

use super::laboratory::read;
use crate::view::node::{items, member, text};
use crate::{FrameSink, Sent, SinkFuture};

/// What a browser received.
#[derive(Default)]
pub(super) struct Browser {
    /// The frames: their kind, their ask and their payload.
    frames: Mutex<Vec<(FrameKind, u32, Vec<u8>)>>,
    /// Whether it takes no more.
    pub(super) is_slow: AtomicBool,
    /// Whether it left.
    pub(super) is_closed: AtomicBool,
}

impl FrameSink for Browser {
    fn send(&self, frame: Frame) -> SinkFuture<'_> {
        Box::pin(async move {
            while self.is_slow.load(Ordering::SeqCst) {
                tokio::task::yield_now().await;
            }
            if self.is_closed.load(Ordering::SeqCst) {
                return Sent::Closed;
            }
            let [_, ask @ .., _, _, _, _] = frame.header();
            let kind = frame.kind();
            let mut frames = self.frames.lock().unwrap();
            frames.push((kind, u32::from_be_bytes(ask), frame.into_payload()));
            Sent::Queued
        })
    }
}

impl Browser {
    /// The kinds of the frames of `ask` until now.
    pub(super) fn kinds(&self, ask: u32) -> Vec<FrameKind> {
        let frames = self.frames.lock().unwrap();
        let of_ask = frames.iter().filter(|(_, of, _)| *of == ask);
        of_ask.map(|(kind, ..)| *kind).collect()
    }

    /// Each kind and ask, in order.
    pub(super) fn order(&self) -> Vec<(FrameKind, u32)> {
        let frames = self.frames.lock().unwrap();
        frames.iter().map(|(kind, ask, _)| (*kind, *ask)).collect()
    }

    /// The document of the frames `kind` of `ask`.
    pub(super) fn document(&self, kind: FrameKind, ask: u32) -> Option<Node> {
        let frames = self.frames.lock().unwrap();
        let mut found = frames.iter();
        let (.., payload) = found.find(|(of, number, _)| *of == kind && *number == ask)?;
        Some(read(std::str::from_utf8(payload).unwrap()))
    }

    /// The answer of `ask` that came whole.
    pub(super) fn answer(&self, ask: u32) -> Node {
        self.document(FrameKind::Result, ask).expect("an answer")
    }

    /// The state of every whole answer, by its ask.
    pub(super) fn states(&self) -> BTreeMap<u32, String> {
        let asks = self.order().into_iter();
        asks.filter(|(kind, _)| matches!(kind, FrameKind::Result | FrameKind::Tail))
            .map(|(kind, ask)| {
                let document = self.document(kind, ask).unwrap();
                let state = text(&document, "state").unwrap_or("failed");
                (ask, state.to_owned())
            })
            .collect()
    }

    /// The bytes of the rows of `ask`.
    pub(super) fn rows(&self, ask: u32) -> Vec<u8> {
        let frames = self.frames.lock().unwrap();
        let rows = frames.iter();
        rows.filter(|(kind, of, _)| *kind == FrameKind::Rows && *of == ask)
            .flat_map(|(.., payload)| payload.clone())
            .collect()
    }

    /// How many answers the `end` counts; `None` without one.
    pub(super) fn end(&self) -> Option<i64> {
        let end = self.document(FrameKind::End, 0)?;
        crate::view::node::integer(&end, "answered").or_else(|| panic!("{end:?}"))
    }

    /// Waits until `ask` has a frame of `kind`.
    pub(super) async fn has(&self, kind: FrameKind, ask: u32) {
        while !self.order().contains(&(kind, ask)) {
            tokio::task::yield_now().await;
        }
    }
}

/// The code of the error of `document`.
pub(super) fn code(document: &Node) -> &str {
    let error = member(document, "error").expect("an error");
    text(error, "code").expect("a code")
}

/// How many `name` a document has.
pub(super) fn count(document: &Node, name: &str) -> usize {
    items(document, name).len()
}
