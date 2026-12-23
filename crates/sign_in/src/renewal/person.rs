//! The same person at renewal, and their groups and role read again (SGN-6.1, SGN-6.2, SGN-6.5,
//! SGN-6.6, ROL-1.7).

use ceyx_roles::{Groups, Role};

use super::renewals::Renewals;
use crate::attempt::{GroupsSource, SecretText, TokenAnswer, read_user_information};
use crate::id_token::{
    ExpectedNonce, IdTokenExpectations, ValidatedIdToken, prefixed_groups, validate_id_token,
};
use crate::session::SessionRecord;

impl Renewals<'_> {
    /// The role and groups of the person of `record` after a renewal that answered `answer`,
    /// or `None` when the session must end (SGN-1.2): an ID token that fails a check or names
    /// another person (SGN-6.5); groups that cannot be read (SGN-6.6); groups that give no role
    /// any more (SGN-4.3, ROL-8.2). The groups have the prefix of the entry (REL-5.3).
    pub(super) async fn person_after(
        &self,
        record: &SessionRecord,
        answer: &TokenAnswer,
    ) -> Option<(Role, Groups)> {
        let subject = record.entry.person.subject();
        let token = match &answer.id_token {
            None => None,
            Some(token) => Some(self.same_person(record, token)?),
        };
        let claim = self.settings.groups_claim;
        let groups = match (self.settings.groups_from, &token) {
            (GroupsSource::IdToken, Some(token)) => token.groups(claim),
            (GroupsSource::IdToken, None) | (GroupsSource::UserInformation, _) => {
                read_user_information(self.calls, self.provider, &answer.access_token, subject)
                    .await
                    .ok()?
                    .groups(claim)
            }
        };
        let groups = prefixed_groups(groups, self.settings.group_prefix);
        let role = self.settings.grants.role_of(&groups).ok()?;
        Some((role, groups))
    }

    /// The ID token `token` of a renewal, validated by SGN-3.9 to SGN-3.15 and SGN-3.17, when
    /// its `iss` and `sub` are those of the session of `record` (SGN-6.5); `None` otherwise.
    fn same_person(&self, record: &SessionRecord, token: &SecretText) -> Option<ValidatedIdToken> {
        let issuer = self.provider.issuer();
        let expected = IdTokenExpectations {
            issuer,
            client_id: self.client.client_id(),
            algorithms: self.settings.algorithms,
            keys: self.keys,
            nonce: ExpectedNonce::NotChecked,
            now: self.sessions.steps.clock.wall_time(),
        };
        let validated = validate_id_token(token, &expected).ok()?;
        let person = &record.entry.person;
        (person.issuer() == issuer && validated.subject() == Some(person.subject()))
            .then_some(validated)
    }
}
