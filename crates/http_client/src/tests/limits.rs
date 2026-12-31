//! The list of the outbound calls and their limits (PRF-4.6, PRF-4.7, PRF-4.9, PRF-4.13, PRF-4.15,
//! PRF-4.16).

use std::time::Duration;

use crate::{OutboundCall, ResultTimeLimit};

#[test]
fn prf_4_13_every_outbound_call_has_its_row_of_prf_4_1_or_prf_4_14_to_prf_4_16() {
    assert_eq!(OutboundCall::ALL.len(), 12);
    for (index, call) in OutboundCall::ALL.iter().enumerate() {
        assert!(!OutboundCall::ALL[..index].contains(call));
        let expected = match call {
            OutboundCall::StorageRead
            | OutboundCall::StorageCreate
            | OutboundCall::StorageDelete
            | OutboundCall::StorageTokenService
            | OutboundCall::IdentityProvider
            | OutboundCall::TelemetryExport
            | OutboundCall::Accipiter
            | OutboundCall::AccipiterReceiptKeys
            | OutboundCall::AccipiterResult(_) => Duration::from_secs(5),
            OutboundCall::Probe => Duration::from_secs(4),
            OutboundCall::StorageList => Duration::from_secs(10),
            OutboundCall::StorageRoleEndpoint => Duration::from_secs(2),
        };
        assert_eq!(call.time_limit(), expected);
    }
    assert_eq!(
        OutboundCall::ALL,
        [
            OutboundCall::StorageRead,
            OutboundCall::StorageCreate,
            OutboundCall::StorageDelete,
            OutboundCall::StorageList,
            OutboundCall::StorageTokenService,
            OutboundCall::StorageRoleEndpoint,
            OutboundCall::IdentityProvider,
            OutboundCall::TelemetryExport,
            OutboundCall::Probe,
            OutboundCall::Accipiter,
            OutboundCall::AccipiterReceiptKeys,
            OutboundCall::AccipiterResult(ResultTimeLimit::of_lane(Duration::ZERO, Duration::ZERO)),
        ]
    );
}

#[test]
fn prf_4_6_storage_read_create_and_delete_have_five_seconds() {
    assert_eq!(
        OutboundCall::StorageRead.time_limit(),
        Duration::from_secs(5)
    );
    assert_eq!(
        OutboundCall::StorageCreate.time_limit(),
        Duration::from_secs(5)
    );
    assert_eq!(
        OutboundCall::StorageDelete.time_limit(),
        Duration::from_secs(5)
    );
}

#[test]
fn prf_4_7_storage_list_has_ten_seconds() {
    assert_eq!(
        OutboundCall::StorageList.time_limit(),
        Duration::from_secs(10)
    );
}

#[test]
fn prf_4_9_the_identity_provider_has_five_seconds() {
    assert_eq!(
        OutboundCall::IdentityProvider.time_limit(),
        Duration::from_secs(5)
    );
}

#[test]
fn prf_4_14_telemetry_export_has_five_seconds() {
    assert_eq!(
        OutboundCall::TelemetryExport.time_limit(),
        Duration::from_secs(5)
    );
}

#[test]
fn prf_4_15_the_token_service_has_five_seconds() {
    assert_eq!(
        OutboundCall::StorageTokenService.time_limit(),
        Duration::from_secs(5)
    );
}

#[test]
fn prf_4_16_each_call_to_the_role_endpoint_has_two_seconds() {
    assert_eq!(
        OutboundCall::StorageRoleEndpoint.time_limit(),
        Duration::from_secs(2)
    );
}

#[test]
fn prf_4_3_prf_4_8_a_call_to_accipiter_and_the_receipt_keys_have_five_seconds() {
    for call in [OutboundCall::Accipiter, OutboundCall::AccipiterReceiptKeys] {
        assert_eq!(call.time_limit(), Duration::from_secs(5));
    }
}

#[test]
fn prf_4_4_a_result_has_the_times_of_its_lane_and_five_seconds() {
    let limit = ResultTimeLimit::of_lane(Duration::from_secs(30), Duration::from_secs(10));
    let call = OutboundCall::AccipiterResult(limit);
    assert_eq!(call.time_limit(), Duration::from_secs(45));
}
