//! The numbers of the data, each found by its place: the same place gives the same number on
//! every platform and in any order, so rows can be made in parallel.

/// The seed of every fixture. Changing it changes every fixture (PRF-2.13).
const SEED: u64 = 20_261_228;

/// The number at `place`: `SplitMix64` over the seed and each part of the place.
pub(crate) fn number(place: [u64; 3]) -> u64 {
    place
        .into_iter()
        .fold(mixed(SEED), |state, part| mixed(state ^ part))
}

/// One step of `SplitMix64`, which spreads every bit of `state`.
fn mixed(state: u64) -> u64 {
    let step = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let first = (step ^ (step >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let second = (first ^ (first >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    second ^ (second >> 31)
}
