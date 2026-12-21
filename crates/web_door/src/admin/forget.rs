//! `POST /admin/people/{person}/forget`: forgetting a person (CON-19.3, STO-9.4, CON-67.1).
//!
//! The act `forget_person` is recorded `attempted` first, on the person (CON-15.4); its outcome
//! is the step `forgotten` of their sequence, written next (CON-61.1), from which no server
//! delivers their record. Then their sessions end on every server, and their personal folder,
//! unless reassigned before, goes to the trash bin with what it holds (ROL-10.6), announced in
//! the feed with the same record.

use ceyx_activity_log::record::{Act, ActedOn, Door, RecordedAct};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{ActivityRecordPersonIdentity, PersonDocument};
use ceyx_http_server::{Reply, ReplyBody, Status};
use ceyx_library::trash::trash_time;
use ceyx_storage::act::ActWitness;
use ceyx_storage::feed::{FeedRecord, Outcome};
use ceyx_storage::person::{ForgottenFolder, forget_person, trash_personal_folder};
use ceyx_storage::sequence::StepPlace;
use ceyx_storage::store::StoreFuture;
use ceyx_storage::tree::FolderOwner;

use super::asker::AdminAsker;
use super::path::Digits;
use super::routes::AdminRoutes;
use super::sessions::{not_found, session_person};

impl AdminRoutes<'_, '_> {
    /// The answer of `POST /admin/people/{person}/forget`: 204 once the person is forgotten.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_ROUTE_NOT_FOUND` for a person that does not exist or is already forgotten;
    /// `CYX_ACT_UNAVAILABLE` when the record cannot be written, and nothing is done; the failure
    /// of storage.
    pub(super) async fn forget(
        &self,
        asker: &AdminAsker,
        person: &Option<Digits>,
        request_id: uuid::Uuid,
    ) -> Result<Reply, Failure> {
        let (sequence, record) = self.person_named(person.as_ref()).await?;
        let act = forget_act(asker, Some(&record), request_id)?;
        let record_id = self.recorder.attempted(&act).await?;
        let writer = self.step_writer();
        forget_person(&writer, &sequence).await.map_err(|failure| {
            if failure.code_text() == Failure::new(ErrorCode::PERSON_NOT_FOUND).code_text() {
                not_found()
            } else {
                failure
            }
        })?;
        for session in self
            .sessions
            .live_sessions(&session_person(&record))
            .await?
        {
            self.sessions.end_session(&session.sequence).await?;
        }
        let by = FolderOwner {
            issuer: asker.person.issuer().to_owned(),
            subject: asker.person.subject().to_owned(),
        };
        let time = trash_time(self.clock.wall_time(), self.keep_trash, by)?;
        let folder = ForgottenFolder {
            forms: self.forms,
            condemned: self.condemned,
            levels: self.levels,
            time: &time,
        };
        let owner = FolderOwner {
            issuer: record.id.issuer.clone(),
            subject: record.id.subject.clone(),
        };
        let witness = FolderAnnounced {
            routes: self,
            record_id: record_id.as_str().to_owned(),
        };
        trash_personal_folder(&writer, &owner, folder, &witness).await?;
        Ok(Reply::new(Status::NoContent, ReplyBody::Empty))
    }
}

/// The act `forget_person` of `asker` on the person of `record`, or with no `object` for a
/// refusal (CON-15.4, CON-67.8).
///
/// # Errors
///
/// [`Failure::internal`] when `request_id` is not a version 7 uuid.
pub(super) fn forget_act(
    asker: &AdminAsker,
    record: Option<&PersonDocument>,
    request_id: uuid::Uuid,
) -> Result<Act, Failure> {
    let mut act = Act::of_person(
        RecordedAct::ForgetPerson,
        asker.person.issuer(),
        asker.person.subject(),
        Door::Browser,
        request_id,
    )?;
    act.object = record.map(|record| {
        ActedOn::Person(ActivityRecordPersonIdentity {
            issuer: record.id.issuer.clone(),
            subject: record.id.subject.clone(),
        })
    });
    Ok(act)
}

/// The witness of the step that sends the personal folder of a forgotten person to the trash
/// bin: the record of `forget_person`, already written, and the announcement and "done" of the
/// step in the feed (STO-3.15).
struct FolderAnnounced<'r, 'a, 'feed> {
    /// The routes, for the feed.
    routes: &'r AdminRoutes<'a, 'feed>,
    /// The `record_id` of the record of `forget_person`.
    record_id: String,
}

impl FolderAnnounced<'_, '_, '_> {
    /// Writes `record` in the feed and waits for it.
    async fn feed(&self, record: FeedRecord) -> Result<(), Failure> {
        let mut feed = self.routes.feed.lock().await;
        feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
    }
}

impl ActWitness for FolderAnnounced<'_, '_, '_> {
    fn announce<'a>(&'a self, place: &'a StepPlace) -> StoreFuture<'a, String> {
        Box::pin(async move {
            self.feed(FeedRecord::Announcement {
                sequence: place.sequence.clone(),
                number: place.number,
            })
            .await?;
            Ok(self.record_id.clone())
        })
    }

    fn done<'a>(&'a self, place: &'a StepPlace, outcome: Outcome) -> StoreFuture<'a, ()> {
        Box::pin(self.feed(FeedRecord::Done {
            sequence: place.sequence.clone(),
            number: place.number,
            outcome,
        }))
    }
}
