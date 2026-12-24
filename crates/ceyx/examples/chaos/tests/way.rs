//! The way of a server to the store, over real connections of the loopback address, with a store
//! that keeps what it received.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::breakage::{Kind, Reach};
use crate::dice::Dice;
use crate::http_message::Request;
use crate::store_way::StoreWay;

/// A create of the object `a` holding `body`, as the storage client writes one.
const CREATE: &[u8] = b"PUT /bucket/a HTTP/1.1\r\nhost: store\r\nif-none-match: *\r\n\
                        Connection: keep-alive\r\ncontent-length: 4\r\n\r\nbody";

/// A read of the object `a`.
const READ: &[u8] = b"GET /bucket/a HTTP/1.1\r\nhost: store\r\n\r\n";

/// The answer of the store.
const ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok";

/// A way to a store, the clock it waits on, and what the store received.
struct Tried {
    /// The way.
    way: Arc<StoreWay>,
    /// The clock.
    clock: ManualClock,
    /// Where the server connects.
    address: std::net::SocketAddr,
    /// What reached the store.
    received: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl Tried {
    /// The way of server 1, whole.
    async fn new() -> Self {
        let store = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let store_address = store.local_addr().unwrap();
        let received = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&received);
        tokio::spawn(async move {
            while let Ok((mut connection, _)) = store.accept().await {
                let request = Request::read(&mut connection).await.unwrap();
                kept.lock().unwrap().push(request.closing());
                connection.write_all(ANSWER).await.unwrap();
            }
        });
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
        let waiting = Arc::new(clock.clone());
        let way = StoreWay::new(1, store_address, waiting, Dice::new(3, 0));
        let way = Arc::new(way);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(Arc::clone(&way).serve(listener));
        Self {
            way,
            clock,
            address,
            received,
        }
    }

    /// Sends `request` and answers what came back until the connection closed.
    async fn send(&self, request: &[u8]) -> Vec<u8> {
        let mut connection = TcpStream::connect(self.address).await.unwrap();
        connection.write_all(request).await.unwrap();
        let mut answer = Vec::new();
        // A connection the way closes with an unread byte ends with an error, as a cut one does.
        let _ = connection.read_to_end(&mut answer).await;
        answer
    }

    /// Ends once something waits on the clock: what its state shows is all a test can ask of it.
    async fn waited(&self) {
        while format!("{:?}", self.clock).contains("waiting: {}") {
            tokio::task::yield_now().await;
        }
    }

    /// Advances the clock for ever.
    async fn advance(&self) {
        loop {
            self.clock.advance(Duration::from_millis(500));
            tokio::task::yield_now().await;
        }
    }

    /// How many requests reached the store.
    fn reached(&self) -> usize {
        self.received.lock().unwrap().len()
    }
}

#[tokio::test]
async fn prf_9_1_a_whole_way_passes_a_request_and_its_answer_unchanged() {
    let tried = Tried::new().await;
    tried.way.break_down(Kind::Kill(1));
    tried.way.break_down(Kind::Cut(Reach::One(0)));
    assert_eq!(tried.send(CREATE).await, ANSWER);
    let received = tried.received.lock().unwrap()[0].clone();
    let received = String::from_utf8(received).unwrap();
    assert!(received.starts_with("PUT /bucket/a HTTP/1.1\r\nhost: store\r\nif-none-match: *\r\n"));
    assert!(received.ends_with("content-length: 4\r\nconnection: close\r\n\r\nbody"));
    assert!(!received.contains("keep-alive"));
}

#[tokio::test]
async fn prf_9_1_a_store_that_fails_answers_503_and_does_nothing() {
    let tried = Tried::new().await;
    let kind = Kind::Errors(Reach::All, 100);
    tried.way.break_down(kind);
    let answer = String::from_utf8(tried.send(CREATE).await).unwrap();
    assert!(answer.starts_with("HTTP/1.1 503 "), "{answer}");
    assert_eq!(tried.reached(), 0);
    tried.way.mend(kind);
    assert_eq!(tried.send(CREATE).await, ANSWER);
}

#[tokio::test]
async fn prf_9_1_a_create_whose_answer_is_lost_took_effect_and_a_read_is_answered() {
    let tried = Tried::new().await;
    tried.way.break_down(Kind::LostAnswers(Reach::One(1), 100));
    assert_eq!(tried.send(CREATE).await, b"");
    assert_eq!(tried.reached(), 1);
    assert_eq!(tried.send(READ).await, ANSWER);
}

#[tokio::test]
async fn prf_9_1_a_cut_store_receives_nothing_and_answers_nothing() {
    let tried = Tried::new().await;
    let kind = Kind::Cut(Reach::All);
    // Some connections close at once and some hang until the way is whole: enough for both.
    let mut hung = 0;
    for _ in 0..12 {
        tried.way.break_down(kind);
        let mended = async {
            tried.waited().await;
            hung += 1;
            tried.way.mend(kind);
            tried.advance().await;
        };
        tokio::select! {
            answer = tried.send(CREATE) => assert_eq!(answer, b""),
            () = mended => {}
        }
        tried.way.mend(kind);
        assert_eq!(tried.send(READ).await, ANSWER, "whole again");
    }
    assert_eq!(tried.reached(), 12, "the reads alone");
    assert!(0 < hung && hung < 12, "{hung}");
}

#[tokio::test]
async fn prf_9_1_a_slow_store_answers_later() {
    let tried = Tried::new().await;
    tried
        .way
        .break_down(Kind::Slow(Reach::All, Duration::from_secs(2)));
    let sent = tried.send(READ);
    tokio::pin!(sent);
    tokio::select! {
        answer = &mut sent => panic!("answered before its time: {answer:?}"),
        () = tried.waited() => {}
    }
    assert_eq!(tried.reached(), 1);
    tokio::select! {
        answer = &mut sent => assert_eq!(answer, ANSWER),
        () = tried.advance() => {}
    }
}

#[tokio::test]
async fn prf_9_1_a_request_that_does_not_end_or_has_no_length_is_none() {
    let read = async |bytes: &'static [u8]| Request::read(&mut &bytes[..]).await;
    assert!(read(CREATE).await.unwrap().is_create());
    assert!(!read(READ).await.unwrap().is_create());
    assert_eq!(read(b"GET /a HTTP/1.1\r\nhost").await, None);
    assert_eq!(
        read(b"PUT /a HTTP/1.1\r\ncontent-length: 9\r\n\r\nbody").await,
        None
    );
    assert_eq!(
        read(b"PUT /a HTTP/1.1\r\ncontent-length: x\r\n\r\nbody").await,
        None
    );
}
