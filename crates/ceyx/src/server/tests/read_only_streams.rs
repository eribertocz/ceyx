//! What the streams of a server hear of its read-only mode (REL-6.4), with two servers on one
//! store: those of the server that became read-only are told, those of the other are not.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_events::{KEEP_ALIVE, SinkFuture, StreamSink};
use ceyx_http_server::Delivery;
use ceyx_web_door::events::StreamSession;

use super::door::get;
use super::folder;
use super::library::{ADMINISTRATORS, Running, asking, block_on, server};
use super::read_only::{faulty_server, proved_after, work};
use crate::server::handlers::ServerPorts;

/// What a stream was sent, the comments left out.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<String>>>);

impl StreamSink for Kept {
    fn send(&self, message: Vec<u8>) -> SinkFuture<'_> {
        if message != KEEP_ALIVE {
            let text = String::from_utf8(message).unwrap();
            self.0.lock().unwrap().push(text);
        }
        Box::pin(std::future::ready(Delivery::Queued))
    }
}

impl Kept {
    /// What each `read_only_changed` said, in order.
    async fn modes(&self) -> Vec<bool> {
        for _ in 0..200 {
            tokio::task::yield_now().await;
        }
        let messages = self.0.lock().unwrap();
        messages
            .iter()
            .filter(|message| message.contains("\nevent: read_only_changed\n"))
            .map(|message| message.contains("\"read_only\":true"))
            .collect()
    }
}

/// Opens a stream of the session of `cookie` on `server`.
async fn stream(server: &Running, cookie: &str) -> Kept {
    let request = get("/api/v1/events", &asking(cookie));
    let ports = ServerPorts(server.shared);
    let sequence = ports.sequence(&request.head).await.unwrap();
    let kept = Kept::default();
    let steps = server.shared.sealed_steps();
    let sink = Box::new(kept.clone());
    let streams = &server.shared.streams;
    streams.open(&steps, sequence, None, sink).await.unwrap();
    kept
}

#[test]
fn rel_6_4_test_case_31_the_streams_of_the_read_only_server_are_told_and_those_of_the_other_not() {
    let folder = folder("read-only-streams");
    let (failing, cookie, store) = faulty_server(&folder, ADMINISTRATORS);
    let (healthy, _) = server(&folder, ADMINISTRATORS, false);
    block_on(async {
        work(&failing).await;
        work(&healthy).await;
        let told = stream(&failing, &cookie).await;
        let untold = stream(&healthy, &cookie).await;
        store.creates_twice.store(true, Ordering::SeqCst);
        proved_after(&failing, &store, Duration::from_hours(1), true).await;
        healthy.clock.advance(Duration::from_hours(1));
        healthy.round().await;
        assert!(!healthy.shared.proving.is_read_only());
        assert_eq!(told.modes().await, [false, true]);
        let opened = stream(&failing, &cookie).await;
        assert_eq!(opened.modes().await, [true]);
        store.creates_twice.store(false, Ordering::SeqCst);
        proved_after(&failing, &store, Duration::from_mins(1), false).await;
        assert_eq!(told.modes().await, [false, true, false]);
        assert_eq!(opened.modes().await, [true, false]);
        assert_eq!(untold.modes().await, [false]);
        for server in [&failing, &healthy] {
            server.shared.stopping.store(true, Ordering::SeqCst);
        }
    });
}
