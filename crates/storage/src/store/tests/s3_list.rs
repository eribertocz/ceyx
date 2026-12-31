//! The list of the S3 store and its XML reader (STO-4.8, STO-4.18).

use std::sync::Arc;

use super::code_and_wait;
use super::s3_neighbor::{Neighbor, Script, found, next_pause, plain_rig, status};
use crate::store::{ObjectName, ObjectStore};

/// A page of `ListObjectsV2` that holds `inside` in its root.
pub(super) fn page(inside: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ListBucketResult \
         xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Name>ceyx</Name>{inside}\
         </ListBucketResult>"
    )
    .into_bytes()
}

/// The `Contents` of `key`.
pub(super) fn contents(key: &str) -> String {
    format!("<Contents><Key>{key}</Key></Contents>")
}

/// The texts of `names`.
fn texts(names: &[ObjectName]) -> Vec<&str> {
    names.iter().map(ObjectName::as_str).collect()
}

/// The outcome of `list("x/")` on a neighbor scripted with `scripts`, with the requests read.
async fn list_on(
    scripts: Vec<Script>,
) -> (
    Result<Vec<ObjectName>, (&'static str, Option<u32>)>,
    Neighbor,
) {
    let neighbor = Neighbor::start(scripts).await;
    let rig = plain_rig(&neighbor);
    let listed = rig
        .store
        .list("x/")
        .await
        .map_err(|failure| code_and_wait(&failure));
    (listed, neighbor)
}

#[tokio::test]
async fn sto_4_8_sto_4_18_a_list_reads_every_page_and_keeps_the_names_of_its_prefix() {
    let first = format!(
        "<IsTruncated>true</IsTruncated><NextContinuationToken>t/1=+</NextContinuationToken>{}{}",
        contents("site/x/2"),
        contents("site/x/1")
    );
    let second = format!(
        "<IsTruncated>false</IsTruncated>{}{}{}",
        contents("site/x/3"),
        contents("site/X"),
        contents("other/y")
    );
    let (listed, mut neighbor) = list_on(vec![found(&page(&first)), found(&page(&second))]).await;
    assert_eq!(texts(&listed.unwrap()), ["x/1", "x/2", "x/3"]);
    let requests = neighbor.received();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        (requests[0].method.as_str(), requests[0].path.as_str()),
        ("GET", "/ceyx/")
    );
    assert_eq!(requests[0].query, "list-type=2&prefix=site%2Fx%2F");
    assert_eq!(
        requests[1].query,
        "continuation-token=t%2F1%3D%2B&list-type=2&prefix=site%2Fx%2F"
    );
}

#[tokio::test]
async fn sto_4_18_a_page_outside_the_form_is_unavailable() {
    let end = "<IsTruncated>false</IsTruncated>";
    let nine_levels = format!("{end}<a><b><c><d><e><f><g><h></h></g></f></e></d></c></b></a>");
    let pages = [
        format!("<!DOCTYPE x>{}", String::from_utf8(page(end)).unwrap()).into_bytes(),
        page(&format!("{end}<Contents><Key>site/x/&e;</Key></Contents>")),
        page(&nine_levels),
        page(&format!("{end}<!-- note -->")),
        page(&format!(
            "{end}<Contents><Key><![CDATA[site/x/a]]></Key></Contents>"
        )),
        page("<IsTruncated>true</IsTruncated>"),
        page("<IsTruncated>yes</IsTruncated>"),
        page(""),
        page(&format!("{end}<?pi?>")),
        page(&format!("{end}<Name>a</Other>")),
        b"<Other><IsTruncated>false</IsTruncated></Other>".to_vec(),
    ];
    for body in pages {
        let (listed, _) = list_on(vec![found(&body)]).await;
        assert_eq!(
            listed,
            Err(("CYX_STO_UNAVAILABLE", Some(5))),
            "{}",
            String::from_utf8_lossy(&body)
        );
    }
}

#[tokio::test]
async fn sto_4_18_unknown_elements_are_skipped_and_entities_read() {
    let inside = "<IsTruncated>false</IsTruncated><Contents><Key>site/x/a&#x2F;b</Key>\
                  <ETag>&quot;e&quot;</ETag><Size>3</Size><Owner><ID>o</ID></Owner></Contents>\
                  <Contents><Owner><Key>site/x/no</Key></Owner><Key>site/x/&#99;</Key></Contents>";
    let (listed, _) = list_on(vec![found(&page(inside))]).await;
    assert_eq!(texts(&listed.unwrap()), ["x/a/b", "x/c"]);
}

#[tokio::test]
async fn sto_4_8_a_list_whose_second_page_fails_is_unavailable() {
    let first = format!(
        "<IsTruncated>true</IsTruncated><NextContinuationToken>t</NextContinuationToken>{}",
        contents("site/x/1")
    );
    // The page is asked again twice, whatever the few requests of the store (PRF-5.4, PRF-5.7).
    let pages = vec![found(&page(&first)), status(500), status(500), status(500)];
    let mut neighbor = Neighbor::start(pages).await;
    let mut rig = plain_rig(&neighbor);
    let store = Arc::clone(&rig.store);
    let list = tokio::spawn(async move { store.list("x/").await });
    for _ in 0..2 {
        let pause = next_pause(&mut rig).await;
        rig.clock.advance(pause);
    }
    let failure = list.await.unwrap().err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    assert_eq!(neighbor.received().len(), 4);
}

#[tokio::test]
async fn sto_4_18_a_token_given_again_in_the_same_list_is_unavailable() {
    let truncated = format!(
        "<IsTruncated>true</IsTruncated><NextContinuationToken>t</NextContinuationToken>{}",
        contents("site/x/1")
    );
    let pages = vec![
        found(&page(&truncated)),
        found(&page(&truncated)),
        found(&page(&truncated)),
    ];
    let (listed, mut neighbor) = list_on(pages).await;
    assert_eq!(listed, Err(("CYX_STO_UNAVAILABLE", Some(5))));
    assert_eq!(neighbor.received().len(), 2);
}
