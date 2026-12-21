//! The files the web door serves: the browser application (ADM-8.7, CON-27.3) and the files of
//! the brand (CON-43.3).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{Caching, ContentPolicy, Reply, ReplyBody, StaticFile, Status};

use super::support::{
    PUBLIC_SERVER, SCRIPT_NAME, brand_color, dark_logo, door, entry_document, get, identity_of,
    light_logo, plain_door, script,
};
use crate::Brand;

/// The reply that serves `file` with the cache directive `caching`.
fn served(file: StaticFile, caching: Caching) -> Reply {
    Reply::new(Status::Ok, ReplyBody::File(file)).with_caching(caching)
}

/// The reply that serves the logo `bytes`.
fn served_logo(bytes: &[u8]) -> Reply {
    let file = StaticFile {
        media_type: "image/png".to_owned(),
        policy: ContentPolicy::File,
        bytes: bytes.to_vec(),
        compressed: Vec::new(),
    };
    served(file, Caching::Immutable)
}

#[test]
fn adm_8_7_a_hashed_static_file_is_immutable_and_the_entry_document_is_revalidated() {
    let door = plain_door();
    let asset = get(&door, &format!("/assets/{SCRIPT_NAME}"), &[]);
    assert_eq!(asset, served(script(), Caching::Immutable));
    let entry = get(&door, "/", &[]);
    assert_eq!(entry, served(entry_document(), Caching::Revalidate));
}

#[test]
fn adm_8_7_every_screen_path_answers_the_same_entry_document() {
    let door = plain_door();
    let entry = served(entry_document(), Caching::Revalidate);
    for target in [
        "/",
        "/library",
        "/dashboards/abc/versions/3",
        "/library?tab=mine",
    ] {
        assert_eq!(get(&door, target, &[]), entry, "{target}");
    }
}

#[test]
fn adm_8_7_the_door_gives_each_file_the_policy_of_its_kind() {
    let mut entry = entry_document();
    entry.policy = ContentPolicy::File;
    let mut asset = script();
    asset.policy = ContentPolicy::Application;
    let application = crate::Application::new(entry, [(SCRIPT_NAME.to_owned(), asset)]);
    let values = super::support::values(PUBLIC_SERVER);
    let door = crate::WebDoor::new(application, Brand::none(), &values);
    assert_eq!(
        get(&door, "/", &[]),
        served(entry_document(), Caching::Revalidate)
    );
    assert_eq!(
        get(&door, &format!("/assets/{SCRIPT_NAME}"), &[]),
        served(script(), Caching::Immutable)
    );
}

#[test]
fn con_29_2_a_static_answer_does_not_depend_on_who_asks() {
    let door = plain_door();
    let cookie = [("Cookie", "__Host-Http-ceyx-session=invented")];
    for target in [
        "/",
        "/library",
        "/assets/index-3f9a1c0b.js",
        "/installation",
    ] {
        assert_eq!(
            get(&door, target, &cookie),
            get(&door, target, &[]),
            "{target}"
        );
    }
}

#[test]
fn con_43_3_a_brand_file_is_served_by_the_sha_256_of_its_bytes() {
    let light = light_logo();
    let dark = dark_logo();
    let brand = Brand::new(Some(&light), Some(&dark), Some(brand_color()));
    let door = door(brand, PUBLIC_SERVER);
    for logo in [&light, &dark] {
        let identity = identity_of(logo.file());
        assert_eq!(identity.len(), 64);
        let reply = get(&door, &format!("/brand/{identity}"), &[]);
        assert_eq!(reply, served_logo(logo.file()));
    }
    assert_ne!(identity_of(light.file()), identity_of(dark.file()));
}

#[test]
fn con_43_3_a_brand_file_needs_no_session() {
    let light = light_logo();
    let door = door(Brand::new(Some(&light), None, None), PUBLIC_SERVER);
    let target = format!("/brand/{}", identity_of(light.file()));
    let cookie = [("Cookie", "__Host-Http-ceyx-session=invented")];
    assert_eq!(get(&door, &target, &cookie), served_logo(light.file()));
    assert_eq!(get(&door, &target, &[]), served_logo(light.file()));
}

#[test]
fn con_43_3_the_identity_of_no_file_is_not_found() {
    let light = light_logo();
    let identity = identity_of(light.file());
    let door = door(Brand::new(Some(&light), None, None), PUBLIC_SERVER);
    let not_found = Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND));
    let upper = identity.to_uppercase();
    let other = identity_of(b"no file of the brand");
    for unknown in [other.as_str(), upper.as_str(), &identity[..63], "x"] {
        let reply = get(&door, &format!("/brand/{unknown}"), &[]);
        assert_eq!(reply, not_found, "{unknown}");
    }
    assert_eq!(
        get(&plain_door(), &format!("/brand/{identity}"), &[]),
        not_found
    );
}

#[test]
fn adm_8_7_a_name_of_no_static_file_is_not_found() {
    let not_found = Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND));
    let reply = get(&plain_door(), "/assets/index-00000000.js", &[]);
    assert_eq!(reply, not_found);
}

#[tokio::test]
async fn adm_11_1_the_door_serves_a_stored_file_of_another_version_and_not_an_unknown_one() {
    use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
    use ceyx_http_server::Handler;
    use ceyx_storage::bundle::{parse_version, store_application};
    use ceyx_storage::sequence::StepWriter;

    use super::support::{PUBLIC_SERVER, application, request, values};
    use crate::WebDoor;
    use crate::admin::tests::store::MemoryStore;

    let store: &'static MemoryStore = Box::leak(Box::default());
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(1_797_584_400_000_000_000));
    let randomness = ScriptedRandomness::new(
        (0..40_000_u32)
            .map(|n| u8::try_from(n % 251).unwrap())
            .collect(),
    );
    let writer = StepWriter {
        store,
        clock: &clock,
        randomness: &randomness,
        server: ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-000000000001")
            .unwrap(),
    };
    let older = vec![("assets/index-old.js".to_owned(), b"old".to_vec())];
    store_application(
        &writer,
        &crate::admin::tests::NoneCondemned,
        parse_version("0.2.0").unwrap(),
        &older,
    )
    .await
    .unwrap();
    let served = application();
    served.refresh(store).await.unwrap();
    let door = WebDoor::new(served, Brand::none(), &values(PUBLIC_SERVER)).with_bundles(store);
    let old = door
        .handle(request("GET", "/assets/index-old.js", &[]))
        .await;
    assert!(format!("{old:?}").contains("Immutable"), "{old:?}");
    let unknown = door
        .handle(request("GET", "/assets/index-00000000.js", &[]))
        .await;
    assert_eq!(
        unknown,
        Reply::failure(Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND))
    );
    let own = door
        .handle(request("GET", &format!("/assets/{SCRIPT_NAME}"), &[]))
        .await;
    assert!(format!("{own:?}").contains("File("), "{own:?}");
}
