//! The person of a valid session as the library and Administration ask for them (SGN-4.5,
//! ROL-9.1, CON-67.1): their role and groups from the session, their name and language from
//! their record, else the language of the installation (CFG-9.1); and their live sessions, from
//! every server (SGN-4.10).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{PersonPreferencesLanguage, SessionsSessionKind};
use ceyx_delivery::{CatalogFuture, CatalogOfPerson};
use ceyx_http_server::RequestHead;
use ceyx_index::library::{FolderView, Freshness};
use ceyx_index::session::SessionPerson;
use ceyx_library::folder::NewOwner;
use ceyx_roles::Person;
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::person::read_person;
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, SequenceName};
use ceyx_storage::session::SealedRead;
use ceyx_storage::tree::FolderOwner;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_web_door::admin::{AdminAsker, AdminFuture, AdminSessions, LiveSession};
use ceyx_web_door::library::{ActedOn, LibraryPerson, LibrarySessions, OwnerFuture, PersonFuture};

use super::handlers::{ServerPorts, valid_session};
use super::shared::{Shared, feed_left};
use super::watched_store::hexadecimal;

/// The prefix of the sequence of a person's record (STO-2.3).
const PEOPLE: &str = "people/";

/// The name and the language of `person`: those of their record, else no name and the language
/// of the installation.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the record is damaged; the failure of storage.
async fn name_and_language(
    shared: &Shared,
    person: &SessionPerson,
) -> Result<(Option<String>, InterfaceLanguage), Failure> {
    let pair = format!("{}\n{}", person.issuer(), person.subject());
    let digits = hexadecimal(&ceyx_crypto::sha256(pair.as_bytes()));
    let sequence = SequenceName::new(&format!("{PEOPLE}{digits}"))?;
    let held = read_person(shared.store, &sequence).await?;
    let record = held.record();
    let chosen = record.and_then(|record| record.preferences.language);
    let language = match chosen {
        Some(PersonPreferencesLanguage::Es) => InterfaceLanguage::Spanish,
        Some(PersonPreferencesLanguage::En) => InterfaceLanguage::English,
        None => shared.library.settings.language,
    };
    Ok((record.and_then(|record| record.name.clone()), language))
}

/// The live sessions of `person`, from every server, as the index names them (SGN-4.10): each
/// read from its sealed step, without those that ended by time (SGN-4.3).
///
/// # Errors
///
/// The failure of storage.
async fn live_sessions(
    shared: &Shared,
    person: &SessionPerson,
) -> Result<Vec<LiveSession>, Failure> {
    let steps = shared.sealed_steps();
    let now = shared.clock.wall_time();
    let mut live = Vec::new();
    for sequence in shared.index.of_person(person)? {
        let SealedRead::Found(step) = steps.end(&sequence, None).await? else {
            continue;
        };
        let record = step.document().body.as_ref().and_then(SessionRecord::read);
        if let Some(record) = record
            && !shared.values.session_limits.ended_by_time(&record, now)
        {
            live.push(LiveSession { sequence, record });
        }
    }
    Ok(live)
}

impl LibrarySessions for ServerPorts {
    fn person_of<'request>(&'request self, head: &'request RequestHead) -> PersonFuture<'request> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            self.0.read_access().await?;
            let record = session.record();
            let person = &record.entry.person;
            let (name, language) = name_and_language(self.0, person).await?;
            Ok(LibraryPerson {
                person: Person {
                    issuer: person.issuer().to_owned(),
                    subject: person.subject().to_owned(),
                },
                role: record.role,
                groups: record.groups.clone(),
                screen: record.entry.kind == SessionsSessionKind::Screen,
                name,
                language,
            })
        })
    }

    /// The role of the new owner is that of their live session started last: nothing else
    /// holds the role of a person (ROL-8.4).
    fn new_owner<'request>(&'request self, owner: &'request FolderOwner) -> OwnerFuture<'request> {
        Box::pin(async move {
            let person = SessionPerson::new(owner.issuer.clone(), owner.subject.clone());
            let newest = live_sessions(self.0, &person)
                .await?
                .into_iter()
                .max_by_key(|session| session.record.entry.started.unix_nanoseconds());
            let Some(session) = newest else {
                return Ok(None);
            };
            let (name, _) = name_and_language(self.0, &person).await?;
            Ok(Some(NewOwner {
                owner: owner.clone(),
                name,
                role: session.record.role,
            }))
        })
    }

    fn acted(&self, on: ActedOn) {
        self.0.library.own_acts.note(on);
    }
}

impl AdminSessions for ServerPorts {
    fn asker_of<'request>(
        &'request self,
        head: &'request RequestHead,
    ) -> AdminFuture<'request, AdminAsker> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            self.0.read_access().await?;
            let record = session.record();
            let person = record.entry.person.clone();
            let (_, language) = name_and_language(self.0, &person).await?;
            Ok(AdminAsker {
                person,
                role: record.role,
                groups: record.groups.clone(),
                screen: record.entry.kind == SessionsSessionKind::Screen,
                session: session.sequence()?,
                language,
            })
        })
    }

    fn live_sessions<'request>(
        &'request self,
        person: &'request SessionPerson,
    ) -> AdminFuture<'request, Vec<LiveSession>> {
        Box::pin(live_sessions(self.0, person))
    }

    fn end_session<'request>(
        &'request self,
        sequence: &'request SequenceName,
    ) -> AdminFuture<'request, bool> {
        Box::pin(async move {
            let shared = self.0;
            let ended = {
                let kept = shared.feed.read().await;
                let mut feed = kept.as_ref().ok_or_else(feed_left)?.lock().await;
                let mut memory = shared.held_sessions().await;
                shared
                    .sessions()
                    .end_named(&mut feed, &mut memory, sequence)
                    .await?
            };
            shared.streams.note_step(sequence);
            let _ = shared.streams.read_noted(&shared.sealed_steps()).await;
            Ok(ended)
        })
    }
}

impl CatalogOfPerson for ServerPorts {
    /// None: this server asks Accipiter for no catalog, so a search finds no name of the model
    /// (PRI-6).
    fn catalog<'a>(&'a self, _: &'a Person, _: InterfaceLanguage) -> CatalogFuture<'a> {
        Box::pin(std::future::ready(Ok(None)))
    }

    /// Nothing is kept.
    fn changed(&self, _: &Person) {}
}

impl Freshness for ServerPorts {
    fn behind(&self) -> Result<(), Failure> {
        let shared = self.0;
        shared.library.following.behind(shared.clock.monotonic())
    }

    fn is_unsettled(&self, sequence: &SequenceName) -> bool {
        self.0.library.following.is_unsettled(sequence)
    }

    fn stored_access(&self) -> Result<Option<FolderView>, Failure> {
        self.0.stored_access()
    }
}

impl CondemnedContent for ServerPorts {
    /// Content that is not condemned is named only within 10 seconds of a complete round
    /// (STO-9.6): after them, the server cannot say.
    fn is_condemned(&self, name: &ContentName) -> Result<bool, Failure> {
        let condemned = self.0.library.condemned.is_condemned(name)?;
        if !condemned {
            self.behind()?;
        }
        Ok(condemned)
    }
}
