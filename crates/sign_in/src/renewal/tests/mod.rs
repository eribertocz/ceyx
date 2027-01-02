//! The tests of renewal (SGN-5.3 to SGN-5.5, SGN-6.2, SGN-6.5, SGN-6.6, ROL-1.7, ROL-8.2), with
//! servers that share a store in memory and a scripted provider, one file per part.

mod accipiter;
mod contested;
mod due;
mod failure;
mod fakes;
mod issuers;
mod one_at_a_time;
mod pauses;
mod person;
mod read_only;
mod roles;
mod tokens;

use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
use ceyx_configuration::{Registry, read};
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind, Uuid};
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_http_server::{CookieName, SetCookie};
use ceyx_index::session::SessionIndex;
use ceyx_roles::RoleGrants;
use ceyx_storage::feed::{FeedWriter, Version};
use ceyx_storage::session::{
    HeldSessions, SealedRead, SealedSteps, SessionIdentifier, SessionKeys,
};

use super::{RenewalSettings, Renewals};
use crate::accipiter_token::NoAccipiter;
use crate::attempt::{
    ClientIdentity, ClientProof, ExchangedTokens, GroupsSource, ProviderMetadata, SecretText,
};
use crate::id_token::{ExpectedNonce, IdTokenExpectations, person_at_sign_in, validate_id_token};
use crate::session::{NewSession, SessionLimits, SessionRecord, Sessions};
use fakes::{MemoryStore, Scripted, ScriptedProvider};

/// The instant the session is signed in at, in seconds.
const NOW_SECONDS: i64 = 1_800_000_000;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The issuer of the tokens.
const ISSUER: &str = "https://login.example.invalid/tenant";

/// The client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx-web";

/// The `x` of the public key that signed the tokens (RFC 8037, appendix A.1).
const KEY_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// The ID token of the sign-in: `sub` `a1b2c3d4-person-0002`, groups `everyone` and
/// `bi-authors`, `nonce` `nonce-of-the-attempt`.
const SIGN_IN_TOKEN: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6WyJjZXl4LXdl\
YiIsImFub3RoZXItY2xpZW50Il0sImF6cCI6ImNleXgtd2ViIiwiZXhwIjoxODAwMDAwMzAwLCJpYXQiOjE3OTk5\
OTk5OTAsIm5iZiI6MTc5OTk5OTk5MCwibm9uY2UiOiJub25jZS1vZi10aGUtYXR0ZW1wdCIsIm5hbWUiOiJBZGEg\
RXhhbXBsZSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuaW52YWxpZCIsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1\
dGhvcnMiXSwic2lkIjoicHJvdmlkZXItc2Vzc2lvbi0xIn0.daZYUYbA-DZl61_RyhWGM_GpNP3pkKYYJRFThPOE\
_sirqRKcdPQvg5QW9qp_KfV0FgaftsmqNVQuH1jFrC8NAQ";

/// The refresh token of the sign-in.
const SIGN_IN_REFRESH: &str = "refresh-token-of-the-sign-in-0001";

/// The seconds the access tokens live.
const TOKEN_LIFE_SECONDS: u64 = 300;

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// The wall time `seconds` after the sign-in.
fn after_sign_in(seconds: i64) -> WallTime {
    WallTime::from_unix_nanoseconds(i128::from(NOW_SECONDS + seconds) * NANOSECONDS_PER_SECOND)
}

/// The installation of a test: its provider, its keys, Ceyx as its client and its roles.
struct Installation {
    /// The provider, as discovered.
    provider: ProviderMetadata,
    /// The keys of the provider.
    keys: JsonWebKeySet,
    /// Ceyx as its client.
    client: ClientIdentity,
    /// `bi-authors` are authors, `everyone` readers.
    grants: RoleGrants,
    /// Where the groups are read.
    groups_from: GroupsSource,
}

impl Installation {
    /// An installation whose groups are read from `groups_from`.
    fn new(groups_from: GroupsSource) -> Self {
        let document = format!(
            r#"{{"issuer":"{ISSUER}","authorization_endpoint":"{ISSUER}/authorize","token_endpoint":"{ISSUER}/token","jwks_uri":"{ISSUER}/keys","userinfo_endpoint":"{ISSUER}/userinfo"}}"#
        );
        let set =
            format!(r#"{{"keys":[{{"kty":"OKP","crv":"Ed25519","kid":"key-1","x":"{KEY_X}"}}]}}"#);
        Self {
            provider: ProviderMetadata::read(document.as_bytes(), ISSUER, groups_from).unwrap(),
            keys: JsonWebKeySet::read(set.as_bytes()).unwrap(),
            client: ClientIdentity::new(
                CLIENT_ID.to_owned(),
                ClientProof::Secret(SecretText::new("client-secret-0001".to_owned())),
            ),
            grants: grants(),
            groups_from,
        }
    }

    /// The settings of the renewals.
    fn settings(&self) -> RenewalSettings<'_> {
        RenewalSettings {
            algorithms: &[SignatureAlgorithm::EdDsa],
            groups_claim: "groups",
            groups_from: self.groups_from,
            group_prefix: "",
            grants: &self.grants,
        }
    }

    /// The session signed in with [`SIGN_IN_TOKEN`], the access token `access-0` and the
    /// refresh token [`SIGN_IN_REFRESH`].
    fn new_session(&self) -> NewSession {
        self.new_session_with(Some(SIGN_IN_REFRESH))
    }

    /// The session signed in with [`SIGN_IN_TOKEN`], the access token `access-0` and the
    /// refresh token `refresh`.
    fn new_session_with(&self, refresh: Option<&str>) -> NewSession {
        let nonce = SecretText::new("nonce-of-the-attempt".to_owned());
        let expectations = IdTokenExpectations {
            issuer: ISSUER,
            client_id: CLIENT_ID,
            algorithms: &[SignatureAlgorithm::EdDsa],
            keys: &self.keys,
            nonce: ExpectedNonce::OfAttempt(&nonce),
            now: after_sign_in(0),
        };
        let id_token = SecretText::new(SIGN_IN_TOKEN.to_owned());
        let token = validate_id_token(&id_token, &expectations).unwrap();
        let person = person_at_sign_in(&token, token.groups("groups"), &self.grants).unwrap();
        let tokens = ExchangedTokens {
            id_token,
            access_token: SecretText::new("access-0".to_owned()),
            refresh_token: refresh.map(|token| SecretText::new(token.to_owned())),
            expires_in: Some(i64::try_from(TOKEN_LIFE_SECONDS).unwrap()),
        };
        let (kind, device) = (SessionsSessionKind::Person, SessionsSessionDevice::Computer);
        NewSession::at_sign_in(&person, &token, tokens, kind, device)
    }
}

/// The grants of a valid configuration of 0.2.0 that makes `bi-authors` authors and `everyone`
/// readers.
fn grants() -> RoleGrants {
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
         [identity]\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx-web\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\n\
         [accipiter]\nresource = \"https://accipiter.example.com\"\n\n\
         [roles]\nauthors = [\"bi-authors\"]\nreaders = [\"everyone\"]\n"
    );
    RoleGrants::from_configuration(&read(&text, &Registry::installation_0_2_0()).unwrap())
}

/// One server of a test: its keys, ports, index and the sessions it holds.
struct Server {
    /// The keys of `keys.sessions`.
    keys: SessionKeys,
    /// The clock, at the sign-in.
    clock: ManualClock,
    /// The randomness of the server.
    randomness: ScriptedRandomness,
    /// The index of the server.
    index: SessionIndex,
    /// The number of the server, in its identifier.
    number: u8,
}

impl Server {
    /// The server `number`, 1 to 9, whose randomness is `bytes`, or of its number when `None`.
    fn new(number: u8, bytes: Option<Vec<u8>>) -> Self {
        let seed = u32::from(number);
        let bytes = bytes.unwrap_or_else(|| {
            (0..200_000_u32)
                .map(|index| u8::try_from((index * 7 + index / 251 + seed * 13) % 251).unwrap())
                .collect()
        });
        Self {
            keys: SessionKeys::from_configured(&[KEY.as_bytes()]).unwrap(),
            clock: ManualClock::new(after_sign_in(0)),
            randomness: ScriptedRandomness::new(bytes),
            index: SessionIndex::new(),
            number,
        }
    }

    /// The sessions of the server over `store`.
    fn sessions<'a>(&'a self, store: &'a MemoryStore) -> Sessions<'a> {
        Sessions {
            steps: SealedSteps {
                store,
                keys: &self.keys,
                clock: &self.clock,
                randomness: &self.randomness,
                server: Uuid::parse(&format!(
                    "01938f2a-0000-7000-8000-00000000000{}",
                    self.number
                ))
                .unwrap(),
            },
            index: &self.index,
            limits: SessionLimits {
                idle: Duration::from_hours(2),
                longest: Duration::from_hours(12),
                screen_longest: None,
            },
            issuers: crate::session::tests::issuers(),
        }
    }

    /// The renewals of the server over `store`, with `provider`, `installation` and `settings`.
    fn renewals<'a>(
        &'a self,
        store: &'a MemoryStore,
        provider: &'a ScriptedProvider,
        installation: &'a Installation,
        settings: &'a RenewalSettings<'a>,
    ) -> Renewals<'a> {
        Renewals {
            sessions: self.sessions(store),
            calls: provider,
            provider: &installation.provider,
            keys: &installation.keys,
            client: &installation.client,
            settings,
            accipiter: &NoAccipiter,
        }
    }

    /// The feed of the server over `store`, started.
    async fn feed<'a>(&'a self, store: &'a MemoryStore) -> FeedWriter<'a> {
        FeedWriter::start(
            store,
            &self.clock,
            &self.randomness,
            Version::parse("0.2.0").unwrap(),
        )
        .await
        .unwrap()
    }

    /// Signs the person in on this server over `store`: the identifier of the new session.
    async fn sign_in(&self, store: &MemoryStore, installation: &Installation) -> SessionIdentifier {
        self.sign_in_with(store, installation.new_session()).await
    }

    /// Creates the session `new` on this server over `store`: the identifier of the session.
    async fn sign_in_with(&self, store: &MemoryStore, new: NewSession) -> SessionIdentifier {
        let mut feed = self.feed(store).await;
        let mut memory = HeldSessions::new();
        let created = self
            .sessions(store)
            .create(&mut feed, &mut memory, new)
            .await
            .unwrap();
        let SetCookie::Set(CookieName::Session, cookie) = &created.cookie else {
            panic!("the session cookie is set");
        };
        SessionIdentifier::from_bytes(*cookie.bits())
    }

    /// The record of the live session `identifier` in `store`, or `None` when it ended.
    async fn record(
        &self,
        store: &MemoryStore,
        identifier: &SessionIdentifier,
    ) -> Option<SessionRecord> {
        let read = HeldSessions::new()
            .session(&self.sessions(store).steps, identifier)
            .await
            .unwrap();
        let SealedRead::Found(step) = read else {
            panic!("the session is in the store");
        };
        step.document().body.as_ref().and_then(SessionRecord::read)
    }

    /// Moves the clock of the server `seconds` forward.
    fn wait(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

/// A token answer of the provider with `id_token`, the access token `access` and the refresh
/// token `refresh`, living 300 seconds.
fn token_answer(id_token: Option<&str>, access: &str, refresh: Option<&str>) -> (u16, String) {
    let mut members = vec![
        format!(r#""access_token":"{access}""#),
        r#""token_type":"Bearer""#.to_owned(),
        format!(r#""expires_in":{TOKEN_LIFE_SECONDS}"#),
    ];
    if let Some(token) = id_token {
        members.push(format!(r#""id_token":"{token}""#));
    }
    if let Some(token) = refresh {
        members.push(format!(r#""refresh_token":"{token}""#));
    }
    (200, format!("{{{}}}", members.join(",")))
}

/// An answer of the user information endpoint for `subject` with the groups `groups`.
fn user_information(subject: &str, groups: &str) -> (u16, String) {
    (200, format!(r#"{{"sub":"{subject}","groups":{groups}}}"#))
}

/// The `sub` of the person of the session.
const SUBJECT: &str = "a1b2c3d4-person-0002";
