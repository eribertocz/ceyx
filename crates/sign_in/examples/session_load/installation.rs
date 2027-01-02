//! The installation of the measurement: the test identity provider of STO-12.1, Ceyx as its
//! client, the roles, and the session every case signs in. Every value is invented.

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_configuration::{Registry, read};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_index::session::{SessionEntry, SessionPerson, whole_milliseconds};
use ceyx_roles::{Groups, Role, RoleGrants};
use ceyx_sign_in::accipiter_token::TokenAcceptance;
use ceyx_sign_in::attempt::{
    ClientIdentity, ClientProof, GroupsSource, ProviderMetadata, SecretText,
};
use ceyx_sign_in::renewal::RenewalSettings;
use ceyx_sign_in::session::{SessionRecord, SessionTokens};
use ceyx_storage::session::TokenGeneration;

/// The issuer of the test identity provider.
pub(crate) const ISSUER: &str = "https://login.example.invalid/load";

/// The `sub` of the person of every session.
pub(crate) const SUBJECT: &str = "load-person-0001";

/// The group of the person, which makes them an author.
pub(crate) const GROUP: &str = "bi-authors";

/// The claim of the groups.
const GROUPS_CLAIM: &str = "groups";

/// The client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx-load";

/// The `x` of a public key of the provider (RFC 8037, appendix A.1); no ID token is signed in
/// the measurement.
const KEY_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// How long after the sign-in the access token of a session expires: within the 60 seconds
/// before its end, so its renewal is due at once (SGN-5.3), and after the 30 seconds of a claim
/// taken over (STO-7.2).
const ACCESS_LIFE: Duration = Duration::from_secs(50);

/// The installation: the provider, its keys, Ceyx as its client and the roles.
pub(crate) struct Installation {
    /// The provider, as discovered.
    pub(crate) provider: ProviderMetadata,
    /// The keys of the provider.
    pub(crate) keys: JsonWebKeySet,
    /// Ceyx as its client.
    pub(crate) client: ClientIdentity,
    /// `bi-authors` are authors.
    grants: RoleGrants,
}

impl Installation {
    /// The installation of the run.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when an invented document or the configuration is refused, which
    /// their tests exclude.
    pub(crate) fn new() -> Result<Self, Failure> {
        let document = format!(
            r#"{{"issuer":"{ISSUER}","authorization_endpoint":"{ISSUER}/authorize","token_endpoint":"{ISSUER}/token","jwks_uri":"{ISSUER}/keys","userinfo_endpoint":"{ISSUER}/userinfo"}}"#
        );
        let set =
            format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#);
        let provider = ProviderMetadata::read(document.as_bytes(), ISSUER, GroupsSource::IdToken)
            .ok_or_else(Failure::internal)?;
        Ok(Self {
            provider,
            keys: JsonWebKeySet::read(set.as_bytes()).map_err(|_| Failure::internal())?,
            client: ClientIdentity::new(
                CLIENT_ID.to_owned(),
                ClientProof::Secret(SecretText::new("load-client-secret".to_owned())),
            ),
            grants: grants()?,
        })
    }

    /// The settings of the renewals: groups from the ID token, or from the user information
    /// when a renewal brings none (SGN-6.6).
    pub(crate) fn settings(&self) -> RenewalSettings<'_> {
        RenewalSettings {
            algorithms: &[SignatureAlgorithm::EdDsa],
            groups_claim: GROUPS_CLAIM,
            groups_from: GroupsSource::IdToken,
            group_prefix: "",
            grants: &self.grants,
        }
    }
}

/// The record of a session signed in at `now`: an author, whose access token of generation 1
/// is due for renewal.
///
/// # Errors
///
/// [`Failure::internal`] when the expiry does not fit an instant.
pub(crate) fn signed_in(now: WallTime) -> Result<SessionRecord, Failure> {
    let now = whole_milliseconds(now);
    let expires = (now + ACCESS_LIFE).ok_or_else(Failure::internal)?;
    Ok(SessionRecord {
        entry: SessionEntry {
            person: SessionPerson::new(ISSUER.to_owned(), SUBJECT.to_owned()),
            sid: None,
            kind: SessionsSessionKind::Person,
            started: now,
        },
        role: Role::Author,
        groups: Groups::from_claim(Some(&Node::List(vec![Node::Text(GROUP.to_owned())]))),
        device: SessionsSessionDevice::Computer,
        last_used: now,
        tokens: SessionTokens {
            access_token: SecretText::new("load-access-0".to_owned()),
            refresh_token: Some(SecretText::new("load-refresh-0".to_owned())),
            access_expires: Some(expires),
            generation: TokenGeneration::FIRST,
            acceptance: TokenAcceptance::Unknown,
        },
        openings: Vec::new(),
    })
}

/// The grants of a configuration of 0.4.0 that makes `bi-authors` authors. Only its roles are
/// read; its other sections are those any valid configuration needs.
///
/// # Errors
///
/// [`Failure::internal`] when the configuration is refused.
fn grants() -> Result<RoleGrants, Failure> {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n\
         [server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://id.example.com\"\nclient_id = \"{CLIENT_ID}\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"https://accipiter.example.com\"\n\n\
         [roles]\nauthors = [\"{GROUP}\"]\nreaders = [\"everyone\"]\n"
    );
    let configuration =
        read(&text, &Registry::installation_0_4_0()).map_err(|_| Failure::internal())?;
    Ok(RoleGrants::from_configuration(&configuration))
}
