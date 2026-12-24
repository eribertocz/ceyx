//! The people of a night, who go on working while everything breaks: authors who change the
//! library, alone and two at once on one item; an administrator who gives a folder and takes it
//! back; a reader who must never see what was not shared (PRI-8); and a visitor who signs in and
//! out. Each draws what they do from dice of their own (PRF-9.2).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::breakage::SERVERS;
use crate::dice::Dice;
use crate::installation::configuration::{ADMINISTRATORS, AUTHORS, READERS};
use crate::installation::session::Session;
use crate::ledger::{Item, ItemKind};
use crate::shared::{Company, FAILS_CLOSED, SessionState, Shared};
use crate::world::{Act, Change, Outcome};

/// The authors of a night.
pub(crate) const AUTHORS_AT_WORK: usize = 4;

/// The group of the reader.
pub(crate) const READER_TEAM: &str = "team-readers";

/// The most items of an author: past it they change what they have.
const MOST_ITEMS: usize = 40;

/// The pause between two things a person does, in milliseconds.
const PAUSE: (u64, u64) = (300, 2_500);

/// The group of the author `number`, which manages their two folders.
pub(crate) fn team(number: usize) -> String {
    format!("team-{number}")
}

/// A server drawn from `dice`: a person reaches any of them.
pub(crate) fn any_server(dice: &Dice) -> usize {
    let servers = u64::try_from(SERVERS).unwrap_or(1);
    usize::try_from(dice.below(servers)).unwrap_or_default()
}

/// Signs `subject` of `groups` in on `server` and notes the session.
pub(crate) async fn sign_in(
    shared: &Shared,
    server: usize,
    subject: &str,
    groups: &[&str],
) -> Option<Session> {
    let session = shared.world.sign_in(server, subject, groups).await?;
    shared.signed_in(subject.to_owned(), session.clone());
    Some(session)
}

/// The administrator, signed in on the first server.
pub(crate) async fn administrator(shared: &Shared) -> Option<Session> {
    sign_in(shared, 0, "administrator", &[ADMINISTRATORS]).await
}

/// An author.
pub(crate) struct Author {
    /// Their number.
    number: usize,
    /// Their session.
    session: Session,
    /// Their folders: everything they make is in one of them.
    homes: [String; 2],
    /// What they draw from.
    dice: Dice,
    /// How many names they gave.
    names: AtomicU64,
}

impl Author {
    /// The author `number`, whose folders are `homes`, signed in; `None` when they cannot be.
    pub(crate) async fn arrive(
        shared: &Shared,
        number: usize,
        homes: [String; 2],
        dice: Dice,
    ) -> Option<Self> {
        let team = team(number);
        let subject = format!("author-{number}");
        let groups = [AUTHORS, team.as_str()];
        let session = sign_in(shared, number % SERVERS, &subject, &groups).await?;
        Some(Self {
            number,
            session,
            homes,
            dice,
            names: AtomicU64::new(0),
        })
    }

    /// A name nobody else gives.
    fn name(&self) -> String {
        let given = self.names.fetch_add(1, Ordering::Relaxed);
        format!("Work {given} of author {}", self.number)
    }

    /// One of their folders.
    fn home(&self) -> String {
        self.dice.one(&self.homes).cloned().unwrap_or_default()
    }

    /// The creation of an item.
    fn creation(&self) -> Act {
        Act::Create {
            kind: if self.dice.happens(30) {
                ItemKind::Folder
            } else {
                ItemKind::Entry
            },
            name: self.name(),
            place: Some(self.home()),
        }
    }

    /// A change of `item` that changes it.
    fn change(&self, item: &Item) -> Change {
        if item.shape.in_trash {
            return Change::Recover;
        }
        match self.dice.below(10) {
            0..=3 => Change::Rename(self.name()),
            4 | 5 if item.shape.kind == ItemKind::Entry => Change::SetTags(vec![self.name()]),
            4..=7 => {
                let other = self
                    .homes
                    .iter()
                    .find(|home| Some(*home) != item.shape.place.as_ref());
                Change::Move(other.cloned().unwrap_or_default())
            }
            _ => Change::Delete,
        }
    }

    /// Their items no act left in doubt.
    fn items(&self, shared: &Shared) -> Vec<Item> {
        shared.ledger(|ledger| {
            ledger
                .settled()
                .filter(|item| {
                    let place = item.shape.place.as_ref();
                    place.is_some_and(|place| self.homes.contains(place))
                })
                .cloned()
                .collect()
        })
    }

    /// One act; or two at once on two servers, on one item or for one name, of which at most one
    /// may be done (STO-3.3, STO-3.12).
    async fn work(&self, shared: &Shared) {
        let items = self.items(shared);
        let is_full = items.len() >= MOST_ITEMS;
        let chosen = self.dice.one(&items);
        let creates = !is_full && self.dice.happens(25);
        let act = match chosen {
            Some(item) if !creates => Act::Change {
                item: item.clone(),
                change: self.change(item),
            },
            _ => self.creation(),
        };
        let server = any_server(&self.dice);
        // Two imports of one name are both done: the second takes another name (CON-16.14).
        let is_import = matches!(&act, Act::Create { kind, .. } if *kind == ItemKind::Entry);
        if is_import || self.dice.happens(80) {
            shared.act(server, &self.session, &act).await;
            return;
        }
        let other = match &act {
            Act::Change { item, .. } => Act::Change {
                item: item.clone(),
                change: self.change(item),
            },
            _ => act.clone(),
        };
        self.race(shared, server, (&act, &other)).await;
    }

    /// Asks both of `acts` at once, on `server` and on the next.
    async fn race(&self, shared: &Shared, server: usize, (one, other): (&Act, &Act)) {
        let next = (server + 1) % SERVERS;
        let ended = tokio::join!(
            shared.world.act(server, &self.session, one),
            shared.world.act(next, &self.session, other),
        );
        let is_done = |outcome: &Outcome| matches!(outcome, Outcome::Done(..));
        match ended {
            (first, second) if is_done(&first) && is_done(&second) => {
                shared.wrong(format!("both done, on one state: {one:?} and {other:?}"));
            }
            // The act answered "done" is noted last: it settles the other.
            (first, second) if is_done(&first) => {
                shared.note(other, second, Company::Raced);
                shared.note(one, first, Company::Raced);
            }
            (first, second) => {
                shared.note(one, first, Company::Raced);
                shared.note(other, second, Company::Raced);
            }
        }
    }

    /// Works until the night is over.
    pub(crate) async fn live(self, shared: Arc<Shared>) {
        while !shared.is_over() {
            shared.clock.sleep(self.dice.time(PAUSE.0, PAUSE.1)).await;
            let _open = shared.gate.read().await;
            self.work(&shared).await;
        }
    }
}

/// What the reader may see: the folder the administrator gives and takes back, and the one never
/// shared with them.
pub(crate) struct Secrets {
    /// The administrator.
    pub(crate) administrator: Session,
    /// The reader.
    pub(crate) reader: Session,
    /// The folder given and taken back.
    pub(crate) shown: String,
    /// The folder never shared.
    pub(crate) hidden: String,
    /// What they draw from.
    pub(crate) dice: Dice,
}

impl Secrets {
    /// Gives the folder or takes it back, then looks at what the reader sees, until the night is
    /// over. What the reader sees is judged only while it is known whether the folder is theirs
    /// (STO-5.10).
    pub(crate) async fn live(self, shared: Arc<Shared>) {
        let mut taken_back = Some(shared.clock.monotonic());
        while !shared.is_over() {
            shared.clock.sleep(self.dice.time(PAUSE.0, PAUSE.1)).await;
            let _open = shared.gate.read().await;
            if self.dice.happens(15) {
                taken_back = self.share(&shared, taken_back.is_some()).await;
                continue;
            }
            let is_refused = taken_back.is_some_and(|at| shared.since(at) > FAILS_CLOSED);
            self.look(&shared, is_refused).await;
        }
    }

    /// Gives the folder to the reader when `gives`, else takes it back; answers when it was
    /// taken back, or `None` when the reader may see it.
    async fn share(
        &self,
        shared: &Shared,
        gives: bool,
    ) -> Option<ceyx_clock_and_randomness::MonotonicInstant> {
        let folder =
            shared.ledger(|ledger| ledger.settled().find(|item| item.id == self.shown).cloned())?;
        let teams = if gives {
            vec![READER_TEAM.to_owned()]
        } else {
            Vec::new()
        };
        let act = Act::Share { folder, teams };
        let server = any_server(&self.dice);
        let done = shared.act(server, &self.administrator, &act).await;
        (done.is_some() && !gives).then(|| shared.clock.monotonic())
    }

    /// Looks at the library as the reader does. `is_refused` says the folder was taken back long
    /// enough ago that no server may show it.
    async fn look(&self, shared: &Shared, is_refused: bool) {
        let server = any_server(&self.dice);
        let Ok(seen) = shared.world.library(server, &self.reader).await else {
            return;
        };
        for item in seen {
            let is_in =
                |folder: &String| item.id == *folder || item.shape.place.as_ref() == Some(folder);
            if is_in(&self.hidden) || (is_refused && is_in(&self.shown)) {
                shared.wrong(format!("server {server} showed the reader {item:?}"));
            }
        }
    }
}

/// The reader, signed in.
pub(crate) async fn reader(shared: &Shared) -> Option<Session> {
    sign_in(shared, 1, "reader", &[READERS, READER_TEAM]).await
}

/// Signs a visitor in on any server and out on any other, again and again, until the night is
/// over.
pub(crate) async fn visit(shared: Arc<Shared>, dice: Dice) {
    let mut visits = 0_u64;
    while !shared.is_over() {
        shared.clock.sleep(dice.time(PAUSE.0, 4 * PAUSE.1)).await;
        let _open = shared.gate.read().await;
        let alive = shared
            .sessions()
            .into_iter()
            .find(|(name, _, state)| name.starts_with("visitor") && *state == SessionState::Alive);
        let server = any_server(&dice);
        if let Some((_, session, _)) = alive
            && dice.happens(50)
        {
            let state = if shared.world.sign_out(server, &session).await {
                SessionState::Ended(shared.clock.monotonic())
            } else {
                SessionState::InDoubt
            };
            shared.session_is(&session, state);
        } else {
            visits += 1;
            sign_in(&shared, server, &format!("visitor-{visits}"), &[READERS]).await;
        }
    }
}
