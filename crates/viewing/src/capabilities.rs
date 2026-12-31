//! What Accipiter allows each person, kept in memory (ADM-4.1, CON-12.10).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ceyx_accipiter_client::{Accipiter, CallFailure, Caller, PersonCapabilities};
use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_roles::Person;

/// How long the capabilities of a person are used before they are asked for again [Default]
/// (ADM-4.1).
pub const CAPABILITIES_REFRESH: Duration = Duration::from_mins(5);

/// The capabilities of a person, and when they were read.
struct Kept {
    /// The capabilities.
    capabilities: Arc<PersonCapabilities>,
    /// When.
    read_at: MonotonicInstant,
}

/// What is kept.
#[derive(Default)]
struct Memory {
    /// The capabilities of each person.
    people: BTreeMap<Person, Kept>,
    /// The version of Accipiter that the last ones state.
    version: Option<String>,
}

/// The capabilities of Accipiter of the people of a server, each asked for with their own token.
pub struct HeldCapabilities {
    /// Who is asked.
    accipiter: Arc<dyn Accipiter>,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// What is kept.
    memory: Mutex<Memory>,
}

impl HeldCapabilities {
    /// The capabilities `accipiter` gives, on `clock`; none yet.
    #[must_use]
    pub fn new(accipiter: Arc<dyn Accipiter>, clock: Arc<dyn Clock>) -> Self {
        Self {
            accipiter,
            clock,
            memory: Mutex::default(),
        }
    }

    /// What is kept, whose value stays valid between two statements.
    fn memory(&self) -> MutexGuard<'_, Memory> {
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The capabilities of `person`, whose token is that of `caller`: those kept for less than 5
    /// minutes, or what Accipiter answers.
    ///
    /// # Errors
    ///
    /// The failure of the call.
    pub async fn of(
        &self,
        person: &Person,
        caller: &Caller,
    ) -> Result<Arc<PersonCapabilities>, CallFailure> {
        let is_recent = |kept: &Kept| {
            let age = self.clock.monotonic().duration_since(kept.read_at);
            age.is_some_and(|age| age < CAPABILITIES_REFRESH)
        };
        let kept = self
            .memory()
            .people
            .get(person)
            .filter(|kept| is_recent(kept))
            .map(|kept| Arc::clone(&kept.capabilities));
        if let Some(capabilities) = kept {
            return Ok(capabilities);
        }
        let capabilities = Arc::new(self.accipiter.capabilities(caller).await.outcome?);
        let mut memory = self.memory();
        memory.people.retain(|_, kept| is_recent(kept));
        memory.version = Some(capabilities.version.clone());
        let kept = Kept {
            capabilities: Arc::clone(&capabilities),
            read_at: self.clock.monotonic(),
        };
        memory.people.insert(person.clone(), kept);
        Ok(capabilities)
    }

    /// Notes the version that `capabilities`, read by another, state.
    pub fn stated(&self, capabilities: &PersonCapabilities) {
        self.memory().version = Some(capabilities.version.clone());
    }

    /// The version of Accipiter that the last capabilities read state, `None` before the first
    /// (CON-67.5).
    #[must_use]
    pub fn stated_version(&self) -> Option<String> {
        self.memory().version.clone()
    }

    /// The role or the permissions of `person` changed: they are asked for again (CON-12.10).
    pub fn changed(&self, person: &Person) {
        self.memory().people.remove(person);
    }
}
