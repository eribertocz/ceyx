//! The storage steps of `ceyx check` and `ceyx serve`: `storage.folder`, `storage.proof`,
//! `storage.clock` and `storage.layout` (ADM-2.3, ADM-7.13, STO-4.2, STO-4.5, STO-4.10,
//! STO-11.15), on one `tokio` runtime of the current thread.

use std::sync::Arc;
use std::time::Duration;

use ceyx_contracts::error::Failure;
use ceyx_http_client::HttpClient;
use ceyx_storage::store::{FolderUse, NamedStore, ObjectStore, StoreOpening, StoreProof};

use crate::layout_step::{WRITTEN_LAYOUT, print_layout, read_layout};
use crate::lines::{Lines, OutputBroken, Step};
use crate::ports::Ports;

/// How the storage steps ended before their lines of failure: each passed, with the store they
/// opened, or the step that failed and its failure.
type StepsOutcome = Result<ProvedStore, (Step, Failure)>;

/// The store the storage steps opened, every one passed.
pub(crate) struct ProvedStore {
    /// The store.
    pub(crate) store: Arc<dyn ObjectStore>,
    /// What proves the store again while a server runs (STO-4.2).
    pub(crate) proof: Arc<dyn StoreProof>,
    /// The difference of the clocks (STO-4.5); zero on a local folder.
    pub(crate) clock_offset: Duration,
}

/// The storage steps that apply to `named`, in their order (ADM-7.6). A store the
/// configuration cannot name fails at `storage.proof`, the first step of every store.
fn applying(named: &Result<NamedStore, Failure>) -> &'static [Step] {
    match named {
        Ok(NamedStore::Folder(_)) => {
            &[Step::StorageFolder, Step::StorageProof, Step::StorageLayout]
        }
        Ok(NamedStore::ObjectStorage(_)) => {
            &[Step::StorageProof, Step::StorageClock, Step::StorageLayout]
        }
        Err(_) => &[Step::StorageProof, Step::StorageLayout],
    }
}

/// `skip <step>` for each storage step that applies to `named`, after a failed step
/// `secrets`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
pub(crate) fn skip_storage_steps(
    named: &Result<NamedStore, Failure>,
    lines: &mut Lines<'_>,
) -> Result<(), OutputBroken> {
    applying(named)
        .iter()
        .try_for_each(|step| lines.skip(*step))
}

/// Runs the storage steps that apply to `named` with `ports`, a local folder opened for
/// `folder_use`, and gives the store they opened when every one passed. A step that fails
/// prints `FAIL <step> <code>`, each later step that applies `skip <step>`. A store that
/// cannot be named, or a runtime that cannot be built, is a failure of `storage.proof`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written; nothing more is tried.
pub(crate) fn run_storage_steps(
    named: Result<NamedStore, Failure>,
    folder_use: FolderUse,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<Option<ProvedStore>, OutputBroken> {
    let steps = applying(&named);
    let outcome = match named {
        Err(failure) => Err((Step::StorageProof, failure)),
        Ok(named) => match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime.block_on(store_steps(named, folder_use, ports, lines))?,
            Err(_) => Err((Step::StorageProof, Failure::internal())),
        },
    };
    let (failed, failure) = match outcome {
        Ok(store) => return Ok(Some(store)),
        Err(failed) => failed,
    };
    lines.failure(failed, &failure)?;
    for later in steps.iter().skip_while(|step| **step != failed).skip(1) {
        lines.skip(*later)?;
    }
    Ok(None)
}

/// The steps of the store `named`, a local folder opened for `folder_use`, printing
/// `ok <step>` for each that passes, until one fails.
/// The layout is read from the store the proof opened, writing nothing.
/// The client of outbound calls is built for object storage only, as part of `storage.proof`.
///
/// # Errors
///
/// [`OutputBroken`] as soon as a line cannot be written.
async fn store_steps(
    named: NamedStore,
    folder_use: FolderUse,
    ports: &Ports<'_>,
    lines: &mut Lines<'_>,
) -> Result<StepsOutcome, OutputBroken> {
    let http = match &named {
        NamedStore::Folder(_) => None,
        NamedStore::ObjectStorage(_) => match HttpClient::new(Arc::clone(&ports.clock)) {
            Ok(client) => Some(Arc::new(client)),
            Err(failure) => return Ok(Err((Step::StorageProof, failure))),
        },
    };
    let mut opening = StoreOpening::new(
        named,
        Arc::clone(&ports.clock),
        Arc::clone(&ports.randomness),
        http,
    );
    match opening.open_folder(folder_use) {
        None => {}
        Some(Ok(())) => lines.ok(Step::StorageFolder)?,
        Some(Err(failure)) => return Ok(Err((Step::StorageFolder, failure))),
    }
    if let Err(failure) = opening.prove(ports.variable).await {
        return Ok(Err((Step::StorageProof, failure)));
    }
    lines.ok(Step::StorageProof)?;
    let clock_offset = match opening.check_clock().await {
        None => Duration::ZERO,
        Some(Ok(offset)) => {
            lines.ok(Step::StorageClock)?;
            offset
        }
        Some(Err(failure)) => return Ok(Err((Step::StorageClock, failure))),
    };
    let (Some(store), Some(proof)) = (opening.store(), opening.running_proof()) else {
        return Ok(Err((Step::StorageLayout, Failure::internal())));
    };
    match read_layout(&*store).await {
        Ok(held) => print_layout(held, WRITTEN_LAYOUT, lines)?,
        Err(failure) => return Ok(Err((Step::StorageLayout, failure))),
    }
    Ok(Ok(ProvedStore {
        store,
        proof,
        clock_offset,
    }))
}
