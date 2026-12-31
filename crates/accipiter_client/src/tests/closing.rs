//! Closing a call cancels in Accipiter what it had asked, and leaves nothing running.

use std::sync::Arc;

use super::support::{MONTHS, QUESTION, ana, query, session, started};
use crate::{Accipiter, ResultFormat};

/// How many tasks this runtime has.
fn tasks() -> usize {
    tokio::runtime::Handle::current()
        .metrics()
        .num_alive_tasks()
}

#[tokio::test]
async fn con_9_5_a_query_that_is_left_before_its_answer_is_cancelled_and_leaves_no_task() {
    let (laboratory, client, _) = started();
    let (ticket, capabilities) = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"slow":3600000}"#).await;
    laboratory.seen().await;
    let before = tasks();
    let client = Arc::new(client);
    for (count, format) in [(1, ResultFormat::Json), (2, ResultFormat::Arrow)] {
        let (calling, ticket) = (Arc::clone(&client), ticket.clone());
        let capabilities = capabilities.clone();
        let call = tokio::spawn(async move {
            let question = query(QUESTION, format);
            calling
                .query(&ana(), &ticket, &capabilities, &question)
                .await
        });
        laboratory.running().await;
        call.abort();
        laboratory.left(count).await;
    }
    while tasks() > before {
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn con_9_5_a_result_that_is_left_while_it_arrives_is_cancelled_and_leaves_no_task() {
    let (laboratory, client, _) = started();
    let (ticket, capabilities) = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"silence":3600000}"#).await;
    laboratory.seen().await;
    let before = tasks();
    let question = query(MONTHS, ResultFormat::Arrow);
    let called = client
        .query(&ana(), &ticket, &capabilities, &question)
        .await;
    let answer = called.outcome.unwrap();
    laboratory.running().await;
    drop(answer);
    laboratory.left(1).await;
    while tasks() > before {
        tokio::task::yield_now().await;
    }
}
