//! A small installation in memory for the tests of the night: three servers that show one
//! library at once, answer as the real ones do, and are killed and cut. A defect may be planted
//! in it (PRF-9, test case 4).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, WallTime};

use crate::breakage::{Kind, SERVERS};
use crate::installation::session::Session;
use crate::ledger::{Item, ItemKind, Shape};
use crate::world::{Act, Answering, Outcome, World};

/// How long an act takes, and how long a planted server takes to store what it answered.
const TAKES: Duration = Duration::from_millis(50);

/// The defects planted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Planted {
    /// None: the installation is right.
    Nothing,
    /// A server answers "done", and stores the step a moment later (test case 4).
    DoneBeforeStored,
    /// A server shows everything to everybody (PRI-8).
    ShowsEverything,
    /// Two acts on one state are both done (STO-3.3).
    NoConflict,
    /// A session signed out is still honored.
    HonorsEnded,
    /// The records of the acts are not kept.
    NoRecords,
    /// Every change finds a stored object that is damaged.
    Damaged,
    /// One server is never ready again once it was killed.
    NeverReady,
}

/// What the store holds.
#[derive(Default)]
struct Stored {
    /// The items.
    items: BTreeMap<String, Item>,
    /// The groups of each folder.
    shares: BTreeMap<String, Vec<String>>,
    /// The requests done.
    records: BTreeSet<String>,
    /// The sessions alive, each with its groups.
    sessions: BTreeMap<String, Vec<String>>,
    /// What is numbered: items, states, requests and sessions.
    numbers: u64,
    /// How often each server was killed.
    kills: [u64; SERVERS],
    /// The servers killed now.
    down: [bool; SERVERS],
    /// What the store is broken by.
    broken: Vec<Kind>,
}

/// The installation.
pub(super) struct Small {
    /// The clock.
    clock: Arc<dyn Clock>,
    /// The defect.
    planted: Planted,
    /// What the store holds.
    stored: Arc<Mutex<Stored>>,
}

impl Stored {
    /// The next number, written.
    fn number(&mut self, what: &str) -> String {
        self.numbers += 1;
        format!("{what}{}", self.numbers)
    }

    /// Whether `server` cannot serve now.
    fn is_broken(&self, server: usize) -> bool {
        let is_cut = self.broken.iter().any(|kind| match kind {
            Kind::Cut(reach) | Kind::Errors(reach, _) => reach.holds(server),
            _ => false,
        });
        self.down[server] || is_cut
    }

    /// Whether the person of `groups` may see `item`.
    fn is_seen(&self, item: &Item, groups: &[String]) -> bool {
        let folder = item.shape.place.as_ref().unwrap_or(&item.id);
        let shared = self.shares.get(folder);
        groups.contains(&"admins".to_owned())
            || shared.is_some_and(|teams| teams.iter().any(|team| groups.contains(team)))
    }

    /// The item after `act`, or the code that refuses it.
    fn acted(&mut self, act: &Act, planted: Planted) -> Result<Item, &'static str> {
        let identity = self.number("state-");
        match act {
            Act::Create { kind, name, place } => {
                let shape = Shape {
                    kind: *kind,
                    name: name.clone(),
                    place: place.clone(),
                    tags: Vec::new(),
                    in_trash: false,
                };
                if self.items.values().any(|item| item.shape == shape) {
                    return Err("CYX_LIB_NAME_TAKEN");
                }
                let start = if *kind == ItemKind::Folder {
                    "f_"
                } else {
                    "e_"
                };
                let id = self.number(start);
                Ok(Item {
                    id,
                    identity,
                    shape,
                })
            }
            Act::Change { item, change } => {
                let last = self.items.get(&item.id).ok_or("CYX_LIB_NOT_FOUND")?;
                if last.identity != item.identity && planted != Planted::NoConflict {
                    return Err("CYX_LIB_STATE_CHANGED");
                }
                Ok(Item {
                    identity,
                    shape: change.of(&item.shape),
                    ..item.clone()
                })
            }
            Act::Share { folder, teams } => {
                self.shares.insert(folder.id.clone(), teams.clone());
                Ok(Item {
                    identity,
                    ..folder.clone()
                })
            }
        }
    }
}

impl Small {
    /// The installation on `clock` with the defect `planted`.
    pub(super) fn new(clock: Arc<dyn Clock>, planted: Planted) -> Self {
        Self {
            clock,
            planted,
            stored: Arc::default(),
        }
    }

    /// What the store holds, locked.
    fn stored(&self) -> MutexGuard<'_, Stored> {
        self.stored.lock().unwrap()
    }

    /// Stores `item` on the way out of a planted server: later than its answer, and never when
    /// the server is killed meanwhile.
    fn store_later(&self, server: usize, item: Item) {
        let (clock, stored) = (Arc::clone(&self.clock), Arc::clone(&self.stored));
        let kills = self.stored().kills[server];
        tokio::spawn(async move {
            clock.sleep(TAKES).await;
            let mut stored = stored.lock().unwrap();
            if stored.kills[server] == kills {
                stored.items.insert(item.id.clone(), item);
            }
        });
    }
}

impl World for Small {
    fn break_down(&self, kind: Kind) {
        let mut stored = self.stored();
        if let Kind::Kill(server) = kind {
            stored.down[server] = true;
            stored.kills[server] += 1;
        }
        stored.broken.push(kind);
    }

    fn mend(&self, kind: Kind) {
        let mut stored = self.stored();
        if let Kind::Kill(server) = kind {
            stored.down[server] = self.planted == Planted::NeverReady;
        }
        let place = stored.broken.iter().position(|found| *found == kind);
        stored.broken.remove(place.unwrap());
    }

    fn is_ready(&self, server: usize) -> Answering<'_, bool> {
        Box::pin(async move { !self.stored().is_broken(server) })
    }

    fn sign_in<'a>(
        &'a self,
        server: usize,
        _: &'a str,
        groups: &'a [&'a str],
    ) -> Answering<'a, Option<Session>> {
        Box::pin(async move {
            let mut stored = self.stored();
            if stored.is_broken(server) {
                return None;
            }
            let cookie = stored.number("session-");
            let groups = groups.iter().map(|&group| group.to_owned()).collect();
            stored.sessions.insert(cookie.clone(), groups);
            Some(Session::new(cookie))
        })
    }

    fn sign_out<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, bool> {
        Box::pin(async move {
            let mut stored = self.stored();
            if stored.is_broken(server) {
                return false;
            }
            if self.planted != Planted::HonorsEnded {
                stored.sessions.remove(session.cookie());
            }
            true
        })
    }

    fn honors<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, Option<bool>> {
        Box::pin(async move {
            let stored = self.stored();
            (!stored.is_broken(server)).then(|| stored.sessions.contains_key(session.cookie()))
        })
    }

    fn act<'a>(&'a self, server: usize, _: &'a Session, act: &'a Act) -> Answering<'a, Outcome> {
        Box::pin(async move {
            if self.stored().is_broken(server) {
                return Outcome::Refused("no connection".to_owned());
            }
            self.clock.sleep(TAKES).await;
            let mut stored = self.stored();
            if stored.is_broken(server) {
                return Outcome::Unknown("no answer".to_owned());
            }
            if self.planted == Planted::Damaged && matches!(act, Act::Change { .. }) {
                return Outcome::Unknown("CYX_STO_CORRUPT".to_owned());
            }
            let item = match stored.acted(act, self.planted) {
                Ok(item) => item,
                Err(code) => return Outcome::Refused(code.to_owned()),
            };
            let request = stored.number("request-");
            if self.planted != Planted::NoRecords {
                stored.records.insert(request.clone());
            }
            // A "create" of the store whose answer is lost took effect.
            let is_heard = !stored
                .broken
                .iter()
                .any(|kind| matches!(kind, Kind::LostAnswers(reach, _) if reach.holds(server)));
            if self.planted == Planted::DoneBeforeStored {
                drop(stored);
                self.store_later(server, item.clone());
            } else {
                stored.items.insert(item.id.clone(), item.clone());
            }
            if is_heard {
                Outcome::Done(item, request)
            } else {
                Outcome::Unknown("CYX_STO_UNAVAILABLE".to_owned())
            }
        })
    }

    fn library<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
    ) -> Answering<'a, Result<Vec<Item>, String>> {
        Box::pin(async move {
            let stored = self.stored();
            if stored.is_broken(server) {
                return Err("CYX_STO_INDEX_BEHIND".to_owned());
            }
            let groups = stored.sessions.get(session.cookie()).cloned();
            let groups = groups.ok_or("CYX_SIGN_REQUIRED")?;
            Ok(stored
                .items
                .values()
                .filter(|item| {
                    self.planted == Planted::ShowsEverything || stored.is_seen(item, &groups)
                })
                .cloned()
                .collect())
        })
    }

    fn recorded<'a>(
        &'a self,
        _: usize,
        _: &'a Session,
        _: WallTime,
    ) -> Answering<'a, Result<BTreeSet<String>, String>> {
        Box::pin(async move { Ok(self.stored().records.clone()) })
    }

    fn verify(&self) -> Answering<'_, Vec<String>> {
        Box::pin(async { Vec::new() })
    }
}
