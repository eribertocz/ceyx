//! The cleaning turns of a server of the measurement (STO-9.3), at the time of its clock.

use ceyx_clock_and_randomness::{Clock, Randomness, random_bytes};
use ceyx_contracts::error::Failure;
use ceyx_maintenance::cleaning::{Cleaned, CleaningInputs};
use ceyx_maintenance::{MaintenanceSettings, Turns};
use ceyx_storage::session::{SealedSteps, SessionKeys};
use ceyx_storage::store::ObjectStore;

use crate::library::{LEVELS, LibraryServer, NoneCondemned, kept};
use crate::people::configuration;

/// The digits of a key of `keys.sessions` (SGN-4.12).
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// A server that cleans.
pub(crate) struct CleaningServer {
    /// What its turns write with.
    library: LibraryServer,
    /// Its steps of sealed sequences.
    sealed: SealedSteps<'static>,
    /// Its settings, the defaults.
    settings: MaintenanceSettings,
}

impl CleaningServer {
    /// A server on `store` with `clock`, and a key of `keys.sessions` made for it.
    ///
    /// # Errors
    ///
    /// The failure of its start.
    pub(crate) async fn start(
        store: &'static dyn ObjectStore,
        clock: &'static dyn Clock,
        randomness: &'static dyn Randomness,
    ) -> Result<Self, Failure> {
        let library = LibraryServer::start(store, clock, randomness, kept(NoneCondemned)).await?;
        let key: Vec<u8> = random_bytes::<32>(randomness)?
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|digit| DIGITS[usize::from(digit)])
            .collect();
        let sealed = SealedSteps {
            store,
            keys: kept(SessionKeys::from_configured(&[&key])?),
            clock,
            randomness,
            server: library.writer.server.clone(),
        };
        Ok(Self {
            library,
            sealed,
            settings: MaintenanceSettings::read(&configuration()?)?,
        })
    }

    /// One turn of cleaning, when one is due (CON-53.4).
    ///
    /// # Errors
    ///
    /// The failure of the turn.
    pub(crate) async fn turn(&self) -> Result<Cleaned, Failure> {
        let turns = Turns {
            writer: self.library.writer,
            feed: self.library.feed,
            condemned: self.library.condemned,
            settings: self.settings,
        };
        let inputs = CleaningInputs {
            alive: &[],
            sealed: &self.sealed,
            forms: self.library.forms,
            levels: LEVELS,
        };
        turns.clean_once(inputs).await
    }
}
