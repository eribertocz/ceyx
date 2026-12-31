//! The frames of a call, as the server writes them.

mod answers;
mod order;
mod same_bytes;
mod wire;

use crate::document::{AccipiterValue, Identifier, SafeInteger};
use crate::generated::{
    ErrorClass, ErrorContract, ErrorDocument, ErrorSource, Instant, PanelResultCalculatedColumn,
    PanelResultCalculatedColumnKind, PanelResultCalculatedValue,
    PanelResultCalculatedValueNotComputed, PanelResultColumn, PanelResultColumnPrecision,
    PanelResultColumnType, PanelResultConfidence, PanelResultContract, PanelResultDocument,
    PanelResultFailedQuery, PanelResultFailedQueryRole, PanelResultItem, PanelResultMore,
    PanelResultNoticesItem, PanelResultPart, PanelResultReceipt, PanelResultReceiptRole,
    PanelResultState, PanelResultTiming, Uuid,
};

use super::{
    AskPosition, CallFrames, Frame, ResultHead, ResultTail, StreamPart, StreamState, VerifiedTail,
};

/// The integer `value`.
fn integer(value: i64) -> SafeInteger {
    SafeInteger::new(value).unwrap()
}

/// The times of every invented answer.
fn timing() -> PanelResultTiming {
    PanelResultTiming {
        ceyx_ms: integer(12),
        waited_ms: integer(240),
    }
}

/// A column named `name`: a text, or a decimal of 18 digits, 2 of them decimals.
fn column(name: &str, position: i64, is_decimal: bool) -> PanelResultColumn {
    PanelResultColumn {
        bits: None,
        element: None,
        item: PanelResultItem {
            place: "values".to_owned(),
            position: integer(position),
        },
        label: name.to_owned(),
        name: name.to_owned(),
        nullable: is_decimal,
        precision: is_decimal.then(|| PanelResultColumnPrecision::Integer(integer(18))),
        scale: is_decimal.then(|| integer(2)),
        signed: None,
        r#type: if is_decimal {
            PanelResultColumnType::Decimal
        } else {
            PanelResultColumnType::Text
        },
        unit: is_decimal.then(|| "USD".to_owned()),
        with_time_zone: None,
    }
}

/// A receipt, invented.
fn receipt() -> PanelResultReceipt {
    PanelResultReceipt {
        from_cache: false,
        id: "r1".to_owned(),
        receipt: "a.b.c".to_owned(),
        role: PanelResultReceiptRole::Values,
    }
}

/// An error of Ceyx of `code`.
fn error(code: &str, class: ErrorClass) -> ErrorDocument {
    ErrorDocument {
        accepted: None,
        available_in: None,
        class,
        code: code.to_owned(),
        contract: ErrorContract::CeyxError,
        contract_version: "1.0.0".to_owned(),
        findings: None,
        findings_omitted: None,
        limit: None,
        location: None,
        message: "Invented.".to_owned(),
        request_id: Uuid::parse("01938f2a-5b6c-7d8e-9f01-23456789abcd").unwrap(),
        retried: None,
        retry_after_seconds: None,
        source: ErrorSource::Ceyx,
        upstream: None,
    }
}

/// A whole answer of two rows, one of them with `null`.
fn whole(ask: &str) -> PanelResultDocument {
    let text = |text: &str| AccipiterValue::Text(text.to_owned());
    PanelResultDocument {
        ask: ask.to_owned(),
        calculated: None,
        columns: Some(vec![column("region", 0, false), column("sales", 1, true)]),
        confidence: Some(PanelResultConfidence::Verifiable),
        contract: PanelResultContract::CeyxPanelResult,
        contract_version: "1.0.0".to_owned(),
        data_as_of: Instant::parse("2026-11-28T05:40:00Z"),
        error: None,
        fallback: None,
        filter: None,
        members: None,
        more: None,
        not_current: None,
        notices: Some(Vec::new()),
        panel: Identifier::parse("sales"),
        part: PanelResultPart::Values,
        partial: None,
        parts: None,
        receipts: Some(vec![receipt()]),
        rows: Some(vec![
            vec![text("Málaga"), text("12.50")],
            vec![text("North"), AccipiterValue::Null],
        ]),
        sequence: integer(3),
        state: PanelResultState::Ready,
        then: None,
        timing: timing(),
        waiting_for: None,
    }
}

/// The start of a stream.
fn head(ask: &str) -> ResultHead {
    ResultHead {
        ask: ask.to_owned(),
        panel: Identifier::parse("sales").unwrap(),
        part: StreamPart::Block,
        sequence: integer(4),
        columns: vec![column("region", 0, false), column("sales", 1, true)],
    }
}

/// The end of a stream whose receipt was verified.
fn verified() -> VerifiedTail {
    VerifiedTail {
        state: StreamState::Ready,
        receipts: vec![receipt()],
        data_as_of: Instant::parse("2026-11-28T05:40:00Z"),
        confidence: PanelResultConfidence::VerifiableWithWarnings,
        notices: vec![PanelResultNoticesItem::LiveTables],
        calculated: Some(vec![PanelResultCalculatedColumn {
            kind: PanelResultCalculatedColumnKind::Rank,
            label: "Rank".to_owned(),
            name: "rank".to_owned(),
            of: vec!["sales".to_owned()],
            values: vec![PanelResultCalculatedValue {
                not_computed: Some(PanelResultCalculatedValueNotComputed::NoBasis),
                value: None,
            }],
        }]),
        fallback: None,
        more: Some(PanelResultMore {
            after: None,
            remain: false,
            total: Some(integer(1)),
        }),
        then: None,
        timing: timing(),
    }
}

/// A query that took too long.
fn failed_query() -> PanelResultFailedQuery {
    PanelResultFailedQuery {
        error: Box::new(error("CYX_ADM_CALL_TIMEOUT", ErrorClass::Timeout)),
        item: None,
        role: PanelResultFailedQueryRole::Comparison,
    }
}

/// The end of a stream of which another query failed.
fn partial() -> VerifiedTail {
    VerifiedTail {
        state: StreamState::Partial(vec![failed_query()]),
        calculated: None,
        more: None,
        ..verified()
    }
}

/// The end of a stream whose receipt does not hold.
fn failed() -> ResultTail {
    ResultTail::Failed {
        error: Box::new(error("CYX_RCT_INVALID", ErrorClass::ReceiptInvalid)),
        timing: timing(),
    }
}

/// The payload of the only frame of `frames` as text.
fn text_of(frames: &[Frame]) -> &str {
    assert_eq!(frames.len(), 1);
    std::str::from_utf8(frames[0].payload()).unwrap()
}

/// A call of `asks` asks whose first `open` have an open stream.
fn call_with_open(asks: u32, open: u32) -> CallFrames {
    let mut call = CallFrames::new(asks).unwrap();
    for position in 0..open {
        call.head(AskPosition(position), &head("a")).unwrap();
    }
    call
}
