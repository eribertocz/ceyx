//! `GET /admin/personal_folders`: every personal folder with its owner and last use, the unused
//! ones first, oldest first, then the others by last use, oldest first (CON-67.4, ROL-8.3).
//!
//! A folder is unused when its last use (ROL-10.4) is older than
//! `keep.unused_personal_folders` (CFG-6.10): its day before the UTC day that many days ago.
//! A folder in the trash bin is not listed.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    AdminPersonalFolderContract, AdminPersonalFolderDocument, AdminPersonalFolderOwner,
    AdminPersonalFolderPersonIdentity, PageItemContract, write_admin_personal_folder,
};
use ceyx_crypto::sha256;
use ceyx_http_server::Reply;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::tree::FolderKind;

use super::asker::AdminAsker;
use super::query::Query;
use super::routes::AdminRoutes;
use super::sessions::PEOPLE_PREFIX;
use crate::activity::refusal::parameter_invalid;
use crate::page::{Cut, PageEntry, page_reply};

/// The version of `ceyx.admin_personal_folder` written (CON-67.4).
const PERSONAL_FOLDER_VERSION: &str = "1.0.0";

/// The folders of a page (CON-31.3).
const PAGE_SIZE: usize = 50;

/// The characters of a day, `YYYY-MM-DD`.
const DAY_CHARACTERS: usize = 10;

/// The mark of the order key of an unused folder: before the mark of a used one.
const UNUSED: char = '0';

/// The mark of the order key of a used folder.
const USED: char = '1';

impl AdminRoutes<'_, '_> {
    /// The answer of `GET /admin/personal_folders` (`after`) of `asker`.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_CURSOR_INVALID` for a cursor of another list; the failure of the index and of
    /// storage.
    pub(super) async fn personal_folders(
        &self,
        asker: &AdminAsker,
        target: &str,
    ) -> Result<Reply, Failure> {
        let query = match Query::read(target, &["after"]) {
            Ok(query) => query,
            Err(name) => return Ok(parameter_invalid(&name)),
        };
        let now = self.clock.wall_time();
        let since = unused_before(now, self.keep_unused)?;
        let view = self.library.folder_view(self.freshness)?;
        let mut listed = Vec::new();
        for folder in view.folders().filter(|folder| folder.trash.is_none()) {
            let FolderKind::Personal {
                owner,
                last_used_on,
            } = &folder.kind
            else {
                continue;
            };
            let unused = last_used_on.as_str() < since.as_str();
            let document = self
                .personal_folder(&folder.id, owner, last_used_on, unused)
                .await?;
            let mark = if unused { UNUSED } else { USED };
            listed.push(PageEntry {
                key: format!("{mark}{}", last_used_on.as_str()),
                id: folder.id.as_str().to_owned(),
                document: write_admin_personal_folder(&document),
            });
        }
        let order = |left: (&str, &str), right: (&str, &str)| {
            left.0.cmp(right.0).then_with(|| left.1.cmp(right.1))
        };
        listed.sort_by(|left, right| order((&left.key, &left.id), (&right.key, &right.id)));
        let cut = Cut {
            keys: self.cursors,
            after: query.get("after"),
            list: asker.list("GET /admin/personal_folders", b""),
            limit: PAGE_SIZE,
            now,
        };
        page_reply(
            listed,
            PageItemContract::CeyxAdminPersonalFolder,
            &cut,
            &order,
        )
    }
}

impl AdminRoutes<'_, '_> {
    /// `ceyx.admin_personal_folder` of the folder `id` of `owner`, last used on `last_used_on`.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    async fn personal_folder(
        &self,
        id: &ceyx_contracts::document::Identifier,
        owner: &ceyx_storage::tree::FolderOwner,
        last_used_on: &ceyx_contracts::generated::Date,
        unused: bool,
    ) -> Result<AdminPersonalFolderDocument, Failure> {
        let person = person_digits(&owner.issuer, &owner.subject);
        let sequence = SequenceName::new(&format!("{PEOPLE_PREFIX}{person}"))?;
        let held = read_person(self.store, &sequence).await?;
        Ok(AdminPersonalFolderDocument {
            contract: AdminPersonalFolderContract::CeyxAdminPersonalFolder,
            contract_version: PERSONAL_FOLDER_VERSION.to_owned(),
            folder: id.clone(),
            last_used: last_used_on.clone(),
            owner: AdminPersonalFolderOwner {
                id: AdminPersonalFolderPersonIdentity {
                    issuer: owner.issuer.clone(),
                    subject: owner.subject.clone(),
                },
                name: held.record().and_then(|record| record.name.clone()),
                person,
            },
            unused,
        })
    }
}

/// The UTC day `keep` before `now`, `YYYY-MM-DD`: a last use before it is unused.
///
/// # Errors
///
/// [`Failure::internal`] when the instant is outside the years Ceyx writes.
pub(super) fn unused_before(now: WallTime, keep: std::time::Duration) -> Result<String, Failure> {
    let kept = i128::try_from(keep.as_nanos()).map_err(|_| Failure::internal())?;
    let text = WallTime::from_unix_nanoseconds(now.unix_nanoseconds() - kept)
        .rfc3339()
        .ok_or_else(Failure::internal)?;
    text.get(..DAY_CHARACTERS)
        .map(str::to_owned)
        .ok_or_else(Failure::internal)
}

/// The name of the sequence of the person of `issuer` and `subject`, without `people/`
/// (STO-2.3): the lowercase hexadecimal SHA-256 of the issuer, one line feed and the subject.
pub(super) fn person_digits(issuer: &str, subject: &str) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    sha256(format!("{issuer}\n{subject}").as_bytes())
        .iter()
        .flat_map(|byte| {
            [
                char::from(DIGITS[usize::from(byte >> 4)]),
                char::from(DIGITS[usize::from(byte & 0x0f)]),
            ]
        })
        .collect()
}
