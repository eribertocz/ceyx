//! The visits of a person (CON-19.7).

use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::generated::PersonRecentDashboard;
use ceyx_storage::person::read_person;
use ceyx_viewing::Visits;

use super::{Site, sales};
use crate::server::asker::person_sequence;
use crate::server::tests::library::block_on;

/// The recent dashboards of the person of `site`.
async fn recents(site: &Site) -> Vec<PersonRecentDashboard> {
    let person = site.reader().person;
    let sequence = person_sequence(&person.issuer, &person.subject).unwrap();
    let held = read_person(site.server.shared.store, &sequence).await;
    let held = held.unwrap();
    held.record().unwrap().recent.clone().unwrap_or_default()
}

/// Opens `dashboard` after `minutes`, and gives the instant of the visit before it.
async fn visit(site: &Site, dashboard: &Identifier, minutes: u64) -> Option<String> {
    site.server.clock.advance(Duration::from_mins(minutes));
    let ports = site.ports();
    let person = site.reader().person;
    let before = ports.visit(&person, dashboard, "manifest-1").await;
    before.unwrap().map(|at| at.as_str().to_owned())
}

#[test]
fn con_19_7_test_cases_8_and_9_a_visit_is_an_opening_half_an_hour_after_the_last_one() {
    block_on(async {
        let site = Site::new("viewing-visits").await;
        assert_eq!(visit(&site, &sales(), 0).await, None);
        let first = recents(&site).await[0].current_visit.clone();
        assert!(first.publication.as_str().starts_with("sha256:"));
        assert_eq!(visit(&site, &sales(), 10).await, None);
        let now = recents(&site).await;
        assert_eq!(now.len(), 1);
        assert_eq!(now[0].current_visit, first);
        let before = visit(&site, &sales(), 350).await;
        assert_eq!(before.as_deref(), Some(first.at.as_str()));
        assert_eq!(recents(&site).await[0].previous_visit, Some(first));
    });
}

#[test]
fn con_19_5_the_dashboard_opened_last_is_the_first_and_only_50_stay() {
    block_on(async {
        let site = Site::new("viewing-recents").await;
        for number in 0..51 {
            let dashboard = Identifier::parse(&format!("d_{number}")).unwrap();
            visit(&site, &dashboard, 0).await;
        }
        let again = Identifier::parse("d_10").unwrap();
        visit(&site, &again, 0).await;
        let recents = recents(&site).await;
        let ids: Vec<&str> = recents.iter().map(|recent| recent.id.as_str()).collect();
        assert_eq!(ids.len(), 50);
        assert_eq!(ids[..3], ["d_10", "d_50", "d_49"]);
        assert!(!ids.contains(&"d_0"));
    });
}
