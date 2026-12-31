//! What Viewing reads of Accipiter for a person: their catalog, asked with the token of one of their
//! sessions (PRF-3.7), and the keys that sign the receipts, asked with none (RCT-2.2); and who asks a
//! route of an opening, from the session of the request (SGN-4.5).

use std::sync::Arc;

use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_contracts::generated::{SessionsSessionKind, Uuid};
use ceyx_delivery::{AskCatalog, Catalog, CatalogFuture, CatalogOfPerson};
use ceyx_http_server::RequestHead;
use ceyx_index::session::SessionPerson;
use ceyx_receipt_check::{KeysFuture, KeysUnavailable, ReceiptKeys};
use ceyx_roles::Person;
use ceyx_text::collation::InterfaceLanguage;
use ceyx_viewing::{Reader, ViewingFailure};
use ceyx_web_door::viewing::{ReaderFuture, Readers};

use super::sessions::person_of;
use super::unavailable;
use crate::server::asker::name_and_language;
use crate::server::handlers::{ServerPorts, valid_session};

/// `failure` for whoever asked for something else than the call that failed.
fn of_neighbor(failure: ViewingFailure) -> Failure {
    match failure {
        ViewingFailure::Ceyx(failure) => failure,
        ViewingFailure::Neighbor { .. } | ViewingFailure::NotYet(_) => unavailable(),
    }
}

impl AskCatalog for ServerPorts {
    /// The catalog is asked for with the first session of the person that has a token to send now: they
    /// all have the same person, and Accipiter gives the catalog of the person.
    fn ask<'a>(
        &'a self,
        person: &'a Person,
        language: InterfaceLanguage,
        _: Option<Arc<Catalog>>,
    ) -> CatalogFuture<'a> {
        Box::pin(async move {
            let of = SessionPerson::new(person.issuer.clone(), person.subject.clone());
            for session in self.0.index.of_person(&of)? {
                let Ok(Some(pass)) = self.pass_now(&session, None).await else {
                    continue;
                };
                let accipiter = self.0.viewing.accipiter();
                match accipiter.catalog(&pass.caller, language).await.outcome {
                    Ok(catalog) => return Ok(Some(Arc::new(catalog))),
                    Err(failure) if failure.class() == ErrorClass::NotSignedIn => {}
                    Err(failure) => return Err(of_neighbor(failure.into())),
                }
            }
            Ok(None)
        })
    }
}

impl CatalogOfPerson for ServerPorts {
    fn catalog<'a>(&'a self, person: &'a Person, language: InterfaceLanguage) -> CatalogFuture<'a> {
        match self.0.viewing.catalogs() {
            Some(catalogs) => catalogs.catalog(person, language),
            None => Box::pin(std::future::ready(Ok(None))),
        }
    }

    fn changed(&self, person: &Person) {
        if let Some(catalogs) = self.0.viewing.catalogs() {
            catalogs.changed(person);
        }
    }
}

impl ReceiptKeys for ServerPorts {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async move {
            let keys = self.0.viewing.accipiter().receipt_keys().await;
            keys.outcome.map_err(|_| KeysUnavailable)
        })
    }
}

impl Readers for ServerPorts {
    fn reader_of<'request>(
        &'request self,
        head: &'request RequestHead,
        request_id: Uuid,
    ) -> ReaderFuture<'request> {
        Box::pin(async move {
            let session = valid_session(self.0, head).await?;
            let record = session.record();
            let (_, language) = name_and_language(self.0, &record.entry.person).await?;
            Ok(Reader {
                person: person_of(record),
                role: record.role,
                groups: record.groups.clone(),
                is_screen: record.entry.kind == SessionsSessionKind::Screen,
                language,
                session: session.sequence()?,
                request_id,
            })
        })
    }
}
