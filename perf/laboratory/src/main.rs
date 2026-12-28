//! The test implementation of Accipiter (PRF-2.12): it answers its published API from results
//! built beforehand, each with a receipt signed by a test key, and a case can make anything go
//! wrong. It reads nothing private of Accipiter: only its published contracts and examples
//! (TST-1.5). `perf/README.md` says how a test starts it and what a case may ask.
//!
//! - `door`: what every request passes, and the control address.
//! - `queries`, `receipts`, `sessions`, `discover`: the functions of the API.
//! - `case`: what a case asks; `check`: what it may not; `seen`: what it reads afterwards.
//! - `laboratory`: what is kept between requests; `course`: a request until its end; `listening`: the two addresses.

mod answer;
mod arguments;
mod body;
mod case;
mod check;
mod course;
mod discover;
mod door;
mod instant;
mod laboratory;
mod listening;
mod operation;
mod person;
mod problem;
mod queries;
mod receipts;
mod seen;
mod sessions;
mod signing;
mod tls;

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;

use tokio::io::{AsyncReadExt, stdin};

use crate::arguments::Arguments;
use crate::laboratory::Laboratory;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("laboratory: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Builds the results, says the two addresses in one line of JSON and serves them until the
/// process ends.
async fn run() -> Result<(), Box<dyn Error>> {
    let arguments = Arguments::read(std::env::args().skip(1))?;
    let tls = match &arguments.certificate {
        Some((certificate, key)) => Some(tls::acceptor(certificate, key)?),
        None => None,
    };
    let laboratory = Arc::new(Laboratory::with(&arguments.fixtures)?);
    let accipiter = listening::listen(arguments.port).await?;
    let control = listening::listen(0).await?;
    let scheme = if tls.is_some() { "https" } else { "http" };
    println!(
        "{{\"address\":\"{scheme}://localhost:{}\",\"control\":\"http://localhost:{}\"}}",
        accipiter.local_addr()?.port(),
        control.local_addr()?.port()
    );
    tokio::select! {
        served = listening::serve(Arc::clone(&laboratory), accipiter, tls) => served,
        () = listening::control(laboratory, control) => Ok(()),
        () = parent_ended(), if arguments.with_parent => Ok(()),
    }
}

/// Waits until the standard input ends.
async fn parent_ended() {
    let mut read = [0_u8; 64];
    while stdin().read(&mut read).await.is_ok_and(|bytes| bytes > 0) {}
}
