//! What the targets of the receipt check share: an Accipiter that publishes one key, the published
//! test key of RFC 8037, whose private part the target may sign with, and gives one receipt to
//! every request.

use std::num::NonZeroUsize;
use std::sync::{Arc, OnceLock};

use ceyx_accipiter_client::{CompactReceipt, RequestIdentifier, SessionIdentifier};
use ceyx_clock_and_randomness::{Clock, SystemClock};
use ceyx_crypto::{SignedContent, SigningKey, sign_compact_jws};
use ceyx_receipt_check::{
    ExpectedReceipt, FingerprintWorkers, KeysFuture, ReceiptByIdentifier, ReceiptChecker,
    ReceiptFuture, ReceiptKeyring, ReceiptKeys, ResultPart,
};
use tokio::runtime::Runtime;

/// The document of the key, as Accipiter publishes it.
const KEYS: &[u8] = include_bytes!("../../crates/receipt_check/src/tests/accipiter/keys.json");

/// The private key of RFC 8037, appendix A.1.
const SEED: &[u8] = b"9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The PKCS #8 document of an Ed25519 key before its seed (RFC 8410, section 7).
const PREFIX: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
];

/// The port of the keys.
struct OneKey;

impl ReceiptKeys for OneKey {
    fn fetch(&self) -> KeysFuture<'_> {
        Box::pin(async { Ok(KEYS.to_vec()) })
    }
}

/// The port of the receipts: the one it holds, whatever is asked.
pub struct OneReceipt(pub CompactReceipt);

impl ReceiptByIdentifier for OneReceipt {
    fn receipt<'a>(&'a self, _: &'a RequestIdentifier) -> ReceiptFuture<'a> {
        Box::pin(async { Ok(Some(self.0.clone())) })
    }
}

/// What every run shares, made at the first one.
pub struct Checking {
    /// The runtime of the runs.
    pub runtime: Runtime,
    /// The check.
    pub checker: ReceiptChecker,
    /// The key.
    key: SigningKey,
}

impl Checking {
    /// The runtime, the check and the key, made once; `None` when one cannot be made.
    pub fn shared() -> Option<&'static Self> {
        static SHARED: OnceLock<Option<Checking>> = OnceLock::new();
        SHARED.get_or_init(Self::new).as_ref()
    }

    fn new() -> Option<Self> {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let keyring = ReceiptKeyring::new(Arc::new(OneKey), clock);
        let workers = FingerprintWorkers::new(NonZeroUsize::MIN);
        let digit = |digit: u8| char::from(digit).to_digit(16);
        let seed = SEED.chunks(2).map(|pair| match pair {
            [high, low] => u8::try_from(digit(*high)? * 16 + digit(*low)?).ok(),
            _ => None,
        });
        let document = PREFIX.into_iter().map(Some).chain(seed);
        Some(Self {
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?,
            checker: ReceiptChecker::new(Arc::new(keyring), workers),
            key: SigningKey::from_pkcs8(&document.collect::<Option<Vec<_>>>()?).ok()?,
        })
    }

    /// The receipt `payload` signed by the key.
    pub fn signed(&self, payload: &[u8]) -> Option<CompactReceipt> {
        sign_compact_jws(&self.key, SignedContent::AccipiterReceipt, payload)
            .ok()
            .map(CompactReceipt)
    }
}

/// The request every target expects the receipt of.
#[must_use]
pub fn expected() -> ExpectedReceipt {
    ExpectedReceipt {
        request_id: RequestIdentifier("0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b".to_owned()),
        session: SessionIdentifier("0193a1b0-1111-7222-8333-444455556666".to_owned()),
        part: ResultPart::Whole,
    }
}
