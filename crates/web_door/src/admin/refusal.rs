//! The refusal of a route of Administration to a person without its action:
//! `CYX_ADM_NOT_ADMINISTRATOR` (ADM-3.1, CON-67.8), recorded for the two acts of CON-67.1
//! (ADM-1.2, CON-15.9): `sessions_ended` on the session named, and `forget_person` on the
//! person named. A read is refused and not recorded: it is no act.

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::Reply;

use super::asker::AdminAsker;
use super::forget::forget_act;
use super::path::{AdminRoute, Digits};
use super::routes::AdminRoutes;
use super::sessions::sessions_ended;

impl AdminRoutes<'_, '_> {
    /// The refusal of `admin` to `asker` in the request `request_id`, recorded when it is an
    /// act; `CYX_ACT_UNAVAILABLE` when the record cannot be written.
    pub(super) async fn refused(
        &self,
        asker: &AdminAsker,
        admin: &AdminRoute,
        request_id: uuid::Uuid,
    ) -> Reply {
        let refusal = Failure::new(ErrorCode::ADM_NOT_ADMINISTRATOR);
        let act = match admin {
            AdminRoute::EndSession(_, handle) => {
                sessions_ended(asker, Digits::parse(handle).as_ref(), request_id).map(Some)
            }
            AdminRoute::Forget(person) => match self.person_named(person.as_ref()).await {
                Ok((_, record)) => forget_act(asker, &record, request_id).map(Some),
                Err(_) => Ok(None),
            },
            _ => Ok(None),
        };
        match act {
            Ok(Some(act)) => match self.recorder.refused(&act, &refusal).await {
                Ok(()) => Reply::failure(refusal),
                Err(failure) => Reply::failure(failure),
            },
            Ok(None) => Reply::failure(refusal),
            Err(failure) => Reply::failure(failure),
        }
    }
}
