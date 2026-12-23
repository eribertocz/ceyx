//! The step `identity.discovery` of `ceyx check` (ADM-2.3, SGN-2.2, SGN-2.12), over every issuer
//! entry, with one problem for each that fails (REL-5.7): its issuer
//! reachable and its discovery document valid and, for a client key, the method and the
//! algorithm of the client assertion offered by the provider, and the user information
//! endpoint when groups come from it (SGN-3.21).

use std::sync::OnceLock;

use ceyx_configuration::{ClientProofSecret, Configuration, IssuerEntry, Secrets};
use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode};
use ceyx_sign_in::attempt::{
    GroupsSource, MOST_ANSWER_BYTES, ProviderCalls, ProviderFuture, ProviderRequest, discover,
};

use super::client_key::client_key_algorithm;
use crate::lines::{Lines, OutputBroken, Problem, Step};
use crate::runtime::on_current_thread;

/// The start of the place of an issuer entry, before its number (REL-3.4).
const ENTRIES: &str = "/identity/issuers";

/// The choice of `groups_from` that reads the groups from the user information
/// endpoint (SGN-3.21).
const USER_INFORMATION: &str = "userinfo";

/// The method of the client assertion (SGN-2.12).
const PRIVATE_KEY_JWT: &str = "private_key_jwt";

/// The member of the discovery document that lists the methods of the token endpoint.
const METHODS: &str = "token_endpoint_auth_methods_supported";

/// The member of the discovery document that lists the algorithms of the client assertion.
const ALGORITHMS: &str = "token_endpoint_auth_signing_alg_values_supported";

/// The algorithms a client key gives (CFG-3.25, SGN-2.12), in no particular order.
const KEY_ALGORITHMS: [&str; 3] = ["RS256", "ES256", "EdDSA"];

/// The deepest discovery document read. It must equal the depth sign-in reads the document
/// with (`DEEPEST_ANSWER` of its JSON reader), or a document `discover` accepted would be read
/// here as one without members.
const DEEPEST_DOCUMENT: u32 = 32;

/// The calls of `calls`, keeping the body of the answer 200 to the discovery request, so
/// that the step reads the document [`discover`] accepted.
struct KeepingDocument<'calls> {
    /// The calls to the provider.
    calls: &'calls dyn ProviderCalls,
    /// The body of the answer 200.
    document: OnceLock<Vec<u8>>,
}

impl ProviderCalls for KeepingDocument<'_> {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        Box::pin(async move {
            let answer = self.calls.call(request).await?;
            if let Ok(reply) = &answer
                && reply.status == 200
            {
                let _ = self.document.set(reply.body.clone());
            }
            Ok(answer)
        })
    }
}

/// What the step `identity.discovery` found of the issuer entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IdentityOutcome {
    /// Every entry passed.
    Passed,
    /// One entry at least passed, and every other failed with `CYX_SIGN_PROVIDER_UNAVAILABLE`:
    /// `ceyx check` fails, and `ceyx serve` goes on (REL-5.7).
    SomeUnavailable,
    /// No entry passed, or one failed in another way.
    Failed,
}

/// Runs `identity.discovery` on each entry `configuration` has, in their order, and tells what it
/// found; prints nothing and passes when it has none (ADM-7.6). With a client key, the
/// provider's methods and algorithms are compared with it; `secrets` is `None` when the step
/// `secrets` failed, and then only the method is compared.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(super) fn identity_discovery(
    configuration: &Configuration,
    secrets: Option<&Secrets>,
    provider: Option<&dyn ProviderCalls>,
    lines: &mut Lines<'_>,
) -> Result<IdentityOutcome, OutputBroken> {
    let entries = configuration.issuers().count();
    if entries == 0 {
        return Ok(IdentityOutcome::Passed);
    }
    let problems: Vec<Problem> = configuration
        .issuers()
        .enumerate()
        .filter_map(|numbered| entry_problem(numbered, secrets, provider))
        .collect();
    if problems.is_empty() {
        lines.ok(Step::IdentityDiscovery)?;
        return Ok(IdentityOutcome::Passed);
    }
    let unavailable = RetryAfterErrorCode::SIGN_PROVIDER_UNAVAILABLE.as_str();
    let only_unavailable = problems.iter().all(|problem| problem.code == unavailable);
    let outcome = if only_unavailable && problems.len() < entries {
        IdentityOutcome::SomeUnavailable
    } else {
        IdentityOutcome::Failed
    };
    lines.problem_lines(Step::IdentityDiscovery, problems)?;
    Ok(outcome)
}

/// The problem of the entry `numbered`, its number and itself, or `None` when it passes.
fn entry_problem(
    numbered: (usize, &IssuerEntry),
    secrets: Option<&Secrets>,
    provider: Option<&dyn ProviderCalls>,
) -> Option<Problem> {
    let (index, entry) = numbered;
    let at_issuer = |failure: &Failure| at(index, "issuer", failure, Vec::new());
    let Some(calls) = provider else {
        return Some(at_issuer(&Failure::internal()));
    };
    match read_document(calls, entry.issuer(), groups_source(entry)) {
        Err(failure) => Some(at_issuer(&failure)),
        Ok(document) => client_key_problem(numbered, secrets, &document),
    }
}

/// The source of the groups `entry` chooses: the user information endpoint for `userinfo`, the ID
/// token otherwise (its default, SGN-2.4).
fn groups_source(entry: &IssuerEntry) -> GroupsSource {
    if entry.groups_from() == USER_INFORMATION {
        GroupsSource::UserInformation
    } else {
        GroupsSource::IdToken
    }
}

/// The problem of `failure` at the key `key` of the entry `index`, accepting `accepted`.
fn at(index: usize, key: &str, failure: &Failure, accepted: Vec<String>) -> Problem {
    Problem {
        code: failure.code_text(),
        place: format!("{ENTRIES}/{index}/{key}"),
        accepted,
    }
}

/// The discovery document of `issuer`, read through `calls` and checked by [`discover`] for
/// the groups from `groups_from`.
///
/// # Errors
///
/// The failure of [`discover`]; `CYX_INTERNAL` when the runtime cannot be built.
fn read_document(
    calls: &dyn ProviderCalls,
    issuer: &str,
    groups_from: GroupsSource,
) -> Result<Vec<u8>, Failure> {
    let keeping = KeepingDocument {
        calls,
        document: OnceLock::new(),
    };
    on_current_thread(discover(&keeping, issuer, groups_from))
        .unwrap_or_else(|| Err(Failure::internal()))?;
    keeping.document.into_inner().ok_or_else(Failure::internal)
}

/// The problem of SGN-2.12 at the client key of the entry `numbered`, its number and itself, when Ceyx proves itself there
/// with a client key and `document` lists methods without `private_key_jwt`, or
/// algorithms without that of the key; `None` otherwise. The problem accepts the algorithms of
/// `document` that a client key gives, in its order, each once.
fn client_key_problem(
    numbered: (usize, &IssuerEntry),
    secrets: Option<&Secrets>,
    document: &[u8],
) -> Option<Problem> {
    let (index, entry) = numbered;
    entry.client_key()?;
    let members = members(document);
    let methods = listed(&members, METHODS);
    let algorithms = listed(&members, ALGORITHMS);
    let method_refused = methods.is_some_and(|methods| !methods.contains(&PRIVATE_KEY_JWT));
    let algorithm = match secrets.and_then(|secrets| secrets.client_proof(index)) {
        Some(ClientProofSecret::Key(key)) => client_key_algorithm(key.expose()),
        Some(ClientProofSecret::Secret(_)) | None => None,
    };
    let algorithm_refused = match (&algorithms, algorithm) {
        (Some(listed), Some(algorithm)) => !listed.contains(&algorithm),
        _ => false,
    };
    if !method_refused && !algorithm_refused {
        return None;
    }
    let mut accepted: Vec<String> = Vec::new();
    for name in algorithms.unwrap_or_default() {
        if KEY_ALGORITHMS.contains(&name) && !accepted.iter().any(|kept| kept == name) {
            accepted.push(name.to_owned());
        }
    }
    let invalid = Failure::new(ErrorCode::ADM_CONFIG_INVALID);
    Some(at(index, "client_key", &invalid, accepted))
}

/// The members of the JSON object `document`, which [`discover`] already read as one.
fn members(document: &[u8]) -> Vec<(String, Node)> {
    let limits = MaxDocumentBytes::new(MOST_ANSWER_BYTES)
        .zip(MaxDepth::new(DEEPEST_DOCUMENT))
        .map(|(bytes, depth)| DocumentLimits { bytes, depth });
    match limits.map(|limits| read_json_object(document, limits)) {
        Some(Ok(Node::Object(members))) => members,
        _ => Vec::new(),
    }
}

/// The texts the member `name` of `members` lists, or `None` when the document leaves it out.
/// A member that is not a list lists nothing; an item that is not a text is not listed.
fn listed<'a>(members: &'a [(String, Node)], name: &str) -> Option<Vec<&'a str>> {
    let (_, value) = members.iter().find(|(found, _)| found == name)?;
    let Node::List(items) = value else {
        return Some(Vec::new());
    };
    Some(
        items
            .iter()
            .filter_map(|item| match item {
                Node::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect(),
    )
}
