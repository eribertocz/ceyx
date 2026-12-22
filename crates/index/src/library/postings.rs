//! Which entries hold a thing (a trigram, a catalog item, a library panel, a folder), in little
//! memory (STO-5.7): the numbers of the entries, in increasing order, in blocks, each number
//! written as its distance from the one before it in as few bytes as it takes.

/// The most numbers of a block: what adding or removing a number writes again.
const MOST_IN_BLOCK: usize = 256;

/// The bits of a number a byte holds; the eighth says that another byte follows.
const BITS: u32 = 7;

/// The bit that says that another byte follows.
const MORE: u8 = 1 << BITS;

/// Some numbers in increasing order.
#[derive(Debug, Clone)]
struct Block {
    /// Its first number.
    first: u32,
    /// Its last number.
    last: u32,
    /// The distance from each number to the next.
    distances: Vec<u8>,
}

impl Block {
    /// The block of `numbers`, in increasing order; `None` for no number.
    fn of(numbers: &[u32]) -> Option<Self> {
        let (first, rest) = numbers.split_first()?;
        let mut block = Self {
            first: *first,
            last: *first,
            distances: Vec::with_capacity(rest.len()),
        };
        for number in rest {
            block.append(*number);
        }
        block.distances.shrink_to_fit();
        Some(block)
    }

    /// Adds `number`, above its last.
    fn append(&mut self, number: u32) {
        let mut distance = number - self.last;
        while let Some(rest) = distance.checked_shr(BITS).filter(|rest| *rest > 0) {
            self.distances.push(low_bits(distance) | MORE);
            distance = rest;
        }
        self.distances.push(low_bits(distance));
        self.last = number;
    }

    /// Its numbers, in increasing order.
    fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let mut distances = self.distances.iter();
        let mut last = self.first;
        std::iter::once(self.first).chain(std::iter::from_fn(move || {
            let (mut distance, mut shift) = (0, 0);
            loop {
                let byte = *distances.next()?;
                distance |= u32::from(byte & !MORE) << shift;
                shift += BITS;
                if byte & MORE == 0 {
                    last += distance;
                    return Some(last);
                }
            }
        }))
    }
}

/// The lowest bits of `number` a byte holds.
fn low_bits(number: u32) -> u8 {
    let [low, ..] = number.to_le_bytes();
    low & !MORE
}

/// The numbers of the entries that hold a thing, in increasing order, each once.
#[derive(Debug, Clone, Default)]
pub(super) struct Postings {
    /// Its blocks, in increasing order.
    blocks: Vec<Block>,
    /// How many numbers they hold.
    count: usize,
}

impl Postings {
    /// How many numbers it holds.
    pub(super) const fn len(&self) -> usize {
        self.count
    }

    /// Whether it holds none.
    pub(super) const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Its numbers, in increasing order.
    pub(super) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        self.blocks.iter().flat_map(Block::numbers)
    }

    /// Adds `number`, unless it holds it.
    pub(super) fn add(&mut self, number: u32) {
        let at = self.blocks.partition_point(|block| block.last < number);
        if at < self.blocks.len() {
            self.rewrite(at, |numbers| match numbers.binary_search(&number) {
                Ok(_) => 0,
                Err(place) => {
                    numbers.insert(place, number);
                    1
                }
            });
            return;
        }
        self.count += 1;
        match self.blocks.last_mut() {
            // Every distance takes at least a byte, so a block never holds more numbers.
            Some(block) if block.distances.len() + 1 < MOST_IN_BLOCK => block.append(number),
            last => {
                if let Some(full) = last {
                    full.distances.shrink_to_fit();
                }
                self.blocks.extend(Block::of(&[number]));
            }
        }
    }

    /// Removes `number`, if it holds it.
    pub(super) fn remove(&mut self, number: u32) {
        let at = self.blocks.partition_point(|block| block.last < number);
        if at < self.blocks.len() {
            self.rewrite(at, |numbers| match numbers.binary_search(&number) {
                Ok(place) => {
                    numbers.remove(place);
                    -1
                }
                Err(_) => 0,
            });
        }
    }

    /// Writes the block `at` again with its numbers as `change` leaves them, in two blocks when
    /// they are too many for one; `change` answers how many more they are.
    fn rewrite(&mut self, at: usize, change: impl FnOnce(&mut Vec<u32>) -> isize) {
        let mut numbers: Vec<u32> = self.blocks[at].numbers().collect();
        let more = change(&mut numbers);
        if more == 0 {
            return;
        }
        self.count = self.count.saturating_add_signed(more);
        let half = if numbers.len() > MOST_IN_BLOCK {
            numbers.len() / 2
        } else {
            numbers.len()
        };
        let (low, high) = numbers.split_at(half);
        let blocks = Block::of(low).into_iter().chain(Block::of(high));
        self.blocks.splice(at..=at, blocks);
    }

    /// The numbers of `among`, in increasing order, that it holds too.
    pub(super) fn retain_in(&self, among: &mut Vec<u32>) {
        let mut blocks = self.blocks.iter();
        let mut block: Option<(&Block, Vec<u32>)> = None;
        among.retain(|number| {
            while block.as_ref().is_none_or(|(held, _)| held.last < *number) {
                let Some(next) = blocks.next() else {
                    return false;
                };
                // The numbers of a block that ends before `number` are never read.
                let numbers = if next.last < *number {
                    Vec::new()
                } else {
                    next.numbers().collect()
                };
                block = Some((next, numbers));
            }
            block
                .as_ref()
                .is_some_and(|(_, numbers)| numbers.binary_search(number).is_ok())
        });
    }

    /// The bytes it takes besides itself, with the room it keeps, counted for the memory of the
    /// index (STO-12.22).
    pub(super) fn bytes(&self) -> usize {
        self.blocks.capacity() * std::mem::size_of::<Block>()
            + self
                .blocks
                .iter()
                .map(|block| block.distances.capacity())
                .sum::<usize>()
    }
}
