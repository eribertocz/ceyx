//! The sign-in attempt: discovery of the identity provider, `state`, `nonce` and PKCE,
//! pushed authorization requests, the return address and the start limit (SGN-3, SGN-5.1).
//!
//! Ceyx is a confidential client of the company's provider (SGN-1.1, [`ClientIdentity`]); it
//! trusts only the configured issuers, compared by exact text (SGN-1.4). The provider's
//! addresses come from its discovery document ([`discover`], [`ProviderMetadata`]) and its keys
//! are kept and refreshed ([`ProviderKeys`], SGN-2.2); every call takes at most the time of
//! PRF-4 and 1 MiB and follows no redirect ([`ProviderCalls`]).
//!
//! [`AdmittedStart`] admits a start by the limits of SGN-3.19 ([`StartLimits`]), before the provider
//! is asked for anything. [`SignInAttempts::start`] then asks
//! for the code with PKCE `S256`, the scopes of [`SCOPE`] and Accipiter as [`ResourceIndicator`]
//! when its name is an address (SGN-3.1, SGN-5.1), pushes the
//! request when the provider offers it (SGN-3.4), and keeps the attempt sealed, named by its
//! `state`, bound to the browser by its cookie, with the place the person was going to
//! ([`KeptPlace`], SGN-3.2, SGN-3.3) and the `id` of the issuer entry it is at (REL-5.4), which
//! alone says which issuer an answer is of. [`ArrivedAt::accept`] accepts the answer at the
//! fixed [`ReturnAddress`] of that entry once, or refuses it with `CYX_SIGN_FAILED` and the
//! reason for the log ([`AttemptRefusal`], SGN-3.5, REL-5.5), before any call to a provider;
//! [`SignInAttempts::exchange_code`] exchanges its code ([`ExchangedTokens`]). The refresh grant of a
//! renewal is proved and read the same way (SGN-5.3).
//!
//! When the groups come from the user information endpoint ([`GroupsSource`], SGN-2.4), the
//! discovery document must name it, and [`read_user_information`] asks it once with the access
//! token after the ID token is validated; any failure is `CYX_SIGN_FAILED`
//! ([`UserInformationRefusal`], SGN-3.21).
//!
//! Each refusal says why in a form the log may hold ([`SignInRefusal`], SGN-12.1): its name, its
//! level, and of what the provider answered only the status and a code of the standards
//! ([`ProviderSaid`], SGN-12.4). Those whoever installs Ceyx can act on are [`RefusalReason`], and
//! the scopes that were not given [`AccipiterScope`] (SGN-12.5).
//!
//! Nothing here logs or prints a token, a code, a `state`, a `nonce`, a verifier, a secret or
//! a cookie (SGN-1.3, ENG-3.10).

mod admission;
mod client;
mod discovery;
mod encoding;
mod exchange;
mod finish;
mod json;
mod keys;
mod limits;
mod place;
mod provider;
mod reason;
mod record;
mod refusal;
mod resource;
mod said;
mod scopes;
mod start;
mod unread;
mod user_information;
mod values;

pub use admission::AdmittedStart;
pub use client::{ClientIdentity, ClientProof};
pub use discovery::{GroupsSource, ProviderMetadata, discover, discover_or_say_why};
pub(crate) use encoding::{base64url, from_base64url};
pub use exchange::ExchangedTokens;
pub(crate) use exchange::{RefreshAnswer, TokenAnswer, refresh};
pub use finish::{AcceptedAnswer, AcceptedAttempt, ArrivedAt, ProviderAnswer};
pub use keys::{KEYS_LONGEST_KEPT, ProviderKeys, UNKNOWN_KEY_PAUSE};
pub use limits::StartLimits;
pub use place::{KeptPlace, ReturnAddress};
pub use provider::{
    MOST_ANSWER_BYTES, ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest,
};
pub use reason::{RefusalReason, SignInRefusal};
pub use refusal::{AttemptRefusal, FinishFailure, RefusedExchange};
pub use resource::ResourceIndicator;
pub use said::ProviderSaid;
pub use scopes::AccipiterScope;
pub use start::{AttemptSettings, SCOPE, SignInAttempts, StartFailure, StartedAttempt};
pub use unread::ProviderUnread;
pub use user_information::{
    RefusedUserInformation, UserInformation, UserInformationRefusal, read_user_information,
};
pub use values::SecretText;

#[cfg(test)]
mod tests;
