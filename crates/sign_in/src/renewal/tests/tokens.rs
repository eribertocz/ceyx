//! Invented ID tokens of a renewal (TST-1.5), signed with the Ed25519 key of RFC 8037, appendix
//! A.1: issuer `https://login.example.invalid/tenant`, `aud` `ceyx-web`, `iat` 240 seconds and
//! `exp` 600 seconds after the instant the session is signed in at, no `nonce`.

/// The person of the session, groups `everyone` and `bi-authors`.
pub(super) const RENEWED: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6ImNleXgtd2Vi\
IiwiZXhwIjoxODAwMDAwNjAwLCJpYXQiOjE4MDAwMDAyNDAsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1dGhv\
cnMiXX0.H2eJPWhc8q62I9mJzEzAb9tueE4s94yGQ2IT5S1iKLPLjyJgQUZLWOjnAeGlnl50Gd1B4CR6yJXJT8gk\
sfKXBg";

/// The person of the session, group `everyone` only.
pub(super) const RENEWED_READER: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6ImNleXgtd2Vi\
IiwiZXhwIjoxODAwMDAwNjAwLCJpYXQiOjE4MDAwMDAyNDAsImdyb3VwcyI6WyJldmVyeW9uZSJdfQ.JUQyuoi6o\
-WT-pwfmmqsQUqSTDRH8zvrggMSlcTuh9KIDrlplbe4TyU4dI3VNJ5hW356xOXxb6SVjIZbArR6BQ";

/// The person of the session, group `former-staff` only, which gives no role.
pub(super) const RENEWED_NO_GROUP: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6ImNleXgtd2Vi\
IiwiZXhwIjoxODAwMDAwNjAwLCJpYXQiOjE4MDAwMDAyNDAsImdyb3VwcyI6WyJmb3JtZXItc3RhZmYiXX0.atd0\
pXJGoQkQPWkg_GA7-STAG-KENDGzdcUdnGW3Bkk6XDgox3Z6BpIDozpo50tWVKO8e00-nkx8nhof00cOBw";

/// Another person: `sub` `a1b2c3d4-person-0003`, groups `everyone` and `bi-authors`.
pub(super) const RENEWED_OTHER_SUBJECT: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMyIsImF1ZCI6ImNleXgtd2Vi\
IiwiZXhwIjoxODAwMDAwNjAwLCJpYXQiOjE4MDAwMDAyNDAsImdyb3VwcyI6WyJldmVyeW9uZSIsImJpLWF1dGhv\
cnMiXX0.QxMgaJCjcLlJ73w0o1axgW6pY5ZhN0U8Jdbl1ZiFPXKqs8hhcjUVVrKDOj6wFPc6kiU5EwD1qJ6rk8do\
F_FcAw";

/// The person of the session, without the groups claim.
pub(super) const RENEWED_WITHOUT_GROUPS: &str = "\
eyJhbGciOiJFZERTQSIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJpc3MiOiJodHRwczovL2xvZ2luLmV4\
YW1wbGUuaW52YWxpZC90ZW5hbnQiLCJzdWIiOiJhMWIyYzNkNC1wZXJzb24tMDAwMiIsImF1ZCI6ImNleXgtd2Vi\
IiwiZXhwIjoxODAwMDAwNjAwLCJpYXQiOjE4MDAwMDAyNDB9.GWR8V9MtGz_9gC6eXoPhduy6zUowS3OFhZjzG7p\
_kF7dq03u7MTuteqX-VDbiicAOLcg0iWVM93wMMNlQQu6Bw";
