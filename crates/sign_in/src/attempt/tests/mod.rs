//! The tests of the sign-in attempt (SGN-1.1, SGN-1.4, SGN-2.2, SGN-3.1 to SGN-3.5, SGN-3.19,
//! SGN-5.1), one file per part.

mod discovery;
mod encoding;
mod entries;
mod fakes;
mod finish;
mod keys;
mod limits;
mod place;
mod provider;
mod reasons;
mod record;
mod start;
mod user_information;

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock, Randomness, ScriptedRandomness, WallTime};
use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::CookieValue;
use ceyx_storage::session::{SealedSteps, SessionKeys};

use super::{
    AcceptedAnswer, AcceptedAttempt, AdmittedStart, ArrivedAt, AttemptSettings, ClientIdentity,
    ClientProof, FinishFailure, GroupsSource, KeptPlace, ProviderAnswer, ProviderMetadata,
    ReturnAddress, SecretText, SignInAttempts, StartFailure, StartLimits, StartedAttempt,
};
use fakes::{FakeProvider, MemoryStore};

/// The invented issuer of the tests.
const ISSUER: &str = "https://id.example.test/realms/ceyx";

/// Its authorization endpoint.
const AUTHORIZATION: &str = "https://id.example.test/realms/ceyx/protocol/openid-connect/auth";

/// Its token endpoint.
const TOKEN: &str = "https://id.example.test/realms/ceyx/protocol/openid-connect/token";

/// Its pushed authorization request endpoint.
const PUSHED: &str = "https://id.example.test/realms/ceyx/protocol/openid-connect/ext/par/request";

/// The address of its keys.
const KEYS_ADDRESS: &str = "https://id.example.test/realms/ceyx/protocol/openid-connect/certs";

/// The invented client identifier of Ceyx.
const CLIENT_ID: &str = "ceyx-client";

/// The invented client secret.
const CLIENT_SECRET: &str = "s3cret value";

/// The invented address of Ceyx.
const SERVER_ADDRESS: &str = "https://ceyx.example.test";

/// The key of `keys.sessions` of the tests: the bytes 0x20 to 0x3f.
const KEY: &str = "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";

/// Another key: the bytes 0x40 to 0x5f.
const OTHER_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";

/// The `id` of the first issuer entry.
const FIRST_ENTRY: &str = "people";

/// 2026-12-10T09:00:12.500Z in nanoseconds since 1970.
const START_NANOSECONDS: i128 = 1_796_893_212_500_000_000;

/// A discovery document of the issuer, with `extra` members added.
fn discovery_document(extra: &str) -> String {
    format!(
        r#"{{"issuer":"{ISSUER}","authorization_endpoint":"{AUTHORIZATION}","token_endpoint":"{TOKEN}","jwks_uri":"{KEYS_ADDRESS}","code_challenge_methods_supported":["plain","S256"]{extra}}}"#
    )
}

/// The metadata of `discovery_document(extra)`.
fn metadata(extra: &str) -> ProviderMetadata {
    ProviderMetadata::read(
        discovery_document(extra).as_bytes(),
        ISSUER,
        GroupsSource::IdToken,
    )
    .unwrap()
}

/// One server of the tests: its store, keys, ports, provider and limits.
struct Setup {
    /// The store.
    store: MemoryStore,
    /// The keys of `keys.sessions`.
    keys: SessionKeys,
    /// The clock.
    clock: ManualClock,
    /// The randomness.
    randomness: ScriptedRandomness,
    /// The provider.
    provider: FakeProvider,
    /// The provider's metadata.
    metadata: ProviderMetadata,
    /// Ceyx as a client.
    client: ClientIdentity,
    /// The settings.
    settings: AttemptSettings,
    /// The limits.
    limits: Mutex<StartLimits>,
}

impl Setup {
    /// A server whose provider's discovery document has `extra` members.
    fn new(extra: &str) -> Self {
        let bytes = (0..400_000_u32)
            .map(|index| u8::try_from((index * 7 + index / 251) % 251).unwrap())
            .collect();
        Self {
            store: MemoryStore::default(),
            keys: keys(KEY),
            clock: ManualClock::new(WallTime::from_unix_nanoseconds(START_NANOSECONDS)),
            randomness: ScriptedRandomness::new(bytes),
            provider: FakeProvider::default(),
            metadata: metadata(extra),
            client: ClientIdentity::new(
                CLIENT_ID.to_owned(),
                ClientProof::Secret(SecretText::new(CLIENT_SECRET.to_owned())),
            ),
            settings: AttemptSettings {
                entry: entry(FIRST_ENTRY),
                return_address: ReturnAddress::of_server(SERVER_ADDRESS),
                resource: None,
                life: Duration::from_mins(10),
            },
            limits: Mutex::new(StartLimits::new(20, 10_000)),
        }
    }

    /// The attempts of this server.
    fn attempts(&self) -> SignInAttempts<'_> {
        self.attempts_with(&self.keys)
    }

    /// The attempts of this server, its steps sealed and opened with `keys`.
    fn attempts_with<'a>(&'a self, keys: &'a SessionKeys) -> SignInAttempts<'a> {
        SignInAttempts {
            steps: SealedSteps {
                store: &self.store,
                keys,
                clock: &self.clock,
                randomness: &self.randomness,
                server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
            },
            calls: &self.provider,
            provider: &self.metadata,
            client: &self.client,
            settings: &self.settings,
        }
    }

    /// Starts an attempt from the address `192.0.2.1` toward `place`.
    async fn start(&self, place: &str) -> StartedAttempt {
        self.start_from(&self.attempts(), 1, place).await.unwrap()
    }

    /// Admits a start from `192.0.2.<last>` and starts it with `attempts` toward `place`.
    async fn start_from(
        &self,
        attempts: &SignInAttempts<'_>,
        last: u8,
        place: &str,
    ) -> Result<StartedAttempt, StartFailure> {
        let ports: (&dyn Clock, &dyn Randomness) = (&self.clock, &self.randomness);
        let life = self.settings.life;
        let admitted = AdmittedStart::new(&self.limits, address(last), life, ports)?;
        attempts
            .start(admitted, KeptPlace::new(place).unwrap())
            .await
    }

    /// Accepts `answer` at the return address of the only entry of the installation in the browser
    /// that sends `cookie`.
    async fn accept(
        &self,
        answer: &ProviderAnswer,
        cookie: Option<&CookieValue>,
    ) -> Result<AcceptedAnswer, FinishFailure> {
        accept(&self.attempts(), &self.limits, answer, cookie).await
    }

    /// Moves the clock on by `seconds`.
    fn wait(&self, seconds: u64) {
        self.clock.advance(Duration::from_secs(seconds));
    }
}

impl SignInAttempts<'_> {
    /// Accepts `answer` at the return address of the only entry of the installation in the browser
    /// that sends `cookie`, and exchanges its code: a whole return.
    async fn finish(
        &self,
        answer: &ProviderAnswer,
        cookie: Option<&CookieValue>,
    ) -> Result<AcceptedAttempt, FinishFailure> {
        let limits = Mutex::new(StartLimits::new(20, 10_000));
        let accepted = accept(self, &limits, answer, cookie).await?;
        self.exchange_code(accepted)
            .await
            .map_err(|refused| FinishFailure::Refused(refused.reason))
    }
}

/// Accepts `answer` at the return address of the entry of `attempts`, the only one, in the browser
/// that sends `cookie`.
async fn accept(
    attempts: &SignInAttempts<'_>,
    limits: &Mutex<StartLimits>,
    answer: &ProviderAnswer,
    cookie: Option<&CookieValue>,
) -> Result<AcceptedAnswer, FinishFailure> {
    let arrived_at = ArrivedAt {
        steps: SealedSteps {
            server: attempts.steps.server.clone(),
            ..attempts.steps
        },
        limits,
        entry: &attempts.settings.entry,
        issuer: attempts.provider.issuer(),
        is_only_entry: true,
    };
    arrived_at.accept(answer.clone(), cookie).await
}

/// The `id` of an issuer entry.
fn entry(id: &str) -> Identifier {
    Identifier::parse(id).unwrap()
}

/// The keys of `keys.sessions` holding `key`.
fn keys(key: &str) -> SessionKeys {
    SessionKeys::from_configured(&[key.as_bytes()]).unwrap()
}

/// The client address `192.0.2.<last>`.
fn address(last: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(192, 0, 2, last))
}

/// The decoded parameters of the form or query `text`.
fn parameters(text: &str) -> Vec<(String, String)> {
    text.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap();
            (decode(name), decode(value))
        })
        .collect()
}

/// The value of the parameter `name` of `pairs`.
fn parameter<'a>(pairs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, value)| value.as_str())
}

/// The parameters of the query of `address`.
fn query_of(address: &str) -> Vec<(String, String)> {
    parameters(address.split_once('?').unwrap().1)
}

/// `text` with its `+` and percent escapes decoded.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => decoded.push(b' '),
            b'%' => {
                let digits = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap();
                decoded.push(u8::from_str_radix(digits, 16).unwrap());
                index += 2;
            }
            byte => decoded.push(byte),
        }
        index += 1;
    }
    String::from_utf8(decoded).unwrap()
}
