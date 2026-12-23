//! `ceyx.installation` and `GET /installation` (CON-43.1, CON-43.2).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, read_document,
};
use ceyx_contracts::generated::{InstallationDocument, read_installation};
use ceyx_http_server::{Caching, Reply, ReplyBody, Status};

use super::support::{
    DEVELOPMENT_SERVER, PUBLIC_SERVER, brand_color, dark_logo, door, get, identity_of, light_logo,
    values,
};
use crate::Brand;
use crate::installation::installation_bytes;

/// The reply of `GET /installation` whose document is `document`.
fn served(document: &str) -> Reply {
    Reply::new(Status::Ok, ReplyBody::Json(document.as_bytes().to_vec()))
        .with_caching(Caching::Revalidate)
}

/// The document `bytes`, read strictly with the schema of `ceyx.installation`.
fn read(bytes: &[u8]) -> InstallationDocument {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(65_536).unwrap(),
        depth: MaxDepth::new(8).unwrap(),
    };
    let document = read_document(
        bytes,
        ContractName::from_name("ceyx.installation").unwrap(),
        &[ContractVersion::parse("1.0.0").unwrap()],
        limits,
        &ceyx_text::normalization::is_nfc,
    )
    .unwrap();
    read_installation(&document).unwrap()
}

#[test]
fn con_43_1_con_43_2_installation_with_name_light_logo_and_help() {
    let light = light_logo();
    let more = format!(
        "{PUBLIC_SERVER}\n[brand]\nname = \"Invented Company\"\n\n\
         [help]\naddress = \"https://help.example.com\"\n"
    );
    let door = door(Brand::new(Some(&light), None, None), &more);
    let identity = identity_of(light.file());
    let document = format!(
        "{{\"contract\":\"ceyx.installation\",\"contract_version\":\"1.0.0\",\
         \"development\":false,\"help\":\"https://help.example.com\",\"language\":\"es\",\
         \"locale\":\"es-ES\",\"logo_light\":\"/brand/{identity}\",\"name\":\"Invented Company\"}}"
    );
    assert_eq!(get(&door, "/installation", &[]), served(&document));
    let cookie = [("Cookie", "__Host-Http-ceyx-session=invented")];
    assert_eq!(get(&door, "/installation", &cookie), served(&document));
}

#[test]
fn con_43_2_installation_with_no_table_brand() {
    let door = door(Brand::none(), PUBLIC_SERVER);
    let document = "{\"contract\":\"ceyx.installation\",\"contract_version\":\"1.0.0\",\
                    \"development\":false,\"language\":\"es\",\"locale\":\"es-ES\"}";
    assert_eq!(get(&door, "/installation", &[]), served(document));
}

#[test]
fn con_43_2_the_scale_and_both_logos_of_a_whole_brand() {
    let (light, dark) = (light_logo(), dark_logo());
    let brand = Brand::new(Some(&light), Some(&dark), Some(brand_color()));
    let more = format!("{PUBLIC_SERVER}\n[language]\ndefault = \"en\"\nlocale = \"en-GB\"\n");
    let document = read(&installation_bytes(&values(&more), &brand));
    let scale: Vec<String> = ceyx_configuration::brand::brand_scale(brand_color())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(scale.len(), 9);
    assert_eq!(document.scale, Some(scale));
    assert_eq!(
        document.logo_light,
        Some(format!("/brand/{}", identity_of(light.file())))
    );
    assert_eq!(
        document.logo_dark,
        Some(format!("/brand/{}", identity_of(dark.file())))
    );
    assert_eq!(document.name, None);
    assert_eq!(document.help, None);
    assert_eq!(document.language.as_str(), "en");
    assert_eq!(document.locale.as_str(), "en-GB");
    assert!(!document.development);
}

/// The document of a server with the issuer entries `more` after the first.
fn with_entries(more: &str) -> Vec<u8> {
    let values = values(&format!("{PUBLIC_SERVER}\n{more}"));
    installation_bytes(&values, &Brand::none())
}

#[test]
fn rel_5_8_test_case_29_the_issuers_are_named_in_order_with_no_address_only_when_several() {
    assert_eq!(read(&with_entries("")).issuers, None);
    let long = format!("{}.example.org", "a".repeat(63));
    let bytes = with_entries(&format!(
        "[[identity.issuers]]\nid = \"partner\"\nname = \"Example Partner\"\n\
         issuer = \"https://sign-in.example.net/realms/a\"\nclient_id = \"ceyx\"\n\
         client_secret = {{ env = \"PARTNER\" }}\n\n\
         [[identity.issuers]]\nid = \"long\"\nissuer = \"https://{long}/realm\"\n\
         client_id = \"ceyx\"\nclient_secret = {{ env = \"LONG\" }}\n"
    ));
    let issuers = read(&bytes).issuers.unwrap();
    let listed: Vec<(&str, &str)> = issuers
        .iter()
        .map(|issuer| (issuer.id.as_str(), issuer.name.as_str()))
        .collect();
    let expected = [
        ("people", "id.example.com"),
        ("partner", "Example Partner"),
        ("long", long.as_str()),
    ];
    assert_eq!(listed, expected);
    let text = String::from_utf8(bytes).unwrap();
    assert!(
        !text.contains("https://") && !text.contains("sign-in.example.net"),
        "{text}"
    );
}

#[test]
fn con_43_2_adm_8_8_development_is_the_setting_of_the_server() {
    let document = read(&installation_bytes(
        &values(DEVELOPMENT_SERVER),
        &Brand::none(),
    ));
    assert!(document.development);
    assert_eq!(document.contract_version, "1.0.0");
}
