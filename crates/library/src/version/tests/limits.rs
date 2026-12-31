//! A dashboard at every limit of its contract, downloaded and imported again (EXP-7.6, CON-2.24;
//! case 32 of export).

use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::generated::{read_dashboard, write_dashboard};

use super::files::{download, members};
use super::{Around, author, catalog, file, import};
use crate::entry::tests::folder;
use crate::folder::tests::World;

/// The most bytes of a dashboard document (CON-2.24).
const DOCUMENT_BYTES: usize = 2_000_000;

/// The images of the dashboard (CON-2.11), and the side of each of the drawn ones: together almost
/// the 16 MB of CON-2.24.
const IMAGES: usize = 50;
const SIDE: u32 = 326;

/// A WebP image of one pixel without loss.
const WEBP: [u8; 34] = [
    0x52, 0x49, 0x46, 0x46, 0x1a, 0, 0, 0, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50, 0x38, 0x4c, 0x0d, 0,
    0, 0, 0x2f, 0, 0, 0, 0x10, 0x07, 0x10, 0x11, 0x11, 0x88, 0x88, 0xfe, 0x07, 0,
];

/// The CRC-32 of `bytes` (ISO 3309).
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xedb8_8320 * (crc & 1))
        })
    })
}

/// The chunk `kind` of a PNG file holding `bytes`.
fn chunk(kind: [u8; 4], bytes: &[u8]) -> Vec<u8> {
    let named = [&kind[..], bytes].concat();
    let length = u32::try_from(bytes.len()).unwrap().to_be_bytes();
    [&length[..], &named, &crc32(&named).to_be_bytes()].concat()
}

/// A PNG image of `side` by `side` pixels that no compression makes smaller, drawn from `seed`.
fn noise(seed: u32, side: u32) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2_654_435_761) | 1;
    let mut pixels = Vec::new();
    for index in 0..side * (side * 3 + 1) {
        if index % (side * 3 + 1) == 0 {
            // The filter of a row: none.
            pixels.push(0);
        } else {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            pixels.push(state.to_le_bytes()[1]);
        }
    }
    let (low, high) = pixels.iter().fold((1_u32, 0_u32), |(low, high), byte| {
        let low = (low + u32::from(*byte)) % 65_521;
        (low, (high + low) % 65_521)
    });
    let mut data = vec![0x78, 0x01];
    let blocks = pixels.chunks(65_535);
    let last = blocks.len() - 1;
    for (index, block) in blocks.enumerate() {
        let length = u16::try_from(block.len()).unwrap();
        data.push(u8::from(index == last));
        data.extend_from_slice(&length.to_le_bytes());
        data.extend_from_slice(&(!length).to_le_bytes());
        data.extend_from_slice(block);
    }
    data.extend_from_slice(&((high << 16) | low).to_be_bytes());
    let length = side.to_be_bytes();
    let header = [&length[..], &length, &[8, 2, 0, 0, 0]].concat();
    [
        b"\x89PNG\r\n\x1a\n".to_vec(),
        chunk(*b"IHDR", &header),
        chunk(*b"IDAT", &data),
        chunk(*b"IEND", b""),
    ]
    .concat()
}

/// `count` objects written by `of`, one after the other.
fn list(count: usize, of: impl Fn(usize) -> String) -> String {
    (0..count).map(of).collect::<Vec<_>>().join(",")
}

/// The image `image` of the dashboard, as it names it.
fn image(image: usize) -> String {
    let (kind, side) = if image == 0 {
        ("webp", 1)
    } else {
        ("png", SIDE)
    };
    format!(
        "{{\"id\":\"i_{image}\",\"hash\":\"sha256:{}\",\"media_type\":\"image/{kind}\",\
         \"width\":{side},\"height\":{side}}}",
        "ab".repeat(32)
    )
}

/// The dashboard of 100 tabs, 1 000 cards, 50 filters, 20 choices, 20 views and 50 images, each card
/// described by `description`.
fn dashboard(description: &str) -> String {
    let field = "{\"reference\":\"STORE.REGION\"}";
    let tabs = list(100, |tab| {
        let placements = list(10, |place| {
            let panel = tab * 10 + place;
            format!(
                "{{\"panel\":\"p_{panel}\",\"column\":1,\"columns\":4,\"row\":{},\"rows\":4}}",
                place * 4 + 1
            )
        });
        format!("{{\"id\":\"t_{tab}\",\"name\":\"Tab {tab}\",\"placements\":[{placements}]}}")
    });
    let panels = list(1_000, |panel| {
        format!(
            "{{\"contract\":\"ceyx.panel\",\"contract_version\":\"1.0.0\",\"id\":\"p_{panel}\",\
             \"type\":\"kpi\",\"title\":\"Card {panel}\",\"description\":\"{description}\",\
             \"data\":{{\"places\":{{\"value\":[{{\"metric\":{{\"reference\":\"SALES\"}}}}]}}}}}}"
        )
    });
    let filters = list(50, |filter| {
        format!(
            "{{\"id\":\"f_{filter}\",\"fields\":[{field}],\"control\":\"list\",\
             \"scope\":{{\"level\":\"dashboard\"}}}}"
        )
    });
    let choices = list(20, |choice| {
        let option = "{\"item\":{\"reference\":\"SALES\"}}";
        format!(
            "{{\"id\":\"c_{choice}\",\"label\":\"Metric\",\"kind\":\"metric\",\"default\":0,\
             \"options\":[{option},{option}],\
             \"targets\":[{{\"panel\":\"p_1\",\"place\":\"value\",\"position\":0}}]}}"
        )
    });
    let views = list(20, |view| {
        format!("{{\"id\":\"v_{view}\",\"name\":\"View {view}\",\"state\":{{}}}}")
    });
    format!(
        "{{\"contract\":\"ceyx.dashboard\",\"contract_version\":\"1.0.0\",\
         \"id\":\"e_{}\",\"name\":\"Everything\",\"language\":\"en\",\"design_defaults\":1,\
         \"structure\":[{}],\"tabs\":[{tabs}],\"panels\":[{panels}],\"filters\":[{filters}],\
         \"choices\":[{choices}],\"views\":[{views}],\"images\":[{}]}}",
        "0".repeat(32),
        list(100, |tab| format!("{{\"tab\":\"t_{tab}\"}}")),
        list(IMAGES, image)
    )
}

/// The canonical bytes of the dashboard `text`.
fn canonical(text: &str) -> Vec<u8> {
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(4_000_000).unwrap(),
        depth: MaxDepth::new(24).unwrap(),
    };
    let versions = [ContractVersion::parse("1.0.0").unwrap()];
    let read = read_document(
        text.as_bytes(),
        ContractName::Dashboard,
        &versions,
        limits,
        &|_| true,
    );
    canonical_bytes(&write_dashboard(&read_dashboard(&read.unwrap()).unwrap()))
}

#[tokio::test]
async fn exp_7_6_exp_7_11_case_32_a_dashboard_at_every_limit_comes_in_again_and_is_equal() {
    let world = World::new().await;
    let sales = folder(&world, "Sales", &[("sales", ceyx_roles::Level::Edit)]).await;
    // The descriptions fill the document to its last thousand bytes.
    let free = DOCUMENT_BYTES - canonical(&dashboard("")).len();
    let whole = canonical(&dashboard(&"d".repeat(free / 1_000)));
    assert!((DOCUMENT_BYTES - 1_000..=DOCUMENT_BYTES).contains(&whole.len()));
    let images: Vec<(String, Vec<u8>)> = (0..IMAGES)
        .map(|image| {
            let bytes = match image {
                0 => WEBP.to_vec(),
                other => noise(u32::try_from(other).unwrap(), SIDE),
            };
            (format!("images/i_{image}"), bytes)
        })
        .collect();
    let mut entries: Vec<(&str, &[u8])> = vec![("dashboard.json", &whole)];
    entries.extend(
        images
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice())),
    );
    let first = import(&world, &file(&entries), &sales).await;
    let around = Around {
        catalog: Ok(Some(catalog(&super::EVERY))),
        ..Around::default()
    };
    let who = author();
    let given = download(&world, (&who, &around), &first.id, None)
        .await
        .unwrap();
    let held = members(&given.bytes);
    assert_eq!(held.len(), IMAGES + 1);
    let of_images: usize = held[1..].iter().map(|member| member.bytes.len()).sum();
    assert!(
        (15_500_000..=16_000_000).contains(&of_images),
        "{of_images}"
    );
    let second = import(&world, &given.bytes, &sales).await;
    let again = download(&world, (&who, &around), &second.id, None)
        .await
        .unwrap();
    let again = members(&again.bytes);
    let back = String::from_utf8(again[0].bytes.clone()).unwrap();
    let back = back.replace(second.id.as_str(), first.id.as_str());
    assert!(
        back.as_bytes() == held[0].bytes,
        "equal once the identifier is put back"
    );
    assert!(again[1..] == held[1..], "the same images");
}
