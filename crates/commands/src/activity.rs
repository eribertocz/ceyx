//! `ceyx activity verify` (ADM-7.15): the steps `configuration` and `secrets`, the step that
//! opens the store and `storage.layout`, then `activity.days`, `activity.chains` and
//! `activity.signatures`, each needing the steps before it. The Activity log decides what is
//! whole ([`verify_days`]); here each problem gets the name of its object. A damaged object is
//! one that does not follow. It writes nothing and records nothing, and prints object names and
//! codes only (ADM-7.6).

mod chains;
mod listing;
mod readable;
mod records;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ceyx_activity_log::verify::{Finding, FindingKind, RecordsKept, verify_days};
use ceyx_clock_and_randomness::Clock;
use ceyx_configuration::{Configuration, KeyPath, Secrets};
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_crypto::{JsonWebKeySet, SigningKey, public_key_set};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::store::{ObjectName, ObjectStore, named_store};

use crate::arguments::AskedDays;
use crate::calendar::Day;
use crate::configuration_steps::read_configuration_and_secrets;
use crate::layout_commands::run_after_layout;
use crate::lines::{Lines, OutputBroken, Step};
use crate::pem::private_key_document;
use crate::status::ExitStatus;
use crate::storage_commands::Inputs;

use chains::NotFollowing;
use listing::{Listing, Range};
use readable::Readable;

/// The steps of the log, in their order (ADM-7.15).
const LOG_STEPS: [Step; 3] = [
    Step::ActivityDays,
    Step::ActivityChains,
    Step::ActivitySignatures,
];

/// The milliseconds of a day.
const DAY_MILLISECONDS: u64 = 86_400_000;

/// The objects each step of the log names, in the order of [`LOG_STEPS`].
pub(crate) type Broken = [BTreeSet<ObjectName>; 3];

/// The chains that are not whole, each with its object that does not follow.
type BrokenChains = BTreeMap<SequenceName, ObjectName>;

/// Runs `ceyx activity verify` of the days `asked` on the configuration at `path`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn activity_verify(
    path: &Path,
    asked: AskedDays,
    inputs: &Inputs<'_, '_>,
    lines: &mut Lines<'_>,
) -> Result<ExitStatus, OutputBroken> {
    let (configuration, secrets) =
        match read_configuration_and_secrets(path, inputs.registry, inputs.secrets, lines)? {
            Ok(read) => read,
            Err(status) => return Ok(status),
        };
    let clock = &*inputs.ports.clock;
    let steps = async |store: &dyn ObjectStore, lines: &mut Lines<'_>| {
        let verified = verified(store, &configuration, &secrets, clock, asked).await;
        print_steps(verified, lines)
    };
    let named = named_store(&configuration);
    let passed = run_after_layout(named, &LOG_STEPS, steps, inputs.ports, lines)?;
    lines.verdict(passed)
}

/// What is broken in the log of `store` in the days `asked`, with the keys and the keeping time of
/// `configuration` and `secrets`, on `clock`.
///
/// # Errors
///
/// The failure of the store.
pub(crate) async fn verified(
    store: &dyn ObjectStore,
    configuration: &Configuration,
    secrets: &Secrets,
    clock: &dyn Clock,
    asked: AskedDays,
) -> Result<Broken, Failure> {
    let log = Log {
        store,
        keys: published_keys(secrets)?,
        kept: records_kept(configuration, clock)?,
    };
    log.broken(asked).await
}

/// The line of each step of the log, with what `verified` found: a step whose problems are not
/// all gone makes the later ones `skip`. The failure of the reading is that of the first step.
/// Tells whether every step printed `ok`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn print_steps(
    verified: Result<Broken, Failure>,
    lines: &mut Lines<'_>,
) -> Result<bool, OutputBroken> {
    let broken = match verified {
        Ok(broken) => broken,
        Err(failure) => {
            let [first, later @ ..] = LOG_STEPS;
            return lines
                .fail_then_skip(first, &failure, &later)
                .map(|()| false);
        }
    };
    let chain_broken = Failure::new(ErrorCode::ACT_CHAIN_BROKEN);
    let mut passed = true;
    for (step, names) in LOG_STEPS.into_iter().zip(&broken) {
        if passed {
            passed = lines.listed(step, &chain_broken, names)?;
        } else {
            lines.skip(step)?;
        }
    }
    Ok(passed)
}

/// The published keys of `keys.signing` of `secrets` (CON-15.12, SGN-11).
///
/// # Errors
///
/// [`Failure::internal`] when an item is not a signing key, which the step `secrets` refuses
/// (CFG-3.23).
fn published_keys(secrets: &Secrets) -> Result<JsonWebKeySet, Failure> {
    let path = KeyPath::from_parts("keys", "signing").ok_or_else(Failure::internal)?;
    let keys = secrets
        .list(&path)
        .unwrap_or_default()
        .iter()
        .map(|value| SigningKey::from_pkcs8(&private_key_document(value.expose())?).ok())
        .collect::<Option<Vec<_>>>()
        .ok_or_else(Failure::internal)?;
    JsonWebKeySet::read(&canonical_bytes(&public_key_set(&keys))).map_err(|_| Failure::internal())
}

/// How long `keep.activity` of `configuration` keeps records, on `clock` (CFG-6.1).
///
/// # Errors
///
/// [`Failure::internal`] without the key, whose default the registry gives.
fn records_kept(configuration: &Configuration, clock: &dyn Clock) -> Result<RecordsKept, Failure> {
    let days = KeyPath::from_parts("keep", "activity")
        .and_then(|key| configuration.duration(&key))
        .and_then(|kept| u32::try_from(kept.as_milliseconds() / DAY_MILLISECONDS).ok())
        .ok_or_else(Failure::internal)?;
    Ok(RecordsKept {
        days,
        now: clock.wall_time(),
    })
}

/// Whether `chains`, those found broken on the days before, hold one of `server`: the end that
/// its next chain names is then not known, and that chain is whole in itself.
fn has_chain_of(chains: &BrokenChains, server: &str) -> bool {
    chains.keys().any(|chain| chain.as_str().ends_with(server))
}

/// The log of a store, and what its verification needs.
struct Log<'a> {
    /// The store.
    store: &'a dyn ObjectStore,
    /// The published keys.
    keys: JsonWebKeySet,
    /// How long records are kept: a day past it is verified by its digest alone.
    kept: RecordsKept,
}

impl Log<'_> {
    /// The objects each step names for the days `asked`: none when no day is closed. What is
    /// after a broken day is not looked for: its step is not run.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    async fn broken(&self, asked: AskedDays) -> Result<Broken, Failure> {
        let listing = Listing::read(self.store).await?;
        let mut broken = Broken::default();
        let Some(range) = listing.range(asked) else {
            return Ok(broken);
        };
        for day in listing.broken_days(range) {
            broken[0].insert(listing.digest_object(day)?);
        }
        if !broken[0].is_empty() {
            return Ok(broken);
        }
        let (readable, mut chains) = self.readable(&listing, range).await?;
        for finding in self.findings(&readable, range).await? {
            let day = Day::parse(&finding.day).ok_or_else(Failure::internal)?;
            match (finding.kind, &finding.server) {
                (FindingKind::MissingDay, _) => {
                    broken[0].insert(listing.digest_object(day)?);
                }
                (FindingKind::SignatureInvalid, _) | (_, None) => {
                    broken[2].insert(listing.digest_object(day)?);
                }
                (kind, Some(server)) => {
                    let name = format!("activity/{}/{}", finding.day, server.as_str());
                    let chain = SequenceName::new(&name)?;
                    match chains::first_not_following(&readable, &chain, kind).await? {
                        NotFollowing::AtItsStart(_)
                            if kind == FindingKind::BrokenPrevious
                                && has_chain_of(&chains, server.as_str()) => {}
                        NotFollowing::Inside(object) | NotFollowing::AtItsStart(object) => {
                            chains.insert(chain, object);
                        }
                    }
                }
            }
        }
        broken[1].extend(chains.into_values());
        Ok(broken)
    }

    /// The log without its damaged objects, and the chains of `range` with an object after a gap,
    /// each with that object: a day past its keeping time is left out.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    async fn readable(
        &self,
        listing: &Listing,
        range: Range,
    ) -> Result<(Readable<'_>, BrokenChains), Failure> {
        let mut readable = Readable {
            store: self.store,
            damaged: listing.damaged_digests()?,
        };
        let mut chains = BrokenChains::new();
        let first_kept = Day::parse(&self.kept.first_day()?).ok_or_else(Failure::internal)?;
        let kept = Range {
            first: range.first.max(first_kept),
            ..range
        };
        for (chain, numbers) in listing.chains(kept) {
            let damaged = chains::damaged_steps(self.store, chain, numbers).await?;
            readable.damaged.extend(damaged);
            if let Some(object) = chains::after_a_gap(chain, numbers)? {
                chains.insert(chain.clone(), object);
            }
        }
        Ok((readable, chains))
    }

    /// What the Activity log finds in the days of `range`, its damaged objects read as absent.
    ///
    /// # Errors
    ///
    /// The failure of the store.
    async fn findings(&self, store: &Readable<'_>, range: Range) -> Result<Vec<Finding>, Failure> {
        let text = |day: Day| day.text().ok_or_else(Failure::internal);
        let (from, to) = (text(range.first)?, text(range.last)?);
        verify_days(store, &self.keys, &from, &to, self.kept).await
    }
}
