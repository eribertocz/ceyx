//! `PATCH /me`: a change of the person's own record, made on the state read (CON-46.2 to
//! CON-46.4, CON-19.9, CON-19.11).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::PersonChangeDocument;
use ceyx_http_server::{BodyLimit, InboundRequest, Reply};
use ceyx_sign_in::session::ValidSession;
use ceyx_storage::person::{change_person, read_person};

use super::defaults::without_defaults;
use super::findings::read_change;
use super::record::{person_reply, person_sequence, record_or_first, state_of};
use super::routes::MeRoutes;
use super::seen::Seer;

impl MeRoutes<'_, '_> {
    /// The reply to `PATCH /me` of `request`: the session first, then the body (CON-26.8).
    pub(super) async fn change(&self, request: InboundRequest) -> Reply {
        let session = match self.session_of(&request.head).await {
            Ok(session) => session,
            Err(failure) => return Reply::failure(failure),
        };
        let text = match request
            .body
            .read_json(&request.head, BodyLimit::LARGEST)
            .await
        {
            Ok(text) => text,
            Err(failure) => return Reply::failure(failure),
        };
        let change = match read_change(text.as_bytes()) {
            Ok(change) => change,
            Err(refusal) => return refusal.reply(),
        };
        self.changed(&session, change)
            .await
            .unwrap_or_else(Reply::failure)
    }

    /// Stores `change` of the person of `session` on the state it names (CON-46.2, CON-46.4):
    /// only `preferences`, without what equals its default (CON-46.3), `favorites` and
    /// `pinned` are taken, each whole, followed by the stored ones the person may no longer
    /// see (CON-46.6); the rest of the record stays as it is. A change without
    /// an activity record (CON-19.9). The answer is the record stored and its new state.
    ///
    /// # Errors
    ///
    /// `CYX_PERSON_STATE_CHANGED` when `on` is not the state of the record, or another change
    /// took the step after it (CON-19.9); `CYX_PERSON_TOO_MANY` when the favorites or pinned
    /// items kept pass their limit (CON-46.6); the other failures of [`change_person`] and of
    /// storage. Nothing is stored after any of them.
    async fn changed(
        &self,
        session: &ValidSession,
        change: PersonChangeDocument,
    ) -> Result<Reply, Failure> {
        let sequence = person_sequence(&session.record().entry.person)?;
        let held = read_person(self.store, &sequence).await?;
        if u64::try_from(change.on.get()).ok() != Some(state_of(&held)) {
            return Err(Failure::new(ErrorCode::PERSON_STATE_CHANGED));
        }
        let person = *change.person;
        let seer = Seer::of(session.record());
        let mut record = record_or_first(&held, session.record())?;
        let (favorites, pinned) = self.kept(&seer, &record, &person).await?;
        record.preferences = without_defaults(person.preferences);
        record.favorites = favorites;
        record.pinned = pinned;
        let written = change_person(&self.step_writer(), &sequence, &held, &record).await?;
        let received = self.received(&seer, &record).await?;
        Ok(person_reply(&received, state_of(&written)))
    }
}
