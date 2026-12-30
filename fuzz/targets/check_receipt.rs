//! `CheckReceipts::check_json` (RCT-2.1 to RCT-2.4), with the input as the receipt itself, or as
//! what a receipt signed by the published key says, by the first byte. The result has a null where
//! none may be, so that no receipt is the one of it: whatever the input, nothing passes.
#![no_main]

use std::sync::Arc;

use ceyx_accipiter_client::{CompactReceipt, JsonResult};
use ceyx_contracts::document::AccipiterValue;
use ceyx_contracts::generated::{PanelResultElement, PanelResultElementType};
use ceyx_fuzz::receipts::{Checking, expected};
use ceyx_receipt_check::CheckReceipts;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let (Some(checking), Some((first, rest))) = (Checking::shared(), input.split_first()) else {
        return;
    };
    let receipt = if first % 2 == 0 {
        String::from_utf8(rest.to_vec()).ok().map(CompactReceipt)
    } else {
        checking.signed(rest)
    };
    let Some(receipt) = receipt else {
        return;
    };
    let result = JsonResult {
        request_id: expected().request_id,
        receipt,
        columns: vec![ceyx_arrow::ResultColumn {
            name: "zone".to_owned(),
            form: PanelResultElement {
                bits: None,
                element: None,
                precision: None,
                scale: None,
                signed: None,
                r#type: PanelResultElementType::Text,
                with_time_zone: None,
            },
            nullable: false,
        }],
        rows: vec![vec![AccipiterValue::Null]],
    };
    let check = checking.checker.check_json(Arc::new(result), expected());
    assert!(checking.runtime.block_on(check).is_err());
});
