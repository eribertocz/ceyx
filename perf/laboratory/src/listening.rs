//! The two addresses of the laboratory: that of Accipiter, which a case can stop and bring back,
//! and that of control, which always answers.

use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};
use tokio_rustls::TlsAcceptor;

use crate::door;
use crate::laboratory::Laboratory;

/// A listener of this machine alone on `port`; any free one for zero.
pub(crate) async fn listen(port: u16) -> io::Result<TcpListener> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await
}

/// Serves Accipiter on `listener`, over TLS with `tls`, until the process ends. While the case
/// says it is stopped, nothing listens and no connection is open; then the same address listens
/// again.
///
/// # Errors
///
/// The error of the system when the address cannot be listened on again.
pub(crate) async fn serve(
    laboratory: Arc<Laboratory>,
    listener: TcpListener,
    tls: Option<TlsAcceptor>,
) -> Result<(), Box<dyn Error>> {
    let address = listener.local_addr()?;
    let mut stopped = laboratory.stopped.subscribe();
    let mut listener = Some(listener);
    loop {
        let open = match listener.take() {
            Some(open) => open,
            None => bind_again(address).await?,
        };
        let mut connections = JoinSet::new();
        tokio::select! {
            () = accept_all(&laboratory, &open, tls.as_ref(), &mut connections) => {}
            _ = stopped.wait_for(|is_stopped| *is_stopped) => {}
        }
        drop(open);
        connections.shutdown().await;
        stopped.wait_for(|is_stopped| !is_stopped).await?;
    }
}

/// How long an address is asked for again before giving up.
const BIND_AGAIN: Duration = Duration::from_secs(10);

/// The pause between two tries.
const BIND_PAUSE: Duration = Duration::from_millis(20);

/// Listens again on `address`, which the connections just closed, or another program, may hold for
/// a time: it tries until [`BIND_AGAIN`] passes.
///
/// # Errors
///
/// The address and the last error of the system.
async fn bind_again(address: SocketAddr) -> io::Result<TcpListener> {
    let start = Instant::now();
    loop {
        match TcpListener::bind(address).await {
            Ok(listener) => return Ok(listener),
            Err(error) if start.elapsed() >= BIND_AGAIN => {
                let reason = format!("{address} cannot be listened on again: {error}");
                return Err(io::Error::new(error.kind(), reason));
            }
            Err(_) => sleep(BIND_PAUSE).await,
        }
    }
}

/// Accepts every connection of `listener`, each in a task of `connections`.
async fn accept_all(
    laboratory: &Arc<Laboratory>,
    listener: &TcpListener,
    tls: Option<&TlsAcceptor>,
    connections: &mut JoinSet<()>,
) {
    loop {
        // A connection that failed before it was accepted is of nobody.
        if let Ok((stream, _)) = listener.accept().await {
            let _ = stream.set_nodelay(true);
            connections.spawn(connection(Arc::clone(laboratory), stream, tls.cloned()));
        }
        while connections.try_join_next().is_some() {}
    }
}

/// Serves one connection, in HTTP/1.1 or HTTP/2, until it ends.
async fn connection(laboratory: Arc<Laboratory>, stream: TcpStream, tls: Option<TlsAcceptor>) {
    let service = service_fn(move |request| door::answer(Arc::clone(&laboratory), request));
    let builder = Builder::new(TokioExecutor::new());
    // A connection ends with an error when the caller leaves or the case cuts it.
    match tls {
        None => {
            let _ = builder
                .serve_connection(TokioIo::new(stream), service)
                .await;
        }
        Some(tls) => {
            if let Ok(stream) = tls.accept(stream).await {
                let _ = builder
                    .serve_connection(TokioIo::new(stream), service)
                    .await;
            }
        }
    }
}

/// Serves the control address on `listener`, until the process ends.
pub(crate) async fn control(laboratory: Arc<Laboratory>, listener: TcpListener) {
    loop {
        if let Ok((stream, _)) = listener.accept().await {
            let laboratory = Arc::clone(&laboratory);
            tokio::spawn(async move {
                let service =
                    service_fn(move |request| door::control(Arc::clone(&laboratory), request));
                let builder = Builder::new(TokioExecutor::new());
                let _ = builder
                    .serve_connection(TokioIo::new(stream), service)
                    .await;
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn prf_2_12_an_address_that_is_held_for_a_time_is_listened_on_again() {
        let holder = listen(0).await.unwrap();
        let address = holder.local_addr().unwrap();
        let again = tokio::spawn(bind_again(address));
        sleep(Duration::from_millis(200)).await;
        assert!(!again.is_finished());
        drop(holder);
        assert_eq!(again.await.unwrap().unwrap().local_addr().unwrap(), address);
    }
}
