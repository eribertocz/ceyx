//! What Accipiter allows a person, kept in memory (ADM-4.1, CON-12.10).

use std::sync::atomic::Ordering;
use std::time::Duration;

use super::world::{World, ana, berto};
use crate::{CAPABILITIES_REFRESH, SessionsOfReaders};

#[tokio::test]
async fn adm_4_1_con_12_10_capabilities_are_asked_again_after_5_minutes_or_a_change() {
    let world = World::new();
    let (person, other) = (ana().person, berto().person);
    let caller = world.sessions.pass(&ana().session).await.unwrap().caller;
    let asked = async || world.laboratory.count("requests", "capabilities").await;
    let read = async |person| world.capabilities.of(person, &caller).await.unwrap();
    assert_eq!(world.capabilities.stated_version(), None);
    read(&person).await;
    read(&person).await;
    assert_eq!(asked().await, 1);
    let version = world.capabilities.stated_version();
    assert_eq!(version.as_deref(), Some("0.9.0"));
    // Each person has their own.
    read(&other).await;
    assert_eq!(asked().await, 2);
    world.capabilities.changed(&person);
    read(&other).await;
    read(&person).await;
    assert_eq!(asked().await, 3);
    world
        .clock
        .advance(CAPABILITIES_REFRESH.saturating_sub(Duration::from_nanos(1)));
    read(&person).await;
    assert_eq!(asked().await, 3);
    world.clock.advance(Duration::from_nanos(1));
    read(&person).await;
    assert_eq!(asked().await, 4);
    assert_eq!(world.sessions.renewed.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn con_67_5_the_version_is_the_one_the_last_capabilities_state() {
    let world = World::new();
    let caller = world.sessions.pass(&ana().session).await.unwrap().caller;
    let person = ana().person;
    world.capabilities.of(&person, &caller).await.unwrap();
    world
        .laboratory
        .case(r#"{"accipiter_version":"0.9.4"}"#)
        .await;
    world.capabilities.changed(&person);
    world.capabilities.of(&person, &caller).await.unwrap();
    let version = world.capabilities.stated_version();
    assert_eq!(version.as_deref(), Some("0.9.4"));
}
