//! The run of STO-12.3 and STO-12.4: 50 authors over three servers, 45 drafts of their own and
//! one shared by authors 46 to 50, then every draft read again by an undelayed store user.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EditDocument;
use ceyx_storage::draft::{Draft, read_draft};
use ceyx_storage::sequence::{
    ContentName, SequenceName, StepNumber, StepRead, read_step, write_content,
};
use ceyx_storage::store::ObjectStore;
use tokio::task::JoinSet;

use crate::authors::{AuthorSetup, ServerDraft, run_author};
use crate::delayed_store::DelayedStore;
use crate::documents::{Unchanged, edit_template, first_version, key_of};
use crate::servers::{Ports, Server};
use crate::verdict::{AuthorTally, LoadTally};

/// The number of authors.
const AUTHORS: usize = 50;

/// The authors with a draft of their own, 1 to 45; the others share one.
const OWN_DRAFTS: usize = 45;

/// The generation of the content of the drafts (STO-9.6).
const GENERATION: u32 = 0;

/// Where an author works: its server and its draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    /// The server, 0 to 2.
    server: usize,
    /// The draft, an index of the drafts of the run.
    draft: usize,
}

impl Place {
    /// The place of author `number` among `servers` servers: on server `(number − 1) mod 3`,
    /// so 17, 17 and 16 authors, and authors 46 to 50 on servers 0, 1, 2, 0 and 1; its own
    /// draft up to 45, the shared one after.
    const fn of(number: usize, servers: usize) -> Self {
        let servers = if servers == 0 { 1 } else { servers };
        Self {
            server: (number - 1) % servers,
            draft: if number - 1 < OWN_DRAFTS {
                number - 1
            } else {
                OWN_DRAFTS
            },
        }
    }
}

/// What every author of the run shares.
struct Shared {
    /// The drafts: 45 of their own, then the shared one.
    drafts: Vec<Arc<Draft>>,
    /// The edit every edit is made from.
    template: Arc<EditDocument>,
    /// The answers of each server.
    answers: Vec<Arc<AtomicU64>>,
}

/// Runs the 50 authors on `servers`, `edits` edits each, and reads every draft again through
/// `reader`.
pub(crate) async fn measure(
    servers: &[Server],
    reader: &Server,
    ports: &Ports,
    edits: usize,
) -> LoadTally {
    let shared = match prepare(servers, reader).await {
        Ok(shared) => shared,
        Err(failure) => {
            return LoadTally {
                authors: Vec::new(),
                stored_keys: Vec::new(),
                failures: vec![failure.code_text().to_owned()],
            };
        }
    };
    let mut authors = JoinSet::new();
    let mut server_drafts = BTreeMap::new();
    for number in 1..=AUTHORS {
        let place = Place::of(number, servers.len());
        let held = Arc::clone(server_drafts.entry(place).or_default());
        if let Some(setup) = setup_of(number, place, held, servers, &shared, ports, edits) {
            authors.spawn(run_author(setup));
        }
    }
    let mut tallies: Vec<AuthorTally> = authors.join_all().await;
    tallies.sort_by_key(|tally| tally.number);
    let (stored_keys, failures) = read_drafts(&reader.store, &shared.drafts).await;
    LoadTally {
        authors: tallies,
        stored_keys,
        failures,
    }
}

/// The drafts, the edit and the counters of answers of the run, the first version written
/// once through `reader`: every draft starts from it (CON-5.14).
///
/// # Errors
///
/// The failure of the documents or of the store.
async fn prepare(servers: &[Server], reader: &Server) -> Result<Shared, Failure> {
    let first: ContentName = write_content(&*reader.store, first_version()?, GENERATION).await?;
    let mut drafts = Vec::with_capacity(OWN_DRAFTS + 1);
    for index in 0..=OWN_DRAFTS {
        drafts.push(Arc::new(Draft {
            sequence: SequenceName::new(&format!("drafts/d_load_{index:02}"))?,
            first_version: first,
        }));
    }
    Ok(Shared {
        drafts,
        template: Arc::new(edit_template()?),
        answers: servers
            .iter()
            .map(|_| Arc::new(AtomicU64::new(0)))
            .collect(),
    })
}

/// The setup of author `number` at `place`, with `held`, the draft its server holds, and
/// `edits` edits. `None` when a server is missing.
fn setup_of(
    number: usize,
    place: Place,
    held: Arc<ServerDraft>,
    servers: &[Server],
    shared: &Shared,
    ports: &Ports,
    edits: usize,
) -> Option<AuthorSetup> {
    let Place {
        server,
        draft: draft_index,
    } = place;
    let store = DelayedStore::new(
        Arc::clone(&servers.get(server)?.store),
        Arc::clone(&ports.clock),
        Arc::clone(&ports.randomness),
    );
    Some(AuthorSetup {
        number,
        server,
        identity: servers.get(server)?.identity.clone(),
        draft_index,
        shared: number > OWN_DRAFTS,
        draft: Arc::clone(shared.drafts.get(draft_index)?),
        held,
        store,
        template: Arc::clone(&shared.template),
        answers: Arc::clone(shared.answers.get(server)?),
        ports: ports.clone(),
        edits,
    })
}

/// The keys of every draft in the order of its steps, each draft read at once, and the codes
/// of the failures met.
async fn read_drafts(
    store: &Arc<dyn ObjectStore>,
    drafts: &[Arc<Draft>],
) -> (Vec<Vec<String>>, Vec<String>) {
    let mut reads = JoinSet::new();
    for (index, draft) in drafts.iter().enumerate() {
        let store = Arc::clone(store);
        let draft = Arc::clone(draft);
        reads.spawn(async move { (index, stored_keys(&*store, &draft).await) });
    }
    let mut keys = vec![Vec::new(); drafts.len()];
    let mut failures = Vec::new();
    for (index, read) in reads.join_all().await {
        match (read, keys.get_mut(index)) {
            (Ok(read), Some(place)) => *place = read,
            (Err(failure), _) => failures.push(failure.code_text().to_owned()),
            (Ok(_), None) => failures.push(Failure::internal().code_text().to_owned()),
        }
    }
    (keys, failures)
}

/// The keys of the edits of `draft`, from step 1 to its last step (STO-6.2). An absent step
/// holds no key.
///
/// # Errors
///
/// The failure of the store, or a damaged step.
async fn stored_keys(store: &dyn ObjectStore, draft: &Draft) -> Result<Vec<String>, Failure> {
    let held = read_draft(store, draft, &Unchanged).await?;
    let last = held.last().map_or(0, |step| step.number().get());
    let mut keys = Vec::new();
    for number in 1..=last {
        let number = StepNumber::new(number).ok_or_else(Failure::internal)?;
        if let StepRead::Found(step) = read_step(store, &draft.sequence, number).await? {
            keys.extend(key_of(&step));
        }
    }
    Ok(keys)
}
