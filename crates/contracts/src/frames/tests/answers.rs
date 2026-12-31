//! What each frame says of its answer (CON-10.2, CON-10.7, CON-13.10).

use super::super::{AskPosition, CallFrames, FrameRefusal, ResultTail, StreamPart, StreamState};
use super::{
    call_with_open, column, error, failed, failed_query, head, integer, partial, text_of, verified,
    whole,
};
use crate::document::{
    AccipiterValue, ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes,
    Node, canonical_bytes, read_document, read_json_object,
};
use crate::generated::{
    ErrorClass, PanelResultCardPart, PanelResultCardPartRole, PanelResultDocument,
    PanelResultFallback, PanelResultFallbackReason, PanelResultFallbackType, PanelResultPart,
    PanelResultThen, PanelResultThenStatus, read_panel_result, write_error,
};

/// The names of the members of the object `text`, in their order.
fn members(text: &str) -> Vec<String> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1024 * 1024).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let Node::Object(members) = read_json_object(text.as_bytes(), limits).unwrap() else {
        panic!("an object");
    };
    members.into_iter().map(|(name, _)| name).collect()
}

#[test]
fn con_10_7_a_result_is_a_whole_document_of_its_contract() {
    let document = whole("a");
    let frame = CallFrames::new(1)
        .unwrap()
        .result(AskPosition(0), &document);
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(1024 * 1024).unwrap(),
        depth: MaxDepth::new(32).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        frame.unwrap()[0].payload(),
        ContractName::PanelResult,
        &versions,
        limits,
        &|_| true,
    );
    assert_eq!(read_panel_result(&read.unwrap()).unwrap(), document);
}

#[test]
fn con_10_16_a_head_has_its_seven_members_and_no_other() {
    let frames = CallFrames::new(1)
        .unwrap()
        .head(AskPosition(0), &head("a1"));
    let names = [
        "ask",
        "columns",
        "contract",
        "contract_version",
        "panel",
        "part",
        "sequence",
    ];
    assert_eq!(members(text_of(&frames.unwrap())), names);
}

/// The names of the members a verified tail always has, and `more`, in order.
fn with(more: &[&'static str]) -> Vec<&'static str> {
    let required = [
        "confidence",
        "notices",
        "receipts",
        "state",
        "timing",
        "verdict",
    ];
    let mut names = [required.as_slice(), more].concat();
    names.sort_unstable();
    names
}

#[test]
fn con_10_17_con_10_8_a_verified_tail_has_its_members_by_its_state() {
    let tail_of = |tail| {
        let tail = ResultTail::Verified(Box::new(tail));
        let frames = call_with_open(1, 1).tail(AskPosition(0), &tail);
        text_of(&frames.unwrap()).to_owned()
    };
    let mut nothing = verified();
    nothing.state = StreamState::NoResults;
    nothing.calculated = None;
    nothing.data_as_of = None;
    nothing.more = None;
    assert_eq!(members(&tail_of(nothing)), with(&[]));
    let mut other = partial();
    other.fallback = Some(PanelResultFallback {
        count: None,
        limit: None,
        reason: PanelResultFallbackReason::TooManyRowsToCalculate,
        r#type: PanelResultFallbackType::Table,
    });
    other.then = Some(PanelResultThen {
        confidence: None,
        data_as_of: None,
        notices: None,
        pairs: None,
        publication: None,
        receipts: None,
        rows: None,
        status: PanelResultThenStatus::SamePublication,
    });
    let names = with(&["data_as_of", "fallback", "partial", "then"]);
    assert_eq!(members(&tail_of(other)), names);
    let ready = tail_of(verified());
    assert_eq!(members(&ready), with(&["calculated", "data_as_of", "more"]));
    assert!(ready.ends_with(r#""verdict":"verified"}"#), "{ready}");
}

#[test]
fn con_13_10_con_10_17_a_failed_tail_has_its_error_whole_its_times_and_nothing_else() {
    let frame = call_with_open(1, 1).tail(AskPosition(0), &failed());
    let expected = error("CYX_RCT_INVALID", ErrorClass::ReceiptInvalid);
    let expected = String::from_utf8(canonical_bytes(&write_error(&expected))).unwrap();
    assert_eq!(
        text_of(&frame.unwrap()),
        format!(
            "{{\"error\":{expected},\"timing\":{{\"ceyx_ms\":12,\"waited_ms\":240}},\
             \"verdict\":\"failed\"}}"
        )
    );
}

#[test]
fn con_10_16_every_part_but_the_members_of_a_filter_may_travel_as_a_stream() {
    for (part, name) in [
        (StreamPart::Values, "values"),
        (StreamPart::Totals, "totals"),
        (StreamPart::Headers, "headers"),
        (StreamPart::Block, "block"),
        (StreamPart::Level, "level"),
        (StreamPart::Count, "count"),
        (StreamPart::DetailWindow, "detail_window"),
    ] {
        assert_eq!(PanelResultPart::from(part).as_str(), name);
    }
}

#[test]
fn con_10_17_a_tail_without_a_receipt_or_partial_without_a_failed_query_is_refused() {
    let tail_of = |receipts: usize, state| {
        let mut tail = verified();
        tail.receipts = vec![tail.receipts[0].clone(); receipts];
        tail.state = state;
        let tail = ResultTail::Verified(Box::new(tail));
        let mut call = call_with_open(1, 1);
        let written = call.tail(AskPosition(0), &tail).map(|_| ());
        assert!(written.is_ok() || call.tail(AskPosition(0), &failed()).is_ok());
        written
    };
    let failing = |count| StreamState::Partial(vec![failed_query(); count]);
    for (receipts, state) in [
        (1, StreamState::Ready),
        (11, StreamState::NoResults),
        (1, failing(1)),
        (1, failing(11)),
    ] {
        assert_eq!(tail_of(receipts, state), Ok(()));
    }
    for (receipts, state) in [
        (0, StreamState::Ready),
        (12, StreamState::NoResults),
        (1, failing(0)),
        (1, failing(12)),
    ] {
        assert_eq!(tail_of(receipts, state), Err(FrameRefusal::NotAnAnswer));
    }
}

#[test]
fn con_10_15_con_10_19_a_row_of_an_answer_or_of_a_part_has_one_cell_for_each_of_its_columns() {
    let text = |text: &str| AccipiterValue::Text(text.to_owned());
    let part = |rows| PanelResultCardPart {
        columns: vec![column("order_month", 0, false), column("sales_1", 1, true)],
        receipt: integer(0),
        role: PanelResultCardPartRole::Trend,
        rows,
    };
    let result = |change: &dyn Fn(&mut PanelResultDocument)| {
        let mut document = whole("a1");
        change(&mut document);
        let mut call = CallFrames::new(1).unwrap();
        call.result(AskPosition(0), &document).map(drop)
    };
    let month = vec![text("2026-11-01"), text("1.00")];
    let whole_part = part(vec![month.clone(), month.clone()]);
    let parts = vec![whole_part.clone(), part(Vec::new())];
    assert_eq!(
        result(&|document| document.parts = Some(parts.clone())),
        Ok(())
    );
    let refused = Err(FrameRefusal::NotAnAnswer);
    let short = vec![whole_part, part(vec![month, vec![text("2026-12-01")]])];
    assert_eq!(
        result(&|document| document.parts = Some(short.clone())),
        refused
    );
    let short = vec![vec![text("North")]];
    assert_eq!(
        result(&|document| document.rows = Some(short.clone())),
        refused
    );
    let calculated = verified().calculated;
    assert_eq!(
        result(&|document| document.calculated.clone_from(&calculated)),
        refused
    );
}

#[test]
fn con_10_12_con_10_15_a_row_of_then_has_one_cell_for_each_column_of_the_value() {
    let result = |cells: usize| {
        let mut document = whole("a1");
        let columns = document.columns.as_ref().map_or(0, Vec::len);
        let value = AccipiterValue::Text("1.00".to_owned());
        document.then = Some(PanelResultThen {
            confidence: None,
            data_as_of: None,
            notices: None,
            pairs: None,
            publication: None,
            receipts: None,
            rows: Some(vec![vec![value; columns + cells]]),
            status: PanelResultThenStatus::Paired,
        });
        let mut call = CallFrames::new(1).unwrap();
        call.result(AskPosition(0), &document).map(drop)
    };
    assert_eq!(result(0), Ok(()));
    assert_eq!(result(1), Err(FrameRefusal::NotAnAnswer));
}

#[test]
fn con_10_3_a_tail_shows_no_value_when_printed() {
    let mut tail = verified();
    if let Some(calculated) = &mut tail.calculated {
        calculated[0].label = "MARKED".to_owned();
    }
    let printed = format!("{:?}", ResultTail::Verified(Box::new(tail)));
    let expected = "Verified(VerifiedTail { state: Ready, receipts: 1, .. })";
    assert_eq!(printed, expected);
}
