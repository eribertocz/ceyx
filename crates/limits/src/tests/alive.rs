//! The servers alive for one server (STO-7.5, ADM-5.3).

use super::at;
use crate::ServersAlive;

#[test]
fn adm_5_3_a_server_alone_counts_itself_and_never_its_own_sign_of_life() {
    let alive = ServersAlive::new(1_u8);
    alive.seen(&1, at(0));
    assert_eq!(alive.count(at(0)).get(), 1);
}

#[test]
fn adm_5_3_another_server_is_alive_for_90_seconds_after_its_sign_of_life() {
    let alive = ServersAlive::new(1_u8);
    alive.seen(&2, at(0));
    alive.seen(&3, at(30_000));
    assert_eq!(alive.count(at(90_000)).get(), 3);
    assert_eq!(alive.count(at(90_001)).get(), 2);
    assert_eq!(alive.count(at(120_001)).get(), 1);
}

#[test]
fn adm_5_3_a_server_that_left_is_no_longer_alive() {
    let alive = ServersAlive::new(1_u8);
    alive.seen(&2, at(0));
    alive.left(&2);
    assert_eq!(alive.count(at(1)).get(), 1);
}

#[test]
fn adm_5_3_a_sign_of_life_read_after_the_count_began_keeps_the_server() {
    let alive = ServersAlive::new(1_u8);
    alive.seen(&2, at(5_000));
    assert_eq!(alive.count(at(4_000)).get(), 2);
}
