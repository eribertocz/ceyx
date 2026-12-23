//! The row STO-12.15: content saved again while it is condemned or being deleted. No step ever
//! names content that is missing (STO-9.6, STO-9.7).

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::document::{Identifier, SafeInteger};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EntryStateContentName, EntryStateDocument, EntryStateTrash};
use ceyx_library::entry::{entry_body, entry_sequence, read_entry};
use ceyx_storage::removal::save_content;
use ceyx_storage::sequence::{
    ContentName, NewStep, StepHolding, WriteOutcome, read_content, write_content,
};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::tree::{ReadFuture, Several};
use tokio::task::JoinSet;

use crate::cleaning::CleaningServer;
use crate::data::hexadecimal;
use crate::follower::{FollowingServer, ROUND_EVERY};
use crate::library::kept;
use crate::memory_store::MemoryStore;
use crate::people::Someone;
use crate::report::Row;
use crate::run::{Run, ShiftedClock};
use crate::small::{import, server_in_memory};
use crate::texts::Words;

/// The name of the row.
const ROW: &str = "STO-12.15";

/// How many contents are saved again: how many installations, and the contents of each.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Contents {
    /// The installations, all at once.
    pub(crate) installations: usize,
    /// The entries of each in the trash bin, past their time; each names two contents, its
    /// draft and its published version.
    pub(crate) entries: usize,
}

impl Contents {
    /// The 1 000 contents of STO-12.15.
    pub(crate) const MEASURED: Self = Self {
        installations: 10,
        entries: 50,
    };
}

/// The most bytes of a content of the row.
const MOST_BYTES: u64 = 1_000;

/// How many contents are saved between two rounds of the server that saves them.
const BETWEEN_ROUNDS: usize = 4;

/// The hours of the clocks of the cleaning turns: the one that condemns, a day before the one
/// that deletes; then a condemning and a deleting turn more, which must spare what was saved.
const TURN_HOURS: [i64; 4] = [-25, 0, 25, 50];

/// What an installation of the row holds in memory.
struct Prepared {
    /// The objects.
    store: &'static MemoryStore,
    /// The bytes of each content.
    contents: Vec<Vec<u8>>,
    /// An entry the steps that name them again are made from.
    model: EntryStateDocument,
}

/// `name` as a state writes it.
fn written(name: &ContentName) -> Result<EntryStateContentName, Failure> {
    Ok(EntryStateContentName {
        generation: SafeInteger::new(i64::from(name.generation())).ok_or_else(Failure::internal)?,
        sha256: hexadecimal(name.digest()),
    })
}

/// The entry `state` as the first step of its sequence.
async fn write_entry(
    server: &crate::library::LibraryServer,
    state: &EntryStateDocument,
) -> Result<(), Failure> {
    let step = NewStep {
        holding: StepHolding::State(entry_body(state)?),
        record_id: None,
        claim: None,
    };
    let written = server
        .writer
        .write(&entry_sequence(&state.id)?, None, step)
        .await?;
    match written {
        WriteOutcome::Written(_) => Ok(()),
        WriteOutcome::Taken(_) => Err(Failure::internal()),
    }
}

/// Writes in memory `entries` entries in the trash bin, past their time, each with two contents
/// of its own.
async fn prepare(run: &Run, entries: usize) -> Result<Prepared, Failure> {
    let (store, server) = server_in_memory(run.clock, run.randomness).await?;
    let (words, author) = (Words::new(run.randomness)?, Someone::author(0));
    let id = import(&server, &words, &author, None).await?;
    let model = read_entry(server.store, &id)
        .await?
        .ok_or_else(Failure::internal)?
        .state;
    let mut contents = Vec::with_capacity(2 * entries);
    for number in 0..entries {
        let mut state = model.clone();
        state.id =
            Identifier::parse(&format!("e_deleted_{number}")).ok_or_else(Failure::internal)?;
        state.name = format!("Deleted {number}");
        let mut named = Vec::with_capacity(2);
        for part in ["draft", "published"] {
            let bytes = format!("{{\"{part}\":{number}}}").into_bytes();
            named.push(written(
                &write_content(server.store, bytes.clone(), 0).await?,
            )?);
            contents.push(bytes);
        }
        let published = named.pop().ok_or_else(Failure::internal)?;
        state.first_version = named.pop().ok_or_else(Failure::internal)?;
        state.published = Some(ceyx_contracts::generated::EntryStatePublished {
            at: state.changed.clone(),
            by: state.created.by.clone(),
            content: published,
            note: None,
        });
        state.trash = Some(EntryStateTrash {
            by: state.created.by.clone(),
            from: state.folder.clone(),
            since: state.changed.clone(),
            // Past, as `since` is.
            until: state.changed.clone(),
            with: None,
        });
        write_entry(&server, &state).await?;
    }
    Ok(Prepared {
        store,
        contents,
        model,
    })
}

/// The server that saves the contents again.
struct Saver {
    /// The server.
    server: FollowingServer,
    /// The entry the steps are made from.
    model: EntryStateDocument,
    /// The names the steps gave.
    named: Vec<ContentName>,
}

impl Saver {
    /// Saves each of `contents` again and names it in a step of a new entry, a round of the
    /// feeds before every few (STO-9.6).
    async fn save(&mut self, contents: &[Vec<u8>]) -> Result<(), Failure> {
        for few in contents.chunks(BETWEEN_ROUNDS) {
            self.server.round().await?;
            let first = self.named.len();
            let saves = few
                .iter()
                .zip(first..)
                .map(|(bytes, number)| -> ReadFuture<'_, _> {
                    Box::pin(save_one(&self.server, &self.model, bytes, number))
                });
            let mut saves = Several::new(saves);
            let mut named = Vec::with_capacity(few.len());
            while let Some(name) = saves.next().await {
                named.push(name?);
            }
            drop(saves);
            self.named.extend(named);
        }
        Ok(())
    }
}

/// Saves `bytes` through `server` and names them in the first step of the entry `number`.
async fn save_one(
    server: &FollowingServer,
    model: &EntryStateDocument,
    bytes: &[u8],
    number: usize,
) -> Result<ContentName, Failure> {
    let library = &server.library;
    let name = save_content(library.store, bytes.to_vec(), library.condemned).await?;
    let mut state = model.clone();
    state.id = Identifier::parse(&format!("e_again_{number}")).ok_or_else(Failure::internal)?;
    state.name = format!("Again {number}");
    state.first_version = written(&name)?;
    write_entry(library, &state).await?;
    Ok(name)
}

/// What an installation gave.
#[derive(Clone, Copy, Debug, Default)]
struct Saved {
    /// The contents saved again.
    contents: usize,
    /// Those that took another generation.
    again: usize,
    /// The names of steps whose content is missing.
    missing: usize,
}

/// Runs the row in `installation`: a third of the contents saved while the first turn condemns
/// them, a third while they are condemned, and a third while the next turn deletes them; then
/// two turns more.
async fn save_in(
    run: Run,
    installation: Arc<dyn ObjectStore>,
    contents: Vec<Vec<u8>>,
    model: EntryStateDocument,
) -> Result<Saved, Failure> {
    let store = run.server_store(&installation);
    let (server, _) = FollowingServer::start(store, run.clock, run.randomness, None).await?;
    let mut saver = Saver {
        server,
        model,
        named: Vec::with_capacity(contents.len()),
    };
    let mut turns = Vec::with_capacity(TURN_HOURS.len());
    for hours in TURN_HOURS {
        let store = run.server_store(&installation);
        let clock = kept(ShiftedClock::new(run.clock, hours));
        turns.push(CleaningServer::start(store, clock, run.randomness).await?);
    }
    let [condemning, deleting, later @ ..] = &turns[..] else {
        return Err(Failure::internal());
    };
    let (first, rest) = contents.split_at(contents.len() / 3);
    let (second, third) = rest.split_at(rest.len() / 2);
    let (turned, ended) = tokio::join!(condemning.turn(), saver.save(first));
    turned.and(ended)?;
    // A server sees the notice of the condemning step within a round (STO-5.3).
    run.clock.sleep(ROUND_EVERY).await;
    saver.save(second).await?;
    let (turned, ended) = tokio::join!(deleting.turn(), saver.save(third));
    turned.and(ended)?;
    for turn in later {
        turn.turn().await?;
    }
    count(&*installation, &saver.named).await
}

/// Counts what `named`, the names the steps gave, are in `store`.
async fn count(store: &dyn ObjectStore, named: &[ContentName]) -> Result<Saved, Failure> {
    let mut saved = Saved {
        contents: named.len(),
        ..Saved::default()
    };
    for name in named {
        if name.generation() > 0 {
            saved.again += 1;
        }
        if read_content(store, name, MOST_BYTES).await? == ReadOutcome::Absent {
            saved.missing += 1;
        }
    }
    Ok(saved)
}

/// Runs the row in every installation at once.
async fn measure(run: &Run, contents: Contents) -> Result<(Saved, Duration), Failure> {
    let start = run.clock.monotonic();
    let prepared = prepare(run, contents.entries).await?;
    let mut installations = JoinSet::new();
    for number in 0..contents.installations {
        let installation = run.installation(&format!("contents-{number}"));
        run.copy(prepared.store.copy()?, &installation).await?;
        installations.spawn(save_in(
            run.clone(),
            installation,
            prepared.contents.clone(),
            prepared.model.clone(),
        ));
    }
    let mut every = Saved::default();
    while let Some(saved) = installations.join_next().await {
        let saved = saved.map_err(|_| Failure::internal())??;
        every.contents += saved.contents;
        every.again += saved.again;
        every.missing += saved.missing;
    }
    Ok((every, run.since(start)))
}

/// The row STO-12.15, of `contents`.
pub(crate) async fn measure_contents(run: &Run, contents: Contents) -> Row {
    let (saved, took) = match measure(run, contents).await {
        Ok(measured) => measured,
        Err(failure) => return Row::unmeasured(ROW, &failure),
    };
    let mut failures = Vec::new();
    if saved.missing > 0 {
        failures.push("no step names missing content".to_owned());
    }
    if saved.contents != 2 * contents.installations * contents.entries {
        failures.push("every content saved again".to_owned());
    }
    let measured = format!(
        "{} contents saved again while condemned or being deleted, {} of them under the next generation; {} steps name missing content; {:.0} s",
        saved.contents,
        saved.again,
        saved.missing,
        took.as_secs_f64(),
    );
    Row::new(ROW, measured, failures)
}
