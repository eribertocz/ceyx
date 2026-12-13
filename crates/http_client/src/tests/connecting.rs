//! The limit of connecting to any neighbor is 2 s, the connection timer of `hyper`, within the
//! limit of the call (PRF-4.2).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, SystemClock, within};
use tokio::net::{TcpListener, TcpSocket, TcpStream};

use super::neighbor::client;
use crate::{Method, OutboundCall, OutboundFailure, OutboundRequest};

/// A neighbor that completes no new connection: a listener whose queue of connections is full
/// and that accepts none. Gives its base address, the listener and the connection that fills
/// the queue; both stay open while the test holds them.
async fn full_neighbor() -> (String, TcpListener, TcpStream) {
    let socket = TcpSocket::new_v4().expect("socket");
    socket
        .bind("127.0.0.1:0".parse().expect("address"))
        .expect("bind");
    let address = socket.local_addr().expect("address");
    let listener = socket.listen(0).expect("listen");
    let filling = TcpStream::connect(address)
        .await
        .expect("filling connection");
    (format!("http://{address}"), listener, filling)
}

/// Sends `call` to a neighbor that completes no connection, on a clock that never moves, so
/// only the limit of connecting can end it; the real time it may take is bounded by `bound`.
async fn connect_to_full_neighbor(
    call: OutboundCall,
    bound: Duration,
) -> (Result<(), OutboundFailure>, Duration) {
    let (base, _listener, _filling) = full_neighbor().await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("{base}/key"), 1024).expect("request");
    let real = SystemClock;
    let start = real.monotonic();
    let outcome = within(&real, bound, client.send(call, request))
        .await
        .expect("the limit of connecting ends the call before the bound");
    let elapsed = real
        .monotonic()
        .duration_since(start)
        .expect("monotonic time");
    (outcome.map(|_| ()), elapsed)
}

#[tokio::test]
async fn prf_4_2_connecting_that_does_not_complete_ends_at_two_seconds_as_unreachable() {
    let (outcome, elapsed) =
        connect_to_full_neighbor(OutboundCall::IdentityProvider, Duration::from_secs(4)).await;
    assert_eq!(outcome, Err(OutboundFailure::Unreachable));
    assert!(elapsed >= Duration::from_millis(1_900), "{elapsed:?}");
}

#[tokio::test]
async fn prf_4_2_the_limit_of_connecting_is_the_same_for_every_call() {
    for call in [OutboundCall::StorageList, OutboundCall::StorageRoleEndpoint] {
        let (outcome, _) = connect_to_full_neighbor(call, Duration::from_secs(4)).await;
        assert_eq!(outcome, Err(OutboundFailure::Unreachable));
    }
}
