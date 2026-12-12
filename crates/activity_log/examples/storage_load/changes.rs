//! The run of STO-12.8: server 1 makes its acts one after another on 100 items of its own;
//! servers 2 and 3 are timed until their indexes hold each, and checked for fail closed
//! every 100 ms meanwhile (STO-5.3, STO-5.10).

use std::time::Duration;

use crate::act::{Item, act};
use crate::feed_server::FeedServer;
use crate::feed_verdict::ChangesTally;
use crate::held::{latency, wait_held};
use crate::servers::Ports;

/// The items of server 1 in STO-12.8.
const ITEMS: usize = 100;

/// How long after the last act a latency may still come (STO-12.8).
const MISSING_AFTER: Duration = Duration::from_mins(1);

/// Runs STO-12.8 with `acts` acts on `servers`, the first acting and the others followed.
pub(crate) async fn measure_changes(
    servers: &[FeedServer],
    ports: &Ports,
    acts: usize,
) -> ChangesTally {
    let mut tally = ChangesTally::default();
    let Some((first, others)) = servers.split_first() else {
        tally.act_failures.push("no server".to_owned());
        return tally;
    };
    let mut items = Vec::with_capacity(ITEMS);
    for _ in 0..ITEMS {
        match Item::new(ports) {
            Ok(item) => items.push(item),
            Err(failure) => {
                tally.act_failures.push(failure.code_text().to_owned());
                return tally;
            }
        }
    }
    for server in others {
        server.follow.set_checking(true);
    }
    let mut answers = Vec::with_capacity(acts);
    for item in items.iter().cycle().take(acts) {
        match act(&first.act, item).await {
            Ok(answer) => answers.push(answer),
            Err(failure) => tally.act_failures.push(failure),
        }
    }
    let followers: Vec<&FeedServer> = others.iter().collect();
    let last = ports.clock.monotonic();
    wait_held(&followers, &answers, last, MISSING_AFTER, &*ports.clock).await;
    for server in others {
        server.follow.set_checking(false);
        tally.violations += server.follow.violations();
    }
    tally.latencies = answers
        .iter()
        .flat_map(|answer| others.iter().map(|server| latency(server, answer)))
        .collect();
    tally
}
