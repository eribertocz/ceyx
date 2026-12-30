//! The catalogs kept in memory for Delivery (PRF-3.7).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use ceyx_accipiter_client::{Catalog, CatalogIdentity, PermissionScope};
use ceyx_clock_and_randomness::{Clock, MonotonicInstant};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_roles::Person;
use ceyx_text::collation::InterfaceLanguage;

use crate::source::{AskCatalog, CatalogFuture, CatalogOfPerson};

/// The most bytes the catalogs take on a server [Default] (PRF-3.7).
pub const CATALOG_BYTES: usize = 256 << 20;

/// How long a catalog is used before its identity is checked again [Default] (PRF-3.7).
pub const CATALOG_RECHECK: Duration = Duration::from_mins(5);

/// A person in a language of the interface: the labels of a catalog are in one (DSG-9.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Reader {
    /// The person.
    person: Person,
    /// Whether the language is Spanish; it is English otherwise.
    in_spanish: bool,
}

/// What tells a catalog kept from another.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    /// The version of the model and the permissions.
    identity: CatalogIdentity,
    /// Whether its language is Spanish.
    in_spanish: bool,
    /// The only person it is of, when Accipiter gives no fingerprint of their permissions.
    person: Option<Person>,
}

/// A catalog kept.
struct Kept {
    /// The catalog.
    catalog: Arc<Catalog>,
    /// The bytes it takes.
    bytes: usize,
    /// When it was used last, counted in uses.
    used: u64,
}

/// What is known of the catalog of a reader.
struct Known {
    /// The catalog.
    key: Key,
    /// When it was found to be theirs; `None` when that is to be asked again.
    checked: Option<MonotonicInstant>,
}

/// A catalog being asked for: whoever wants it meanwhile waits for the same answer.
#[derive(Default)]
struct Asking {
    /// Held by the one who asks.
    turn: tokio::sync::Mutex<()>,
    /// Whether the permissions changed since the question, so that its answer may be an old one.
    is_old: Mutex<bool>,
}

/// The catalogs kept.
#[derive(Default)]
struct Memory {
    /// Each catalog.
    catalogs: BTreeMap<Key, Kept>,
    /// The catalog of each reader.
    readers: BTreeMap<Reader, Known>,
    /// The catalogs being asked for.
    asking: BTreeMap<Reader, Weak<Asking>>,
    /// How many times a catalog was used.
    uses: u64,
    /// The bytes the catalogs and the readers take.
    bytes: usize,
}

/// The catalogs of the people of a server, each kept once for everyone with the same permissions on
/// the same model, or for one person when Accipiter does not tell their permissions. They take at
/// most the bytes given: the one used least recently is released first, and asked for again. A
/// catalog is asked for once however many want it at a time.
pub struct HeldCatalogs {
    /// Who asks for what is not kept.
    source: Arc<dyn AskCatalog>,
    /// The clock port.
    clock: Arc<dyn Clock>,
    /// The most bytes.
    most: usize,
    /// How long a catalog is used before it is checked again.
    recheck: Duration,
    /// The catalogs.
    memory: Mutex<Memory>,
}

/// Locks `mutex`, whose value stays valid between two statements.
fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The bytes `node` takes.
fn bytes_of(node: &Node) -> usize {
    let below = match node {
        Node::Text(text) => text.len(),
        Node::List(items) => items.iter().map(bytes_of).sum(),
        Node::Object(members) => members
            .iter()
            .map(|(name, value)| size_of::<String>() + name.len() + bytes_of(value))
            .sum(),
        _ => 0,
    };
    size_of::<Node>() + below
}

/// The bytes `catalog` takes.
fn bytes_of_catalog(catalog: &Catalog) -> usize {
    let texts = |texts: [&Option<String>; 3]| -> usize {
        texts.into_iter().flatten().map(String::len).sum()
    };
    let items = catalog.items.iter().map(|item| {
        size_of_val(item)
            + item.reference.len()
            + texts([&item.id, &item.label, &item.unit])
            + bytes_of(&item.as_read)
    });
    size_of::<Catalog>() + items.sum::<usize>() + bytes_of(&catalog.as_read)
}

impl Key {
    /// The bytes it takes.
    fn bytes(&self) -> usize {
        let fingerprint = match &self.identity.permissions {
            PermissionScope::Fingerprint(fingerprint) => fingerprint.len(),
            PermissionScope::PersonOnly => 0,
        };
        let person = self.person.as_ref();
        let person = person.map_or(0, |person| person.issuer.len() + person.subject.len());
        size_of::<Self>() + self.identity.version.len() + fingerprint + person
    }
}

/// The bytes the reader `reader` and what is known of them take.
fn bytes_of_reader(reader: &Reader, known: &Known) -> usize {
    let person = &reader.person;
    size_of::<(Reader, Known)>() + person.issuer.len() + person.subject.len() + known.key.bytes()
}

impl Memory {
    /// The catalog kept for `reader`, and when it was found to be theirs.
    fn kept(&mut self, reader: &Reader) -> Option<(Arc<Catalog>, Option<MonotonicInstant>)> {
        let known = self.readers.get(reader)?;
        let kept = self.catalogs.get_mut(&known.key)?;
        self.uses += 1;
        kept.used = self.uses;
        Some((Arc::clone(&kept.catalog), known.checked))
    }

    /// What asks for the catalog of `reader`, shared by whoever wants it now.
    fn asking(&mut self, reader: &Reader) -> Arc<Asking> {
        if let Some(asking) = self.asking.get(reader).and_then(Weak::upgrade) {
            return asking;
        }
        self.asking.retain(|_, asking| asking.strong_count() > 0);
        let asking = Arc::new(Asking::default());
        self.asking.insert(reader.clone(), Arc::downgrade(&asking));
        asking
    }

    /// Forgets what is known of `reader`, and the catalog that was only theirs.
    fn forget(&mut self, reader: &Reader) {
        let Some(known) = self.readers.remove(reader) else {
            return;
        };
        self.bytes = self.bytes.saturating_sub(bytes_of_reader(reader, &known));
        if known.key.person.is_some() {
            self.release(&known.key);
        }
    }

    /// Releases the catalog `key`, and what is known of its readers.
    fn release(&mut self, key: &Key) {
        if let Some(kept) = self.catalogs.remove(key) {
            self.bytes = self.bytes.saturating_sub(kept.bytes);
        }
        let mut freed = 0;
        self.readers.retain(|reader, known| {
            let stays = known.key != *key;
            if !stays {
                freed += bytes_of_reader(reader, known);
            }
            stays
        });
        self.bytes = self.bytes.saturating_sub(freed);
    }

    /// Keeps `catalog` for `reader`, found to be theirs at `now`, within `most` bytes, and answers
    /// the one to use: that already kept when it is the same.
    fn keep(
        &mut self,
        reader: &Reader,
        catalog: Arc<Catalog>,
        (now, most): (MonotonicInstant, usize),
    ) -> Arc<Catalog> {
        let is_of_one = catalog.identity.permissions == PermissionScope::PersonOnly;
        let key = Key {
            identity: catalog.identity.clone(),
            in_spanish: reader.in_spanish,
            person: is_of_one.then(|| reader.person.clone()),
        };
        if self
            .readers
            .get(reader)
            .is_none_or(|known| known.key != key)
        {
            self.forget(reader);
        }
        self.uses += 1;
        let used = self.uses;
        let mut added = 0;
        let kept = self.catalogs.entry(key.clone()).or_insert_with(|| {
            let bytes = key.bytes() + bytes_of_catalog(&catalog);
            added = bytes;
            Kept {
                catalog,
                bytes,
                used,
            }
        });
        kept.used = used;
        let catalog = Arc::clone(&kept.catalog);
        let known = Known {
            key,
            checked: Some(now),
        };
        added += bytes_of_reader(reader, &known);
        if let Some(before) = self.readers.insert(reader.clone(), known) {
            self.bytes = self.bytes.saturating_sub(bytes_of_reader(reader, &before));
        }
        self.bytes += added;
        self.shrink(most);
        catalog
    }

    /// Releases catalogs, the one used least recently first, until they take at most `most` bytes.
    fn shrink(&mut self, most: usize) {
        while self.bytes > most {
            let oldest = self.catalogs.iter().min_by_key(|(_, kept)| kept.used);
            let Some(oldest) = oldest.map(|(key, _)| key.clone()) else {
                return;
            };
            self.release(&oldest);
        }
    }
}

impl HeldCatalogs {
    /// The catalogs `source` gives, in at most `most` bytes, each checked again after `recheck`.
    #[must_use]
    pub fn new(
        source: Arc<dyn AskCatalog>,
        clock: Arc<dyn Clock>,
        most: usize,
        recheck: Duration,
    ) -> Self {
        Self {
            source,
            clock,
            most,
            recheck,
            memory: Mutex::new(Memory::default()),
        }
    }

    /// The bytes the catalogs take.
    #[must_use]
    pub fn bytes(&self) -> usize {
        lock(&self.memory).bytes
    }

    /// The catalog kept for `reader`, when it was checked within the time.
    fn checked(&self, reader: &Reader) -> Option<Arc<Catalog>> {
        let (catalog, checked) = lock(&self.memory).kept(reader)?;
        let age = self.clock.monotonic().duration_since(checked?)?;
        (age < self.recheck).then_some(catalog)
    }

    /// The catalog of `reader`: that kept, or what the source answers.
    async fn read(
        &self,
        reader: &Reader,
        language: InterfaceLanguage,
    ) -> Result<Option<Arc<Catalog>>, Failure> {
        if let Some(catalog) = self.checked(reader) {
            return Ok(Some(catalog));
        }
        let asking = lock(&self.memory).asking(reader);
        let _turn = asking.turn.lock().await;
        loop {
            if let Some(catalog) = self.checked(reader) {
                return Ok(Some(catalog));
            }
            *lock(&asking.is_old) = false;
            let held = lock(&self.memory).kept(reader).map(|(catalog, _)| catalog);
            let answer = self.source.ask(&reader.person, language, held).await?;
            let now = self.clock.monotonic();
            let mut memory = lock(&self.memory);
            if *lock(&asking.is_old) {
                continue;
            }
            return Ok(if let Some(catalog) = answer {
                Some(memory.keep(reader, catalog, (now, self.most)))
            } else {
                memory.forget(reader);
                None
            });
        }
    }
}

impl CatalogOfPerson for HeldCatalogs {
    fn catalog<'a>(&'a self, person: &'a Person, language: InterfaceLanguage) -> CatalogFuture<'a> {
        Box::pin(async move {
            let reader = Reader {
                person: person.clone(),
                in_spanish: language == InterfaceLanguage::Spanish,
            };
            self.read(&reader, language).await
        })
    }

    fn changed(&self, person: &Person) {
        let mut memory = lock(&self.memory);
        for in_spanish in [false, true] {
            let reader = Reader {
                person: person.clone(),
                in_spanish,
            };
            if let Some(known) = memory.readers.get_mut(&reader) {
                known.checked = None;
            }
            if let Some(asking) = memory.asking.get(&reader).and_then(Weak::upgrade) {
                *lock(&asking.is_old) = true;
            }
        }
    }
}
