//! The rank of each row.

use ceyx_contracts::generated::PanelResultElementType as Type;
use ceyx_planner::Calculation;

use super::{asked, column, held, rows, said};
use crate::{Calculate, ExactCalculations};

#[test]
fn con_10_11_a_rank_compares_exact_values_shares_ties_and_skips_the_next() {
    let columns = [column("region", Type::Text), column("sales", Type::Decimal)];
    let rows = rows(&[
        &["North", "20.00"],
        &["North", "30.00"],
        &["South", "20.0"],
        &["South", "-1"],
        &["South", ""],
        &["South", "20.00000000000000000000000000000000001"],
    ]);
    let ranks = |smallest_first, within: &[&str]| {
        let within = within.iter().map(|name| (*name).to_owned()).collect();
        let rank = Calculation::Rank {
            smallest_first,
            within,
        };
        let result = held(&columns, &rows);
        let calculated = ExactCalculations::new().column(&asked("sales", rank), &result);
        let calculated = calculated.unwrap();
        assert_eq!(calculated.of, ["sales_1"]);
        said(&calculated).join(" ")
    };
    assert_eq!(ranks(false, &[]), "3 1 3 5 no_basis 2");
    assert_eq!(ranks(true, &[]), "2 5 2 1 no_basis 4");
    assert_eq!(ranks(false, &["region"]), "2 1 2 3 no_basis 1");
}
