//! The share of a server (ADM-5.3, test case 16 of ADM).

use super::servers;
use crate::share_of;

#[test]
fn adm_5_3_a_limit_of_300_with_7_servers_is_a_share_of_43() {
    assert_eq!(share_of(300, servers(7)), 43);
}

#[test]
fn adm_5_3_a_limit_of_2_with_10_servers_is_a_share_of_1() {
    assert_eq!(share_of(2, servers(10)), 1);
}

#[test]
fn adm_5_3_the_only_server_alive_takes_the_whole_limit() {
    assert_eq!(share_of(300, servers(1)), 300);
    assert_eq!(share_of(0, servers(1)), 1);
}
