//! The person of a validated ID token, their name and e-mail for display, and their role,
//! worked out before any session exists (SGN-3.7, SGN-3.8).

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_roles::{Groups, Role, RoleGrants};

use super::claim_checks::{issuer_of, subject_of};
use super::display::{email_of, name_of};
use super::validation::ValidatedIdToken;

/// The person: the pair of the issuer and `sub` (SGN-3.7). Nothing else names a person.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PersonIdentity {
    /// The issuer, `iss`.
    issuer: String,
    /// The subject, `sub`.
    subject: String,
}

impl PersonIdentity {
    /// The issuer of the person.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The subject of the person at that issuer.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }
}

/// No group of the person gives a role: no session, `CYX_SIGN_NO_ROLE` (SGN-3.8). It holds
/// nothing about the person, their groups or what exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoRoleAtSignIn;

impl NoRoleAtSignIn {
    /// The failure the person's request answers: `CYX_SIGN_NO_ROLE` (SGN-3.8).
    #[must_use]
    pub fn failure(self) -> Failure {
        Failure::new(ErrorCode::SIGN_NO_ROLE)
    }
}

/// A person whose ID token was validated and whose groups give a role: what a session may be
/// made for (SGN-3.8). Only [`person_at_sign_in`] makes one, so no session is made for a
/// token that was refused or for someone without a role (SGN-1.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedInPerson {
    /// The person.
    identity: PersonIdentity,
    /// The highest role their groups give.
    role: Role,
    /// Their groups, as the provider sent them, with the prefix of its entry (REL-5.3).
    groups: Groups,
    /// Their name, for display only (SGN-3.7).
    name: Option<String>,
    /// Their e-mail, for display only (SGN-3.7).
    email: Option<String>,
}

impl SignedInPerson {
    /// The person (SGN-3.7).
    #[must_use]
    pub const fn identity(&self) -> &PersonIdentity {
        &self.identity
    }

    /// The highest role the person's groups give (SGN-3.8, SGN-6.2).
    #[must_use]
    pub const fn role(&self) -> Role {
        self.role
    }

    /// The groups of the person, as the provider sent them, with the prefix of its entry (SGN-6.1,
    /// REL-5.3).
    #[must_use]
    pub const fn groups(&self) -> &Groups {
        &self.groups
    }

    /// The claim `name` of the token, for display only: `None` when it is not a text of 1 to
    /// 200 characters in NFC (SGN-3.7).
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The claim `email` of the token, for display only: `None` when it is not a text of 1 to
    /// 320 characters in NFC (SGN-3.7).
    #[must_use]
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }
}

impl ValidatedIdToken {
    /// The person of the token: its issuer and its `sub` (SGN-3.7), or `None` when a claim is
    /// not the one the checks passed, which they exclude.
    fn identity(&self) -> Option<PersonIdentity> {
        Some(PersonIdentity {
            issuer: issuer_of(self.claims())?.to_owned(),
            subject: subject_of(self.claims())?.to_owned(),
        })
    }

    /// The `sub` of the token (SGN-3.17), which the `sub` of the user information must equal
    /// (SGN-3.21), or `None` when it is not the one the checks passed, which they exclude.
    #[must_use]
    pub fn subject(&self) -> Option<&str> {
        subject_of(self.claims())
    }

    /// The groups the claim `claim` of the token gives, the claim `identity.groups_claim`
    /// names (SGN-2.4): none when it is missing or is not a list of texts (SGN-6.3).
    #[must_use]
    pub fn groups(&self, claim: &str) -> Groups {
        Groups::from_claim(self.claim(claim))
    }

    /// Whether the claim `claim` of the token is a list of texts: whether the person brought groups,
    /// even if none (SGN-6.3, SGN-12.2).
    #[must_use]
    pub fn states_groups(&self, claim: &str) -> bool {
        is_list_of_texts(self.claim(claim))
    }
}

/// Whether `claim`, the claim of the groups, is a list of texts (SGN-6.3).
pub(crate) fn is_list_of_texts(claim: Option<&Node>) -> bool {
    matches!(claim, Some(Node::List(items))
        if items.iter().all(|item| matches!(item, Node::Text(_))))
}

/// `groups`, the groups a person brings, each with `prefix`, the `group_prefix` of the issuer entry
/// that sent them, written before it (REL-5.3): what roles and grants are worked out from, so that
/// an issuer with a prefix gives nothing by the name it chooses for a group.
#[must_use]
pub fn prefixed_groups(groups: Groups, prefix: &str) -> Groups {
    if prefix.is_empty() {
        return groups;
    }
    let items = groups
        .iter()
        .map(|group| Node::Text(format!("{prefix}{group}")))
        .collect();
    Groups::from_claim(Some(&Node::List(items)))
}

/// The person of the validated token `token`, with their name and e-mail for display and the
/// highest role `groups` give by `grants`, worked out before any session exists (SGN-3.7,
/// SGN-3.8).
///
/// # Errors
///
/// [`NoRoleAtSignIn`], `CYX_SIGN_NO_ROLE`, when no group of `groups` is given a role, and on
/// any doubt about the person of the token (SGN-1.2).
pub fn person_at_sign_in(
    token: &ValidatedIdToken,
    groups: Groups,
    grants: &RoleGrants,
) -> Result<SignedInPerson, NoRoleAtSignIn> {
    let role = grants.role_of(&groups).map_err(|_| NoRoleAtSignIn)?;
    let identity = token.identity().ok_or(NoRoleAtSignIn)?;
    Ok(SignedInPerson {
        identity,
        role,
        groups,
        name: name_of(token.claims()),
        email: email_of(token.claims()),
    })
}
