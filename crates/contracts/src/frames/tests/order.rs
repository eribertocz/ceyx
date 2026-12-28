//! The order of the frames of a call (CON-32.3).

use super::super::{AskPosition, CallFrames, FrameRefusal, ResultTail};
use super::{call_with_open, failed, head, verified, whole};

#[test]
fn con_32_3_the_frames_of_one_ask_are_head_rows_and_tail_in_that_order() {
    let ask = AskPosition(0);
    let refused = FrameRefusal::OutOfOrder;
    let mut call = CallFrames::new(1).unwrap();
    assert_eq!(call.rows(ask, vec![1]), Err(refused));
    assert_eq!(call.tail(ask, &failed()), Err(refused));
    call.head(ask, &head("a")).unwrap();
    assert_eq!(call.head(ask, &head("a")), Err(refused));
    assert_eq!(call.result(ask, &whole("a")), Err(refused));
    assert_eq!(call.end(), Err(refused));
    call.rows(ask, vec![1]).unwrap();
    call.rows(ask, vec![2]).unwrap();
    let tail = ResultTail::Verified(Box::new(verified()));
    call.tail(ask, &tail).unwrap();
    assert_eq!(call.rows(ask, vec![3]), Err(refused));
    assert_eq!(call.tail(ask, &tail), Err(refused));
    call.end().unwrap();
}

#[test]
fn con_32_2_a_result_is_the_only_frame_of_its_ask() {
    let ask = AskPosition(0);
    let mut call = CallFrames::new(1).unwrap();
    call.result(ask, &whole("a")).unwrap();
    let refused = FrameRefusal::OutOfOrder;
    assert_eq!(call.result(ask, &whole("a")), Err(refused));
    assert_eq!(call.head(ask, &head("a")), Err(refused));
}

#[test]
fn con_32_3_test_case_18_at_most_4_asks_have_an_open_stream() {
    let mut call = call_with_open(6, 4);
    let fifth = AskPosition(4);
    assert_eq!(
        call.head(fifth, &head("a")),
        Err(FrameRefusal::TooManyStreams)
    );
    call.result(AskPosition(5), &whole("a")).unwrap();
    call.tail(AskPosition(2), &failed()).unwrap();
    call.head(fifth, &head("a")).unwrap();
}

#[test]
fn con_32_2_nothing_is_written_for_an_ask_the_call_does_not_have_nor_after_the_end() {
    let other = AskPosition(1);
    let mut call = CallFrames::new(1).unwrap();
    let unknown = FrameRefusal::UnknownAsk;
    assert_eq!(call.result(other, &whole("a")), Err(unknown));
    assert_eq!(call.head(other, &head("a")), Err(unknown));
    assert_eq!(call.rows(other, vec![1]), Err(unknown));
    assert_eq!(call.tail(other, &failed()), Err(unknown));
    call.result(AskPosition(0), &whole("a")).unwrap();
    call.end().unwrap();
    assert_eq!(call.end(), Err(FrameRefusal::OutOfOrder));
    assert_eq!(call.beat(), Err(FrameRefusal::OutOfOrder));
}

#[test]
fn con_32_2_test_case_41_end_counts_only_the_asks_that_were_answered() {
    let mut call = call_with_open(3, 1);
    call.result(AskPosition(1), &whole("a")).unwrap();
    call.result(AskPosition(2), &whole("a")).unwrap();
    assert_eq!(call.end(), Err(FrameRefusal::OutOfOrder));
    call.cancel(AskPosition(0)).unwrap();
    assert_eq!(call.end().unwrap().payload(), br#"{"answered":2}"#);
}

#[test]
fn con_32_3_a_cancelled_ask_gets_nothing_more_and_gives_its_place_back() {
    let refused = FrameRefusal::OutOfOrder;
    let mut call = call_with_open(6, 4);
    let (open, waits, answered) = (AskPosition(0), AskPosition(4), AskPosition(5));
    call.result(answered, &whole("a")).unwrap();
    assert_eq!(call.cancel(answered), Err(refused));
    assert_eq!(call.cancel(AskPosition(6)), Err(FrameRefusal::UnknownAsk));
    call.cancel(open).unwrap();
    assert_eq!(call.cancel(open), Err(refused));
    assert_eq!(call.rows(open, vec![1]), Err(refused));
    assert_eq!(call.tail(open, &failed()), Err(refused));
    assert_eq!(call.head(open, &head("a")), Err(refused));
    call.head(waits, &head("a")).unwrap();
    for ask in 1..=4 {
        call.cancel(AskPosition(ask)).unwrap();
    }
    call.end().unwrap();
    assert_eq!(call.cancel(open), Err(refused));
}

#[test]
fn con_9_16_a_call_has_at_most_120_asks() {
    assert!(CallFrames::new(120).is_some());
    assert!(CallFrames::new(121).is_none());
}
