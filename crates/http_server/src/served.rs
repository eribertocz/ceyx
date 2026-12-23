//! The end of the connections of a server that stops (ADM-8.6): each is told to close, and ends once
//! the answers it began are written.

use std::future::Future;
use std::pin::Pin;

use tokio::sync::watch;

/// The connections a server that accepts no more left open (ADM-8.6).
#[derive(Default)]
pub struct ServedConnections(watch::Sender<bool>);

impl ServedConnections {
    /// What tells one more connection that they close.
    pub(crate) fn subscribe(&self) -> watch::Receiver<bool> {
        self.0.subscribe()
    }

    /// Closes them: each takes no other request, writes the answers it began to their last byte
    /// and ends. It waits until every one ended, however long a client takes to read: the caller
    /// sets the limit.
    pub async fn close(self) {
        self.0.send_replace(true);
        self.0.closed().await;
    }
}

/// Ends once `closing` says that the connections close; never when nobody can say it any more.
pub(crate) async fn told(closing: &mut watch::Receiver<bool>) {
    if closing.wait_for(|closes| *closes).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Serves `connection` to its end; once `closing` says that the connections close, `shut_down`
/// tells it to take no other request.
pub(crate) async fn until_closed<Connection: Future>(
    mut connection: Pin<&mut Connection>,
    shut_down: fn(Pin<&mut Connection>),
    mut closing: watch::Receiver<bool>,
) {
    tokio::select! {
        _ = &mut connection => {}
        () = told(&mut closing) => {
            shut_down(connection.as_mut());
            connection.await;
        }
    }
}
