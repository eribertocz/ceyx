//! The monthly verification (STO-11.6, CON-53.3, CON-53.4) and the settings of the turns.

use ceyx_configuration::{Registry, read};

use super::{Server, settings};
use crate::settings::{CleaningBy, MaintenanceSettings};
use crate::verification::{Verified, last_damaged};

#[tokio::test]
async fn sto_11_6_con_53_3_case_23_a_verification_finds_the_damaged_objects_and_health_reads_them()
{
    let server = Server::new().await;
    assert_eq!(last_damaged(server.store).await.unwrap(), None);
    server.store.put(
        &format!("content/{}/0", "11".repeat(32)),
        b"not its digest".to_vec(),
    );
    server.store.put(
        &format!("content/{}/0", "22".repeat(32)),
        b"nor this one".to_vec(),
    );
    let turns = server.turns(settings());
    assert_eq!(turns.verification_turn().await.unwrap(), Verified::Done(2));
    assert_eq!(last_damaged(server.store).await.unwrap(), Some(2));
    assert_eq!(server.store.names("content/").len(), 2);
    server.advance_hours(29 * 24);
    assert_eq!(turns.verification_turn().await.unwrap(), Verified::NotDue);
    server.advance_hours(2 * 24);
    assert_eq!(turns.verification_turn().await.unwrap(), Verified::Done(2));
}

#[test]
fn sto_9_9_the_settings_are_the_defaults_of_the_configuration() {
    let folder = if cfg!(windows) {
        "'C:\\srv\\ceyx'"
    } else {
        "'/srv/ceyx'"
    };
    let text = format!(
        "[storage]\nfolder = {folder}\n\n[server]\naddress = \"https://ceyx.example.com\"\n\
         tls_certificate = {{ file = \"/run/ceyx/certificate.pem\" }}\n\
         tls_key = {{ file = \"/run/ceyx/key.pem\" }}\n\n[identity]\n\
         issuer = \"https://id.example.com\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"CEYX_CLIENT_SECRET\" }}\n\n[keys]\n\
         sessions = [{{ env = \"CEYX_SESSION_KEY\" }}]\n\
         signing = [{{ file = \"/run/ceyx/signing.pem\" }}]\n\n[accipiter]\n\
         resource = \"https://accipiter.example.com\"\n"
    );
    let configuration = read(&text, &Registry::installation_0_3_0()).unwrap();
    let read = MaintenanceSettings::read(&configuration).unwrap();
    assert_eq!(read, settings());
    assert_eq!(read.cleaning, CleaningBy::Server);
}
