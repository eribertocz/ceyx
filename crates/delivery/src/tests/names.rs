//! The items of a catalog as search reads them (CON-16.5, CON-16.15, DSG-9.4).

use ceyx_index::library::{CatalogItems, SearchQuery};

use super::{catalog_of, item};
use crate::{items_of, named_in};

#[test]
fn con_16_15_con_16_5_a_name_is_the_reference_or_the_label_in_the_search_form() {
    let mut revenue = item("GROSS_REVENUE");
    revenue.label = Some("Facturación".to_owned());
    let catalog = catalog_of(vec![revenue, item("stores.city")]);
    let named = |query: &str| named_in(Some(&catalog), &SearchQuery::new(query).unwrap());
    let only = |reference| CatalogItems::new([(reference, None)]);

    assert_eq!(named("FACTURACION"), only("GROSS_REVENUE"));
    assert_eq!(named("gross_rev"), only("GROSS_REVENUE"));
    assert_eq!(named("city"), only("stores.city"));
    assert_eq!(named("margin"), CatalogItems::default());
    assert_eq!(
        named_in(None, &SearchQuery::new("city").unwrap()),
        CatalogItems::default()
    );
    assert!(items_of(Some(&catalog)).holds("stores.city", None));
    assert_eq!(items_of(None), CatalogItems::default());
}
