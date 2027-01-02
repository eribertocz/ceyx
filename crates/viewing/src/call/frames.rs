//! Where a call writes its frames, in their order, while it still listens to what it is told
//! (CON-32.2, CON-32.6).

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Sleep};
use ceyx_contracts::frames::{CallFrames, Frame, FrameRefusal};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::opening::Control;
use crate::sink::{FrameSink, Sent};

/// The silence after which a `beat` is written (CON-32.2).
const BEAT: Duration = Duration::from_secs(15);

/// The call ended without its `end`: its browser left, its session ended, or it takes no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Over;

/// The frames of a call.
pub(super) struct Writing<'a> {
    /// Where they go.
    sink: &'a dyn FrameSink,
    /// Their order.
    pub(super) frames: CallFrames,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// What the call is told.
    control: UnboundedReceiver<Control>,
    /// The asks cancelled while a frame was written.
    cancelled: Vec<String>,
    /// When the last frame was written.
    last: MonotonicInstant,
    /// After when a frame that is not taken ends the call.
    last_moment: Sleep,
}

impl<'a> Writing<'a> {
    /// Writes `frames` on `sink`, told by `control`; a frame not taken after `time` ends the call.
    pub(super) fn new(
        sink: &'a dyn FrameSink,
        frames: CallFrames,
        control: UnboundedReceiver<Control>,
        (clock, time): (Arc<dyn Clock>, Duration),
    ) -> Self {
        Self {
            sink,
            frames,
            control,
            cancelled: Vec::new(),
            last: clock.monotonic(),
            last_moment: clock.sleep(time),
            clock,
        }
    }

    /// The next ask cancelled; ends when the call is over.
    pub(super) async fn told(&mut self) -> Result<String, Over> {
        if !self.cancelled.is_empty() {
            return Ok(self.cancelled.remove(0));
        }
        match self.control.recv().await {
            Some(Control::Cancel(ask)) => Ok(ask),
            Some(Control::Stop) | None => Err(Over),
        }
    }

    /// Waits until the call was silent for the time of a beat.
    pub(super) fn silence(&self) -> Sleep {
        let now = self.clock.monotonic();
        let silent = now.duration_since(self.last).unwrap_or_default();
        self.clock.sleep(BEAT.saturating_sub(silent))
    }

    /// Writes the frames `made`, which go together.
    ///
    /// # Errors
    ///
    /// [`Over`].
    pub(super) async fn write(&mut self, made: Vec<Frame>) -> Result<(), Over> {
        for frame in made {
            let sending = self.sink.send(frame);
            tokio::pin!(sending);
            loop {
                tokio::select! {
                    biased;
                    told = self.control.recv() => match told {
                        Some(Control::Cancel(ask)) => self.cancelled.push(ask),
                        Some(Control::Stop) | None => return Err(Over),
                    },
                    sent = &mut sending => match sent {
                        Sent::Queued => break,
                        Sent::Closed => return Err(Over),
                    },
                    () = &mut self.last_moment => return Err(Over),
                }
            }
            self.last = self.clock.monotonic();
        }
        Ok(())
    }

    /// Writes a beat.
    ///
    /// # Errors
    ///
    /// [`Over`].
    pub(super) async fn beat(&mut self) -> Result<(), Over> {
        let beat = self.frames.beat().map_err(out_of_order)?;
        self.write(vec![beat]).await
    }

    /// Writes the end of the call.
    ///
    /// # Errors
    ///
    /// [`Over`].
    pub(super) async fn end(&mut self) -> Result<(), Over> {
        let end = self.frames.end().map_err(out_of_order)?;
        self.write(vec![end]).await
    }
}

/// A frame that cannot be written where the call is: the call ends without its `end`, and the browser
/// asks again (CON-32.4).
pub(super) fn out_of_order(_: FrameRefusal) -> Over {
    Over
}
