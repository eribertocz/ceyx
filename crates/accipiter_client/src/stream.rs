//! The bytes of a result in `arrow` as they arrive (CON-32.2).

use ceyx_http_client::{OpenAnswer, OutboundCall};

use crate::course::ended_as;
use crate::failure::CallFailure;
use crate::query::{ByteFuture, ResultBytes};

/// The bytes of a result that is arriving. Dropping it closes the call.
pub(crate) struct ArrivingResult {
    /// The call that brings it.
    call: OutboundCall,
    /// Where it is.
    state: State,
}

/// Where a result that arrives is.
enum State {
    /// More may come.
    Open(Box<OpenAnswer>),
    /// It came whole.
    Ended,
    /// It was cut.
    Failed(CallFailure),
}

impl ArrivingResult {
    /// The result that `answer`, that of `call`, brings.
    pub(crate) fn new(call: OutboundCall, answer: OpenAnswer) -> Self {
        Self {
            call,
            state: State::Open(Box::new(answer)),
        }
    }

    /// The next bytes; a failure is given again whenever it is asked.
    async fn advance(&mut self) -> Result<Option<Vec<u8>>, CallFailure> {
        let answer = match &mut self.state {
            State::Open(answer) => answer,
            State::Ended => return Ok(None),
            State::Failed(failure) => return Err(failure.clone()),
        };
        match answer.next().await {
            Ok(Some(bytes)) => Ok(Some(bytes)),
            Ok(None) => {
                self.state = State::Ended;
                Ok(None)
            }
            Err(failure) => {
                let failure = ended_as(self.call, failure);
                self.state = State::Failed(failure.clone());
                Err(failure)
            }
        }
    }
}

impl ResultBytes for ArrivingResult {
    fn next(&mut self) -> ByteFuture<'_> {
        Box::pin(self.advance())
    }
}
