//! `obtain_first_credentials` of the S3 store, with the source `instance` at a container
//! endpoint: the reader of the answer of the role endpoint and of its expiry (STO-4.19,
//! STO-4.21). The input is the body of an answer 200.
#![no_main]

use ceyx_fuzz::{Answer, store, with_neighbor};
use ceyx_storage::store::{CredentialSource, InstanceRole};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let answer = Answer {
        status: 200,
        headers: vec![("content-type", b"application/json".to_vec())],
        body: input.to_vec(),
    };
    with_neighbor(&answer, |endpoint, http| async move {
        let address = format!("{endpoint}/credentials");
        let source = InstanceRole::from_environment(&|variable| {
            (variable == "AWS_CONTAINER_CREDENTIALS_FULL_URI").then(|| address.clone())
        });
        if let Some(store) = store(&endpoint, CredentialSource::InstanceRole(source), http) {
            let _ = store.obtain_first_credentials().await;
        }
    });
});
