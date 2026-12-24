//! A download is part of its request (CON-67.7, STO-3.17): it holds one of the 100 places of its
//! connection until it ends, and what writes it stops as soon as its answer is closed.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;
use tokio_rustls::rustls::version::TLS13;

use super::connections::{Limited, health_of_new, settle, start_serving};
use super::left::{LEFT_AT_ONCE, ask, leave, open_http_2, until_read};
use super::serving::connect;
use crate::course::REQUESTS_IN_COURSE;
use crate::{Download, Handler, InboundRequest, Reply, ReplyBody, ReplyFuture, Status};

/// How many times a test lets the server run before it says that something never happened.
const MOST_TURNS: usize = 200_000;

/// A handler that answers downloads, which end only when the test lets them.
struct Downloads {
    /// One permit for each download that may end.
    ends: Semaphore,
    /// The downloads being written.
    written: AtomicUsize,
    /// The most at once.
    most: AtomicUsize,
}

/// Counts one download being written until it is dropped.
struct Counted(Arc<Downloads>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.written.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Downloads {
    /// A handler that has no download yet.
    fn new() -> Arc<Self> {
        Arc::new(Self {
            ends: Semaphore::new(0),
            written: AtomicUsize::new(0),
            most: AtomicUsize::new(0),
        })
    }

    /// Waits until `count` downloads are being written.
    async fn until_written(&self, count: usize) {
        for _ in 0..MOST_TURNS {
            if self.written.load(Ordering::SeqCst) == count {
                return;
            }
            tokio::task::yield_now().await;
        }
        let now = self.written.load(Ordering::SeqCst);
        panic!("{now} downloads being written, never {count}");
    }
}

/// The handler of the downloads, which each one keeps.
struct Answering(Arc<Downloads>);

impl Handler for Answering {
    fn handle(&self, _: InboundRequest) -> ReplyFuture<'_> {
        let downloads = Arc::clone(&self.0);
        Box::pin(async move {
            let download = Download::new("application/x-ndjson", "a.ndjson", |sender| async move {
                let now = downloads.written.fetch_add(1, Ordering::SeqCst) + 1;
                downloads.most.fetch_max(now, Ordering::SeqCst);
                let counted = Counted(Arc::clone(&downloads));
                sender.send(b"{}\n".to_vec()).await;
                downloads.ends.acquire().await.unwrap().forget();
                drop(counted);
            });
            Reply::new(Status::Ok, ReplyBody::Download(download.unwrap()))
        })
    }
}

/// A server of `downloads` that holds one connection at once.
async fn start_one(downloads: &Arc<Downloads>) -> Limited {
    start_serving(1, None, Arc::new(Answering(Arc::clone(downloads)))).await
}

#[tokio::test]
async fn con_67_7_sto_3_17_a_download_is_one_of_the_100_requests_in_course_until_it_ends() {
    let downloads = Downloads::new();
    let server = start_one(&downloads).await;
    let mut stream = open_http_2(&server).await;
    let most = u32::try_from(REQUESTS_IN_COURSE).unwrap();
    for first in (0..most).step_by(LEFT_AT_ONCE.try_into().unwrap()) {
        ask(&mut stream, first, LEFT_AT_ONCE).await;
        until_read(&mut stream).await;
    }
    downloads.until_written(REQUESTS_IN_COURSE).await;
    ask(&mut stream, most, 1).await;
    until_read(&mut stream).await;
    assert_eq!(downloads.written.load(Ordering::SeqCst), REQUESTS_IN_COURSE);
    // Its place is free once it is left: the one that waited begins.
    leave(&mut stream, 0, 2).await;
    until_read(&mut stream).await;
    downloads.until_written(REQUESTS_IN_COURSE - 1).await;
    assert_eq!(downloads.most.load(Ordering::SeqCst), REQUESTS_IN_COURSE);
    downloads.ends.add_permits(REQUESTS_IN_COURSE);
    downloads.until_written(0).await;
}

#[tokio::test]
async fn con_67_7_test_case_12a_a_download_whose_connection_closes_stops_and_gives_its_place_back()
{
    let downloads = Downloads::new();
    let server = start_one(&downloads).await;
    let mut stream = connect(server.address, &[&TLS13], &[b"http/1.1"])
        .await
        .unwrap();
    let request = b"GET /healthz HTTP/1.1\r\nHost: ceyx.example\r\n\r\n";
    stream.write_all(request).await.unwrap();
    downloads.until_written(1).await;
    assert_eq!(server.calls(), 1, "its connection holds the one place");
    drop(stream);
    downloads.until_written(0).await;
    downloads.ends.add_permits(1);
    settle().await;
    assert_eq!(health_of_new(server.address).await, "HTTP/1.1 200 OK");
}
