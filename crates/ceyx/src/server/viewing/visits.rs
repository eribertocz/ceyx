//! The visits of people to dashboards, in the record of each person (CON-19.7).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    Identity, Instant, PersonDocument, PersonRecentDashboard, PersonVisit,
};
use ceyx_roles::Person;
use ceyx_storage::person::{change_person, read_person};
use ceyx_storage::store::is_read_only;
use ceyx_storage::work::wall_time_of;
use ceyx_viewing::{ServerFuture, Visits};

use crate::server::asker::person_sequence;
use crate::server::handlers::ServerPorts;
use crate::server::watched_store::hexadecimal;

/// How long after a visit an opening is another one [Default] (CON-19.7).
const VISIT_GAP_NANOSECONDS: i128 = 30 * 60 * 1_000_000_000;

/// The most times a visit is written on a record that others change meanwhile.
const MOST_TRIES: usize = 5;

/// The publication `publication`, which Accipiter names by any text, as the record holds it: itself when
/// it is an identity, else the identity of its text.
///
/// # Errors
///
/// `CYX_INTERNAL` when it has no form in the contract, which it has.
fn publication_of(publication: &str) -> Result<Identity, Failure> {
    let of_text = || {
        let digest = ceyx_crypto::sha256(publication.as_bytes());
        Identity::parse(&format!("sha256:{}", hexadecimal(&digest)))
    };
    Identity::parse(publication)
        .or_else(of_text)
        .ok_or_else(Failure::internal)
}

/// Whether an opening at `now` is another visit than the one at `last`.
fn is_another(last: &Instant, now: WallTime) -> bool {
    let last = wall_time_of(last);
    last.is_none_or(|last| {
        now.unix_nanoseconds() - last.unix_nanoseconds() >= VISIT_GAP_NANOSECONDS
    })
}

/// Puts the opening of `dashboard` at `now`, the visit `visit`, first among the recent dashboards of
/// `record`, of which `most` stay, and gives the visit before it. Whether that changed the record.
pub(super) fn visited(
    record: &mut PersonDocument,
    dashboard: &Identifier,
    (visit, now): (PersonVisit, WallTime),
    most: usize,
) -> (Option<Instant>, bool) {
    let mut recent = record.recent.take().unwrap_or_default();
    let place = recent.iter().position(|held| held.id == *dashboard);
    let mut is_changed = place != Some(0);
    let held = place.map(|place| recent.remove(place));
    let opened = match held {
        Some(held) if !is_another(&held.current_visit.at, now) => held,
        held => {
            is_changed = true;
            let (before, left_at) = match held {
                Some(held) => (Some(held.current_visit), held.left_at),
                None => (None, None),
            };
            PersonRecentDashboard {
                current_visit: visit,
                id: dashboard.clone(),
                left_at,
                previous_visit: before,
            }
        }
    };
    let previous = opened.previous_visit.as_ref().map(|visit| visit.at.clone());
    recent.insert(0, opened);
    recent.truncate(most);
    record.recent = Some(recent);
    (previous, is_changed)
}

impl ServerPorts {
    /// Records the visit of `person` to `dashboard` on `publication`, and gives the one before it.
    ///
    /// # Errors
    ///
    /// The failure of storage; `CYX_PERSON_STATE_CHANGED` when the record never stopped changing.
    async fn record_visit(
        &self,
        person: &Person,
        dashboard: &Identifier,
        publication: &str,
    ) -> Result<Option<Instant>, Failure> {
        let shared = self.0;
        let sequence = person_sequence(&person.issuer, &person.subject)?;
        let now = shared.clock.wall_time();
        let at = now.rfc3339().and_then(|text| Instant::parse(&text));
        let visit = PersonVisit {
            at: at.ok_or_else(Failure::internal)?,
            publication: publication_of(publication)?,
        };
        let changed = Failure::new(ErrorCode::PERSON_STATE_CHANGED);
        for _ in 0..MOST_TRIES {
            let held = read_person(shared.store, &sequence).await?;
            // A sign-in writes the record: one that is not there was forgotten.
            let Some(mut record) = held.record().cloned() else {
                return Ok(None);
            };
            let most = shared.viewing.values.recents;
            let (previous, is_changed) =
                visited(&mut record, dashboard, (visit.clone(), now), most);
            if !is_changed {
                return Ok(previous);
            }
            let writer = &shared.library.writer;
            match change_person(writer, &sequence, &held, &record).await {
                Ok(_) => return Ok(previous),
                Err(failure) if is_read_only(&failure) => return Ok(previous),
                Err(failure) if failure == changed => {}
                Err(failure) => return Err(failure),
            }
        }
        Err(changed)
    }
}

impl Visits for ServerPorts {
    fn visit<'a>(
        &'a self,
        person: &'a Person,
        dashboard: &'a Identifier,
        publication: &'a str,
    ) -> ServerFuture<'a, Option<Instant>> {
        Box::pin(self.record_visit(person, dashboard, publication))
    }
}
