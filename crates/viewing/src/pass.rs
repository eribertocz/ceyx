//! A call to Accipiter with the token of a reader, made once more with a renewed one when Accipiter
//! refuses the first (ERR-3.4).

use ceyx_accipiter_client::{CallFailure, Caller};
use ceyx_contracts::error::ErrorClass;
use ceyx_storage::sequence::SequenceName;

use crate::failure::ViewingFailure;
use crate::ports::ViewingPorts;

/// What `call` gives as the caller that `session` is now.
///
/// # Errors
///
/// The failure of the session, or of the call.
pub(crate) async fn as_reader<T, Answer>(
    ports: &ViewingPorts,
    session: &SequenceName,
    call: impl Fn(Caller) -> Answer,
) -> Result<T, ViewingFailure>
where
    Answer: Future<Output = Result<T, CallFailure>>,
{
    let pass = ports.sessions.pass(session).await?;
    match call(pass.caller.clone()).await {
        Err(failure) if failure.class() == ErrorClass::NotSignedIn => {
            let renewed = ports.sessions.renewed(session, &pass).await?;
            Ok(call(renewed.caller).await?)
        }
        outcome => Ok(outcome?),
    }
}
