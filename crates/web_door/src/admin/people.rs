//! `GET /admin/people`: the people Ceyx holds a record of, as the area People shows them, a page
//! of 50 `ceyx.admin_person` (CON-67.3, ADM-3.7).
//!
//! A forgotten person is not listed. `role` and `groups` are those of the newest live session,
//! since roles are never stored (CON-19.1); `groups` keeps only those the configuration names,
//! in its order. The order `name` follows the collation of the language of the administrator
//! (CNV-4.3), a person without `name` after every named person; `last_sign_in` is latest
//! first. Ties are broken by the name of the person's sequence.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    AdminPersonContract, AdminPersonDocument, AdminPersonPersonIdentity, AdminPersonPersonalFolder,
    AdminPersonRole, PageItemContract, PersonDocument, write_admin_person,
};
use ceyx_http_server::Reply;
use ceyx_roles::Role;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::tree::FolderKind;
use ceyx_text::collation::{Collation, InterfaceLanguage};

use super::asker::{AdminAsker, LiveSession};
use super::query::Query;
use super::routes::AdminRoutes;
use super::sessions::{PEOPLE_PREFIX, session_person};
use crate::activity::refusal::parameter_invalid;
use crate::page::{Cut, PageEntry, page_reply};

/// The version of `ceyx.admin_person` written (CON-67.3).
const ADMIN_PERSON_VERSION: &str = "1.0.0";

/// The people of a page (CON-67.3).
const PAGE_SIZE: usize = 50;

/// The most live sessions counted (CON-67.3).
const MOST_SESSIONS: usize = 100;

/// The mark of the order key of a named person: before the mark of one without a name.
const NAMED: char = '0';

/// The mark of the order key of a person without a name.
const UNNAMED: char = '1';

/// The order of `GET /admin/people` (CON-67.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PeopleOrder {
    /// By name, the default.
    Name,
    /// Latest sign-in first.
    LastSignIn,
}

impl PeopleOrder {
    /// The order named `text`.
    fn named(text: &str) -> Option<Self> {
        match text {
            "name" => Some(Self::Name),
            "last_sign_in" => Some(Self::LastSignIn),
            _ => None,
        }
    }

    /// Its name.
    const fn name(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::LastSignIn => "last_sign_in",
        }
    }
}

impl AdminRoutes<'_, '_> {
    /// The answer of `GET /admin/people` (`order`, `after`) of `asker`.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_CURSOR_INVALID` for a cursor of other parameters; the failure of storage.
    pub(super) async fn people(&self, asker: &AdminAsker, target: &str) -> Result<Reply, Failure> {
        let query = match Query::read(target, &["order", "after"]) {
            Ok(query) => query,
            Err(name) => return Ok(parameter_invalid(&name)),
        };
        let order = match query.get("order").map(PeopleOrder::named) {
            None => PeopleOrder::Name,
            Some(Some(order)) => order,
            Some(None) => return Ok(parameter_invalid("order")),
        };
        let mut listed = Vec::new();
        for (sequence, record) in self.people_held().await? {
            let live = self
                .sessions
                .live_sessions(&session_person(&record))
                .await?;
            let document = self.admin_person(&sequence, &record, &live)?;
            listed.push(PageEntry {
                key: order_key(order, &document),
                id: document.person.clone(),
                document: write_admin_person(&document),
            });
        }
        let collation = Collation::of(asker.language)?;
        let compare = |left: (&str, &str), right: (&str, &str)| match order {
            PeopleOrder::Name => by_name(&collation, left, right),
            PeopleOrder::LastSignIn => right.0.cmp(left.0).then_with(|| left.1.cmp(right.1)),
        };
        listed.sort_by(|left, right| compare((&left.key, &left.id), (&right.key, &right.id)));
        let checked = format!(
            "order={}\nlanguage={}",
            order.name(),
            language_name(asker.language)
        );
        let cut = Cut {
            keys: self.cursors,
            after: query.get("after"),
            list: asker.list("GET /admin/people", checked.as_bytes()),
            limit: PAGE_SIZE,
            now: self.clock.wall_time(),
        };
        page_reply(listed, PageItemContract::CeyxAdminPerson, &cut, &compare)
    }

    /// Every person with a record who is not forgotten, by the name of their sequence.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    pub(super) async fn people_held(&self) -> Result<Vec<(SequenceName, PersonDocument)>, Failure> {
        let names = self.store.list(PEOPLE_PREFIX).await?;
        let sequences: BTreeSet<String> = names
            .iter()
            .filter_map(|name| {
                let rest = name.as_str().strip_prefix(PEOPLE_PREFIX)?;
                let digits = rest.split('/').next()?;
                Some(format!("{PEOPLE_PREFIX}{digits}"))
            })
            .collect();
        let mut held = Vec::new();
        for text in sequences {
            let sequence = SequenceName::new(&text)?;
            if let Some(record) = read_person(self.store, &sequence).await?.record() {
                held.push((sequence, record.clone()));
            }
        }
        Ok(held)
    }

    /// `ceyx.admin_person` of the person of `sequence`, of `record`, with the sessions `live`.
    ///
    /// # Errors
    ///
    /// The failure of the index; [`Failure::internal`] for a name not of a person.
    fn admin_person(
        &self,
        sequence: &SequenceName,
        record: &PersonDocument,
        live: &[LiveSession],
    ) -> Result<AdminPersonDocument, Failure> {
        let person = sequence
            .as_str()
            .strip_prefix(PEOPLE_PREFIX)
            .ok_or_else(Failure::internal)?;
        let newest = live.iter().max_by(|left, right| {
            left.record
                .entry
                .started
                .unix_nanoseconds()
                .cmp(&right.record.entry.started.unix_nanoseconds())
                .then_with(|| left.sequence.as_str().cmp(right.sequence.as_str()))
        });
        let count =
            i64::try_from(live.len().min(MOST_SESSIONS)).map_err(|_| Failure::internal())?;
        Ok(AdminPersonDocument {
            contract: AdminPersonContract::CeyxAdminPerson,
            contract_version: ADMIN_PERSON_VERSION.to_owned(),
            email: record.email.clone(),
            groups: newest.map(|session| self.groups.used(&session.record.groups)),
            id: AdminPersonPersonIdentity {
                issuer: record.id.issuer.clone(),
                subject: record.id.subject.clone(),
            },
            last_sign_in: record.last_sign_in.clone(),
            name: record.name.clone(),
            person: person.to_owned(),
            personal_folder: self.personal_folder_of(record)?,
            role: newest.map(|session| role_of(session.record.role)),
            sessions_alive: SafeInteger::new(count).ok_or_else(Failure::internal)?,
        })
    }

    /// The personal folder of the person of `record` out of the trash bin, with its last use
    /// (ROL-10.4); `None` when they have none (ROL-10.1).
    ///
    /// # Errors
    ///
    /// The failure of the index.
    fn personal_folder_of(
        &self,
        record: &PersonDocument,
    ) -> Result<Option<AdminPersonPersonalFolder>, Failure> {
        let view = self.library.folder_view(self.freshness)?;
        Ok(view.folders().find_map(|folder| match &folder.kind {
            FolderKind::Personal {
                owner,
                last_used_on,
            } if folder.trash.is_none()
                && owner.issuer == record.id.issuer
                && owner.subject == record.id.subject =>
            {
                Some(AdminPersonPersonalFolder {
                    folder: folder.id.clone(),
                    last_used: last_used_on.clone(),
                })
            }
            _ => None,
        }))
    }
}

/// The order key of `document` in `order`.
fn order_key(order: PeopleOrder, document: &AdminPersonDocument) -> String {
    match order {
        PeopleOrder::Name => document
            .name
            .as_ref()
            .map_or_else(|| UNNAMED.to_string(), |name| format!("{NAMED}{name}")),
        PeopleOrder::LastSignIn => document.last_sign_in.as_str().to_owned(),
    }
}

/// The order `name` of two keys: named before unnamed, names by `collation`, then by the name
/// of the sequence.
fn by_name(collation: &Collation, left: (&str, &str), right: (&str, &str)) -> Ordering {
    let mark = |key: &str| key.chars().next();
    let text = |key: &str| key.get(1..).unwrap_or_default().to_owned();
    mark(left.0)
        .cmp(&mark(right.0))
        .then_with(|| collation.compare(&text(left.0), &text(right.0)))
        .then_with(|| left.1.cmp(right.1))
}

/// The name of `language` in the fixed form of the parameters of a cursor.
const fn language_name(language: InterfaceLanguage) -> &'static str {
    match language {
        InterfaceLanguage::English => "en",
        InterfaceLanguage::Spanish => "es",
    }
}

/// The role of the contract for `role`.
const fn role_of(role: Role) -> AdminPersonRole {
    match role {
        Role::Reader => AdminPersonRole::Reader,
        Role::Author => AdminPersonRole::Author,
        Role::Administrator => AdminPersonRole::Administrator,
    }
}
