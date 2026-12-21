//! The condemned names of content every server keeps in its index (STO-9.5, CON-54.3): those of
//! the list the last `condemn` step of `work/cleaning` names (CON-56), read when the server
//! starts and again after a notice of a step of `work/cleaning` (STO-5.11). A writer never names
//! condemned content in a new step: it writes the same bytes under the next generation
//! ([`CondemnedNames`] is the [`CondemnedContent`] of the server, STO-9.6).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{PoisonError, RwLock};

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{Uuid, read_condemned};
use ceyx_storage::feed::{FeedRecord, Notice};
use ceyx_storage::removal::CondemnedContent;
use ceyx_storage::sequence::{ContentName, StepPlace, read_content};
use ceyx_storage::store::{ObjectStore, ReadOutcome};
use ceyx_storage::work::{Work, WorkStep, read_work};
use ceyx_text::normalization::is_nfc;

use crate::follow::FeedSink;

/// The most bytes of a list: 32 MB (CON-56.3).
const MOST_LIST_BYTES: u64 = 32_000_000;

/// The greatest depth of a list (CON-56.3).
const DEEPEST_LIST: u32 = 2;

/// The prefix of the object of a content (STO-2.3).
const CONTENT_PREFIX: &str = "content/";

/// The condemned names of content this server holds, and whether a step of `work/cleaning`
/// was noticed since they were read.
#[derive(Debug, Default)]
pub struct CondemnedNames {
    /// The names, as their digest and generation.
    names: RwLock<BTreeSet<([u8; 32], u32)>>,
    /// Whether a notice of a step of `work/cleaning` came since the last read.
    noticed: AtomicBool,
}

impl CondemnedNames {
    /// No name condemned, before the first read.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the names again from the list the last step of `work/cleaning` names: the list of
    /// its `condemn` step, which a `delete` step names too; none before the first step.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a step or the list is damaged; the failure of the store. The
    /// names held stay held.
    pub async fn read(&self, store: &dyn ObjectStore) -> Result<(), Failure> {
        self.noticed.store(false, Ordering::SeqCst);
        let held = read_work(store, Work::Cleaning).await?;
        let names = match held.state() {
            Some((_, WorkStep::Cleaning { condemned, .. })) => list_of(store, condemned).await?,
            _ => BTreeSet::new(),
        };
        *self.names.write().unwrap_or_else(PoisonError::into_inner) = names;
        Ok(())
    }

    /// Reads the names again when a step of `work/cleaning` was noticed since the last read.
    ///
    /// # Errors
    ///
    /// As [`CondemnedNames::read`].
    pub async fn read_if_noticed(&self, store: &dyn ObjectStore) -> Result<(), Failure> {
        if self.noticed.load(Ordering::SeqCst) {
            self.read(store).await
        } else {
            Ok(())
        }
    }

    /// How many names are held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.names
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Whether no name is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl CondemnedContent for CondemnedNames {
    fn is_condemned(&self, name: &ContentName) -> Result<bool, Failure> {
        let held = self.names.read().unwrap_or_else(PoisonError::into_inner);
        Ok(held.contains(&(name.digest(), name.generation())))
    }
}

impl FeedSink for CondemnedNames {
    fn record(&self, _: &Uuid, _: &StepPlace, records: &[FeedRecord]) {
        let cleaning = Work::Cleaning.sequence().ok();
        let noticed = records.iter().any(|record| {
            matches!(record, FeedRecord::Notice(Notice::WorkStep { sequence, .. })
                if Some(sequence) == cleaning.as_ref())
        });
        if noticed {
            self.noticed.store(true, Ordering::SeqCst);
        }
    }

    fn settled(&self, _: &StepPlace) {}
}

/// The content names of the list `list`: each name of an object of content it holds.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the list is absent or not a `ceyx.condemned`; the failure of the
/// store.
async fn list_of(
    store: &dyn ObjectStore,
    list: &ContentName,
) -> Result<BTreeSet<([u8; 32], u32)>, Failure> {
    let corrupt = || Failure::new(ErrorCode::STO_CORRUPT);
    let ReadOutcome::Found(bytes) = read_content(store, list, MOST_LIST_BYTES).await? else {
        return Err(corrupt());
    };
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_LIST_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST_LIST).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    let read = read_document(&bytes, ContractName::Condemned, &versions, limits, &is_nfc)
        .map_err(|_| corrupt())?;
    let document = read_condemned(&read).map_err(|_| corrupt())?;
    Ok(document
        .names
        .iter()
        .filter_map(|name| content_of(name))
        .collect())
}

/// The digest and the generation of the object of content `name`, `content/<64 digits>/<n>`.
fn content_of(name: &str) -> Option<([u8; 32], u32)> {
    let (digits, generation) = name.strip_prefix(CONTENT_PREFIX)?.split_once('/')?;
    if digits.len() != 64 {
        return None;
    }
    let mut digest = [0_u8; 32];
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some((digest, generation.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
    use ceyx_contracts::generated::Uuid;
    use ceyx_storage::feed::{FeedRecord, Notice};
    use ceyx_storage::removal::{CondemnedContent, save_content};
    use ceyx_storage::sequence::{ContentName, SequenceName, StepNumber, StepPlace, StepWriter};
    use ceyx_storage::work::{CleaningPhase, Work, WorkStep, read_work, take_work};

    use super::CondemnedNames;
    use crate::follow::FeedSink;
    use crate::library::tests::MemoryStore;

    /// The content of digest `byte`, generation `generation`.
    fn content(byte: u8, generation: u32) -> ContentName {
        ContentName::new([byte; 32], generation).unwrap()
    }

    /// The object name of `name`.
    fn object(name: &ContentName) -> String {
        name.object_name().unwrap().as_str().to_owned()
    }

    /// Writes a list condemning two contents and the `condemn` step that names it.
    async fn condemn(
        writer: &StepWriter<'_>,
        names: &CondemnedNames,
    ) -> ceyx_storage::sequence::Step {
        let store = writer.store;
        let list = format!(
            "{{\"contract\":\"ceyx.condemned\",\"contract_version\":\"1.0.0\",\"names\":[\"{}\",\"{}\"]}}",
            object(&content(1, 0)),
            object(&content(2, 3))
        );
        let written = save_content(store, list.into_bytes(), names).await.unwrap();
        let held = read_work(store, Work::Cleaning).await.unwrap();
        let step = WorkStep::Cleaning {
            phase: CleaningPhase::Condemn,
            condemned: written,
        };
        take_work(writer, &held, &step).await.unwrap().unwrap()
    }

    #[tokio::test]
    async fn sto_9_5_sto_9_6_every_server_holds_the_names_the_last_condemn_step_lists() {
        let store = MemoryStore::default();
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_797_584_400_000_000_000));
        let randomness = ScriptedRandomness::new(
            (0..4_096_u32)
                .map(|index| u8::try_from(index % 251).unwrap())
                .collect(),
        );
        let writer = StepWriter {
            store: &store,
            clock: &clock,
            randomness: &randomness,
            server: Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        };
        let names = CondemnedNames::new();
        names.read(&store).await.unwrap();
        assert!(names.is_empty());
        let taken = condemn(&writer, &names).await;
        let place = StepPlace {
            sequence: SequenceName::new("feeds/01938f2a-0000-7000-8000-000000000002").unwrap(),
            number: StepNumber::FIRST,
        };
        let notice = FeedRecord::Notice(Notice::WorkStep {
            sequence: taken.sequence().clone(),
            number: taken.number(),
        });
        names.record(
            &Uuid::parse("01938f2a-0000-7000-8000-000000000002").unwrap(),
            &place,
            &[notice],
        );
        names.read_if_noticed(&store).await.unwrap();
        assert_eq!(names.len(), 2);
        assert!(names.is_condemned(&content(1, 0)).unwrap());
        assert!(names.is_condemned(&content(2, 3)).unwrap());
        assert!(!names.is_condemned(&content(1, 1)).unwrap());
        let saved = save_content(&store, b"bytes".to_vec(), &names)
            .await
            .unwrap();
        assert!(!names.is_condemned(&saved).unwrap());
    }
}
