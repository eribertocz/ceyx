//! The limit of connecting to any neighbor is 2 s, the connection timer of `hyper`, within the
//! limit of the call (PRF-4.2).

use std::time::Duration;

use ceyx_clock_and_randomness::{SystemClock, within};
use tokio::net::{TcpListener, TcpSocket, TcpStream};

use super::neighbor::client;
use crate::{Method, OutboundCall, OutboundFailure, OutboundRequest};

/// The most connections tried to fill the queue of the listener.
const MOST_FILLING_CONNECTIONS: usize = 256;

/// How long a filling connection may take before the queue counts as full.
const FILLING_WAIT: Duration = Duration::from_millis(200);

/// A neighbor that completes no new connection: a listener that accepts none, whose queue is
/// filled until one more connection does not complete within [`FILLING_WAIT`] (where the system
/// drops it) or is refused (where the system refuses it). How many connections fill the queue
/// depends on the system, so it is found, not assumed. Gives its base address, the listener and
/// the connections that fill the queue; all stay open while the test holds them.
async fn full_neighbor() -> (String, TcpListener, Vec<TcpStream>) {
    let socket = TcpSocket::new_v4().expect("socket");
    socket
        .bind("127.0.0.1:0".parse().expect("address"))
        .expect("bind");
    let address = socket.local_addr().expect("address");
    let listener = socket.listen(0).expect("listen");
    let mut filling = Vec::new();
    for _ in 0..MOST_FILLING_CONNECTIONS {
        match within(&SystemClock, FILLING_WAIT, TcpStream::connect(address)).await {
            Ok(Ok(connection)) => filling.push(connection),
            Ok(Err(_)) | Err(_) => return (format!("http://{address}"), listener, filling),
        }
    }
    panic!("the queue of the listener did not fill");
}

/// Sends `call` to a neighbor that completes no connection, on a clock that never moves, so
/// only the limit of connecting (or a refusal of the system) can end it; the real time it may
/// take is bounded by `bound`.
async fn connect_to_full_neighbor(
    call: OutboundCall,
    bound: Duration,
) -> Result<(), OutboundFailure> {
    let (base, _listener, _filling) = full_neighbor().await;
    let (_clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("{base}/key"), 1024).expect("request");
    within(&SystemClock, bound, client.send(call, request))
        .await
        .expect("the limit of connecting ends the call before the bound")
        .map(|_| ())
}

#[tokio::test]
async fn prf_4_2_connecting_that_does_not_complete_ends_within_the_limit_as_unreachable() {
    let outcome =
        connect_to_full_neighbor(OutboundCall::IdentityProvider, Duration::from_secs(4)).await;
    assert_eq!(outcome, Err(OutboundFailure::Unreachable));
}

#[tokio::test]
async fn prf_4_2_the_limit_of_connecting_is_the_same_for_every_call() {
    for call in [OutboundCall::StorageList, OutboundCall::StorageRoleEndpoint] {
        let outcome = connect_to_full_neighbor(call, Duration::from_secs(4)).await;
        assert_eq!(outcome, Err(OutboundFailure::Unreachable));
    }
}
