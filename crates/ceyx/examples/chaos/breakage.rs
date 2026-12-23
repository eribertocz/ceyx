//! What the program breaks (PRF-9.1), and the order it breaks it in, drawn from the seed
//! (PRF-9.2).

use std::fmt;
use std::time::Duration;

use crate::dice::Dice;

/// The servers of the installation (PRF-9.1).
pub(crate) const SERVERS: usize = 3;

/// The most the clock of a server is moved, in milliseconds (PRF-9.1).
const MOST_CLOCK: u64 = 10_000;

/// How many breakages in a hundred are long.
const LONG_IN_HUNDRED: u64 = 30;

/// A short breakage, in milliseconds: under the 10 seconds a server may go without following the
/// feeds before it no longer answers for its index (STO-5.10).
const SHORT: (u64, u64) = (500, 9_000);

/// A long breakage, in milliseconds: past the 90 seconds after which the others close the feed
/// of a server that gave no sign of life (STO-5.9).
const LONG: (u64, u64) = (11_000, 100_000);

/// The draw of the dice the breakages use.
const STREAM: u64 = 0;

/// Whom a breakage of the store reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// One server.
    One(usize),
    /// All of them: the store itself is broken.
    All,
}

impl Reach {
    /// Whether it reaches `server`.
    pub(crate) fn holds(self, server: usize) -> bool {
        match self {
            Self::One(one) => one == server,
            Self::All => true,
        }
    }
}

impl fmt::Display for Reach {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One(server) => write!(formatter, "server {server}"),
            Self::All => formatter.write_str("every server"),
        }
    }
}

/// What is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A server is killed without a warning, and started again at the end.
    Kill(usize),
    /// The store cannot be reached.
    Cut(Reach),
    /// Every answer of the store comes this much later.
    Slow(Reach, Duration),
    /// This many requests in a hundred are answered 5xx, and never done.
    Errors(Reach, u64),
    /// This many "create" in a hundred are done, and their answer is lost.
    LostAnswers(Reach, u64),
    /// The clock of a server is moved this many milliseconds ahead, or behind when negative.
    Clock(usize, i64),
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kill(server) => write!(formatter, "server {server} killed"),
            Self::Cut(reach) => write!(formatter, "store cut from {reach}"),
            Self::Slow(reach, by) => {
                write!(formatter, "store {} ms slower for {reach}", by.as_millis())
            }
            Self::Errors(reach, percent) => {
                write!(formatter, "{percent} % of requests of {reach} answered 503")
            }
            Self::LostAnswers(reach, percent) => {
                write!(
                    formatter,
                    "{percent} % of creates of {reach} lose their answer"
                )
            }
            Self::Clock(server, ahead) => {
                write!(formatter, "clock of server {server} moved {ahead} ms")
            }
        }
    }
}

/// A breakage and how long it lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Breakage {
    /// What is broken.
    pub(crate) kind: Kind,
    /// For how long.
    pub(crate) lasts: Duration,
}

impl fmt::Display for Breakage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} for {} ms", self.kind, self.lasts.as_millis())
    }
}

/// What a night may break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Breaks {
    /// Everything.
    Everything,
    /// Only the time of the store: people then give up while their acts are under way, which is
    /// the smallest order that showed a writer left without the end of its sequence (PRF-9.4,
    /// STO-3.17).
    OnlySlow,
}

/// The breakages of a night, in their order.
pub(crate) struct Order {
    /// The dice they are drawn with.
    dice: Dice,
    /// What may break.
    breaks: Breaks,
}

impl Order {
    /// The order of `seed`, of what `breaks` allows.
    pub(crate) const fn new(seed: u64, breaks: Breaks) -> Self {
        Self {
            dice: Dice::new(seed, STREAM),
            breaks,
        }
    }

    /// A server.
    fn server(&self) -> usize {
        let servers = std::array::from_fn::<usize, SERVERS, _>(|server| server);
        self.dice.one(&servers).copied().unwrap_or_default()
    }

    /// Whom the store is broken for.
    fn reach(&self) -> Reach {
        if self.dice.happens(50) {
            Reach::All
        } else {
            Reach::One(self.server())
        }
    }

    /// A store that is slow.
    fn slow(&self) -> Kind {
        Kind::Slow(self.reach(), self.dice.time(100, 6_000))
    }

    /// What is broken next.
    fn kind(&self) -> Kind {
        if self.breaks == Breaks::OnlySlow {
            return self.slow();
        }
        match self.dice.below(8) {
            0..=2 => Kind::Kill(self.server()),
            3 => Kind::Cut(self.reach()),
            4 => self.slow(),
            5 => Kind::Errors(self.reach(), 5 + self.dice.below(96)),
            6 => Kind::LostAnswers(self.reach(), 5 + self.dice.below(96)),
            _ => {
                let server = self.server();
                let far = i64::try_from(1 + self.dice.below(MOST_CLOCK)).unwrap_or_default();
                Kind::Clock(server, if self.dice.happens(50) { far } else { -far })
            }
        }
    }

    /// One breakage.
    fn one(&self) -> Breakage {
        let kind = self.kind();
        let (least, most) = if self.dice.happens(LONG_IN_HUNDRED) {
            LONG
        } else {
            SHORT
        };
        Breakage {
            kind,
            lasts: self.dice.time(least, most),
        }
    }
}

impl Iterator for Order {
    type Item = Vec<Breakage>;

    /// The next breakages: one, or two at once one time in four.
    fn next(&mut self) -> Option<Vec<Breakage>> {
        let mut breakages = vec![self.one()];
        if self.dice.happens(25) {
            breakages.push(self.one());
        }
        Some(breakages)
    }
}
