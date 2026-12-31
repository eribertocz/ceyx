//! The versions of a dashboard that a reader may open.

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::Identity;
use ceyx_events::LibraryActs;
use ceyx_library::entry::entry_sequence;
use ceyx_roles::Role;
use ceyx_storage::sequence::{StepNumber, StepPlace};
use ceyx_viewing::{Dashboards, Reader};

use super::{Site, dashboard, sales};
use crate::server::tests::library::block_on;

/// `CYX_LIB_NOT_FOUND`.
const NOT_FOUND: Failure = Failure::new(ErrorCode::LIB_NOT_FOUND);

/// The name of the dashboard of the version `version` that `reader` opens.
async fn opened(
    site: &Site,
    reader: &Reader,
    version: Option<&Identity>,
) -> Result<(Identity, String), Failure> {
    let ports = site.ports();
    let dashboard = sales();
    let stored = ports.published(reader, &dashboard, version).await?;
    Ok((stored.version, stored.definition.name.clone()))
}

#[test]
fn con_9_10_con_13_4_a_dashboard_is_opened_by_who_may_view_it_and_does_not_exist_for_another() {
    block_on(async {
        let site = Site::new("viewing-published").await;
        let administrator = site.reader();
        assert_eq!(opened(&site, &administrator, None).await, Err(NOT_FOUND));
        let version = site.publish(&dashboard("Sales")).await;
        let expected = (version.clone(), "Sales".to_owned());
        assert_eq!(opened(&site, &administrator, None).await, Ok(expected));
        let nobody = Reader {
            role: Role::Reader,
            ..site.reader()
        };
        assert_eq!(opened(&site, &nobody, None).await, Err(NOT_FOUND));
        // Kept in memory, it is still asked who may view it (ROL-9.2).
        let asked = opened(&site, &nobody, Some(&version)).await;
        assert_eq!(asked, Err(NOT_FOUND));
    });
}

#[test]
fn con_9_11_an_opening_keeps_its_version_when_another_is_published_and_a_draft_is_none() {
    block_on(async {
        let site = Site::new("viewing-versions").await;
        let first = site.publish(&dashboard("First")).await;
        let second = site.publish(&dashboard("Second")).await;
        let reader = site.reader();
        let named = |version: &Identity, name: &str| Ok((version.clone(), name.to_owned()));
        let now = opened(&site, &reader, None).await;
        assert_eq!(now, named(&second, "Second"));
        for _ in 0..2 {
            let before = opened(&site, &reader, Some(&first)).await;
            assert_eq!(before, named(&first, "First"));
        }
        // The example holds a first version that is not the one published.
        let draft = Identity::parse(&format!("sha256:{}", "5".repeat(64))).unwrap();
        assert_eq!(opened(&site, &reader, Some(&draft)).await, Err(NOT_FOUND));
    });
}

#[test]
fn con_14_14_the_done_of_a_publish_says_the_version_and_that_of_another_act_does_not() {
    block_on(async {
        let site = Site::new("viewing-version-published").await;
        let version = site.publish(&dashboard("First")).await;
        let place = StepPlace {
            sequence: entry_sequence(&sales()).unwrap(),
            number: StepNumber::FIRST,
        };
        // The index holds that act already: it was told.
        assert!(site.ports().act_of(&place).await.unwrap().is_none());
        // A second server, whose index holds nothing yet, hears of it.
        let folder = std::env::temp_dir().join(format!(
            "ceyx-server-{}/viewing-version-published",
            std::process::id()
        ));
        let other = std::thread::spawn(move || Site::beside(&folder));
        let other = other.join().unwrap();
        let (act, _) = other.ports().act_of(&place).await.unwrap().unwrap();
        let published = act.published.unwrap();
        assert_eq!(published.version, version);
        assert_eq!(published.dashboard, sales());
        assert_eq!(act.folders, [published.folder]);
    });
}
