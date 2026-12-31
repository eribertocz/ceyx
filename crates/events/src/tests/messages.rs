//! The messages of a stream (CON-14.1, CON-14.5, CON-14.10, CON-14.11, CON-33.1) and the
//! cursor (CON-14.2).

use ceyx_contracts::document::SafeInteger;
use ceyx_contracts::generated::{EventDetail, EventDetailEnd, EventEvent};
use ceyx_storage::sequence::StepNumber;

use super::{at, event_of};
use crate::{Event, EventCursor, MOST_EVENT_BYTES};

/// The cursor at step `number`.
fn cursor(number: u64) -> EventCursor {
    EventCursor::at(StepNumber::new(number).unwrap())
}

#[test]
fn con_33_1_each_event_is_one_message_with_id_event_and_its_json_as_data() {
    let message = Event::plain(EventEvent::CapabilitiesChanged, cursor(67))
        .message(at(10))
        .unwrap();
    assert_eq!(
        String::from_utf8(message).unwrap(),
        "id: s0000000000000043\nevent: capabilities_changed\ndata: \
         {\"at\":\"2027-01-15T08:00:10.000Z\",\"contract\":\"ceyx.event\",\
         \"contract_version\":\"1.0.0\",\"event\":\"capabilities_changed\",\
         \"id\":\"s0000000000000043\"}\n\n"
    );
}

#[test]
fn con_14_1_an_event_names_what_changed_and_carries_no_value() {
    let message = Event::plain(EventEvent::CapabilitiesChanged, cursor(3))
        .message(at(0))
        .unwrap();
    let (document, _, _) = event_of(&message);
    assert_eq!(document.event, EventEvent::CapabilitiesChanged);
    assert_eq!(document.detail, None);
    let text = String::from_utf8(message).unwrap();
    for absent in ["about", "detail", "role", "groups", "token"] {
        assert!(!text.contains(absent), "{absent}");
    }
}

#[test]
fn con_14_5_the_fields_of_an_event_and_the_detail_of_session_ending() {
    let detail = EventDetail {
        end: EventDetailEnd::Idle,
        seconds_left: SafeInteger::new(120).unwrap(),
    };
    let event = Event {
        event: EventEvent::SessionEnding,
        cursor: cursor(5),
        detail: Some(detail.clone()),
        folder: None,
        read_only: None,
        published: None,
        newer: None,
    };
    let (document, id, name) = event_of(&event.message(at(30)).unwrap());
    assert_eq!(id, "s0000000000000005");
    assert_eq!(document.id, id);
    assert_eq!(name, "session_ending");
    assert_eq!(document.at.as_str(), "2027-01-15T08:00:30.000Z");
    assert_eq!(document.detail, Some(detail));
}

#[test]
fn con_14_10_the_longest_event_is_within_2_kib() {
    let detail = EventDetail {
        end: EventDetailEnd::Longest,
        seconds_left: SafeInteger::new(86_400).unwrap(),
    };
    let event = Event {
        event: EventEvent::SessionEnding,
        cursor: cursor(999_999_999_999),
        detail: Some(detail),
        folder: None,
        read_only: None,
        published: None,
        newer: None,
    };
    assert!(event.message(at(0)).unwrap().len() <= MOST_EVENT_BYTES);
}

#[test]
fn con_14_11_the_events_are_those_that_have_what_causes_them() {
    let names: Vec<&str> = EventEvent::ALL.iter().map(|event| event.as_str()).collect();
    assert_eq!(
        names,
        [
            "capabilities_changed",
            "session_ending",
            "session_ended",
            "resync",
            "library_changed",
            "read_only_changed",
            "version_published",
            "data_published",
        ]
    );
}

#[test]
fn con_14_5_con_14_13_library_changed_names_its_folder_in_about_and_only_it() {
    let folder = ceyx_contracts::document::Identifier::parse("f_sales").unwrap();
    let event = Event::library_changed(folder.clone(), cursor(7));
    let document = event.document(at(0)).unwrap();
    assert_eq!(document.event, EventEvent::LibraryChanged);
    assert_eq!(document.about.map(|about| about.folder), Some(folder));
    let plain = Event::plain(EventEvent::CapabilitiesChanged, cursor(7));
    assert!(plain.document(at(0)).unwrap().about.is_none());
    assert!(event.message(at(0)).unwrap().len() <= MOST_EVENT_BYTES);
}

#[test]
fn con_14_2_a_cursor_is_read_back_and_anything_else_is_not_a_cursor() {
    let written = cursor(0x2a);
    assert_eq!(EventCursor::read(written.text().as_bytes()), Some(written));
    assert!(written.text().len() <= 512);
    for text in [
        "",
        "s",
        "s000000000000002A",
        "s00000000000002a",
        "t000000000000002a",
        "s0000000000000000",
        "s00000000ffffffff0",
        "f1:0000000000000043",
    ] {
        assert_eq!(EventCursor::read(text.as_bytes()), None, "{text}");
    }
}
