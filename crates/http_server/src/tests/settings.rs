//! The settings of a server from the configuration (CFG-2): its listening address, its own
//! origin, the proxies it trusts and its TLS (ADM-8.3).

use std::path::Path;

use ceyx_configuration::{Configuration, Registry, SecretSource, Secrets, read, read_secrets};

use super::pki::{AUTHORITY, CERTIFICATE, KEY, OTHER_KEY};
use super::serving::connect;
use crate::{Server, ServerParts, ServerSettings, TrustedProxies, listen};

/// The secrets of the tests, by file and variable.
struct TestSecrets {
    /// The key file.
    key: &'static str,
}

impl SecretSource for TestSecrets {
    fn read_file(&self, path: &Path) -> Option<Vec<u8>> {
        match path.to_str()? {
            "/run/ceyx/certificate.pem" => Some(format!("{CERTIFICATE}{AUTHORITY}").into_bytes()),
            "/run/ceyx/key.pem" => Some(self.key.as_bytes().to_vec()),
            _ => None,
        }
    }

    fn read_variable(&self, name: &str) -> Option<String> {
        match name {
            "CEYX_CLIENT_SECRET" => Some("an invented secret".to_owned()),
            "CEYX_SESSION_KEY" | "CEYX_SIGNING_KEY" => Some("ab".repeat(32)),
            _ => None,
        }
    }
}

/// A valid file of 0.4.0 whose table `server` holds `server`.
fn file(server: &str) -> String {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    format!(
        "[storage]\nfolder = {folder}\n\n[server]\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n{server}\n\n\
         [[identity.issuers]]\nid = \"people\"\nissuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n\
         [keys]\nsessions = {{ env = \"CEYX_SESSION_KEY\" }}\n\
         signing = {{ env = \"CEYX_SIGNING_KEY\" }}\n\n\
         [accipiter]\naddress = \"https://accipiter.example.com\"\n"
    )
}

/// The configuration of `server` and its secrets, whose key is `key`.
fn configured(server: &str, key: &'static str) -> (Configuration, Secrets) {
    let configuration = read(&file(server), &Registry::installation_0_4_0()).unwrap();
    let secrets = read_secrets(&configuration, &TestSecrets { key }).unwrap();
    (configuration, secrets)
}

#[test]
fn adm_8_3_outside_development_a_public_address_that_is_not_https_does_not_start() {
    let refused = read(
        &file("address = \"http://ceyx.example.com\""),
        &Registry::installation_0_4_0(),
    );
    assert!(refused.is_err());
    let development = "address = \"http://localhost:8443\"\ndevelopment = true";
    let (configuration, secrets) = configured(development, KEY);
    let settings = ServerSettings::new(&configuration, &secrets).unwrap();
    assert_eq!(settings.own_origin, "http://localhost:8443");
}

#[test]
fn rel_3_1_adm_8_3_the_settings_of_the_table_server() {
    let server = "address = \"https://Ceyx.Example.com:443\"\n\
                  listen_address = \"::1\"\nlisten_port = 9443\n\
                  trusted_proxies = [\"10.0.0.0/8\", \"2001:db8::1\"]";
    let (configuration, secrets) = configured(server, KEY);
    let settings = ServerSettings::new(&configuration, &secrets).unwrap();
    assert_eq!(settings.listen, "[::1]:9443".parse().unwrap());
    assert_eq!(settings.own_origin, "https://ceyx.example.com");
    let expected = TrustedProxies::new(["10.0.0.0/8", "2001:db8::1"]).unwrap();
    assert_eq!(settings.trusted_proxies, expected);
    let (configuration, secrets) = configured("address = \"https://ceyx.example.com:8443\"", KEY);
    let settings = ServerSettings::new(&configuration, &secrets).unwrap();
    assert_eq!(settings.listen, "127.0.0.1:8443".parse().unwrap());
    assert_eq!(settings.own_origin, "https://ceyx.example.com:8443");
    assert_eq!(settings.trusted_proxies, TrustedProxies::default());
}

#[test]
fn adm_8_3_a_key_that_is_not_the_key_of_the_certificate_makes_no_server() {
    let (configuration, secrets) = configured("address = \"https://ceyx.example.com\"", OTHER_KEY);
    let refused = ServerSettings::new(&configuration, &secrets).unwrap_err();
    assert_eq!(refused.code_text(), "CYX_INTERNAL");
}

#[tokio::test]
async fn adm_8_3_the_older_tls_only_when_the_configuration_says_so() {
    use tokio_rustls::rustls::version::TLS12;
    for (line, accepted) in [
        ("", false),
        ("tls_1_2 = false", false),
        ("tls_1_2 = true", true),
    ] {
        let server = format!("address = \"https://ceyx.example.com\"\n{line}");
        let (configuration, secrets) = configured(&server, KEY);
        let settings = ServerSettings::new(&configuration, &secrets).unwrap();
        let listener = listen("127.0.0.1:0".parse().unwrap()).await.unwrap();
        let address = listener.local_addr().unwrap();
        let parts = ServerParts {
            table: super::serving::serving_table(),
            handler: std::sync::Arc::new(super::serving::TestHandler::default()),
            clock: std::sync::Arc::new(ceyx_clock_and_randomness::SystemClock),
            randomness: std::sync::Arc::new(ceyx_clock_and_randomness::ScriptedRandomness::new(
                vec![],
            )),
            metrics: ceyx_telemetry::Metrics::disabled(),
            tracer: ceyx_telemetry::RequestTracer::disabled(),
        };
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        tokio::spawn(Server::new(settings, parts).serve(listener, async {
            let _ = stopped.await;
        }));
        assert_eq!(
            connect(address, &[&TLS12], &[]).await.is_ok(),
            accepted,
            "{line}"
        );
        stop.send(()).unwrap();
    }
}
