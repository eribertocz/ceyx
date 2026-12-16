//! `request_cookie` of HTTP server: the cookie reader, over every `Cookie` line of a request.
//! The input is the values of the lines, one per line feed.
#![no_main]

use ceyx_http_server::{CookieName, RequestHead, request_cookie};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let head = RequestHead {
        method: "GET".to_owned(),
        target: "/".to_owned(),
        headers: input
            .split(|byte| *byte == b'\n')
            .map(|value| ("Cookie".to_owned(), value.to_vec()))
            .collect(),
    };
    for name in [CookieName::Session, CookieName::SignInAttempt] {
        let _ = request_cookie(&head, name);
    }
});
