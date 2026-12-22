//! A forgotten person (STO-9.4, STO-9.10 item 3): the objects of their sequence, which ends
//! with `forgotten`, are deleted at the next cleaning turn without the wait of STO-9.3, since
//! nothing can name them again; they are in no condemned list (CON-56.1).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EndReason;
use ceyx_storage::removal::{SequenceState, read_sequence};
use ceyx_storage::store::ObjectStore;

use super::kinds::{objects_of, sequences_under};

/// The prefix of the sequences of the people (STO-2.3).
const PEOPLE: &str = "people/";

/// Deletes every object of each person whose sequence ended with `forgotten`, and answers how
/// many objects were deleted.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a step is damaged; the failure of the store.
pub(super) async fn delete_forgotten(store: &dyn ObjectStore) -> Result<usize, Failure> {
    let mut deleted = 0;
    for sequence in sequences_under(store, PEOPLE).await? {
        let forgotten = matches!(
            read_sequence(store, &sequence).await?,
            SequenceState::Gone {
                reason: EndReason::Forgotten,
                ..
            }
        );
        if !forgotten {
            continue;
        }
        for name in objects_of(store, &sequence).await? {
            store.delete(&name).await?;
            deleted += 1;
        }
    }
    Ok(deleted)
}
