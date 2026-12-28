//! Dashboard A and Dashboard B (PRF-2.7, PRF-2.8): each a definition, a document `ceyx.dashboard`,
//! and the questions its default view needs. The planner proves that it plans these same ones.

use serde_json::{Value, json};

use crate::model::{self, ORDER_DATE};
use crate::plan::{HALF_YEAR, Kind, questions};
use crate::question::Question;

/// The version of every contract of Ceyx the definitions hold.
const CONTRACT_VERSION: &str = "1.0.0";

/// A bar chart that needs 3 questions.
const BAR_OF_THREE: Kind = Kind::Bar {
    field: "stores.region",
    parts_of_whole: true,
    compared: true,
};

/// A bar chart that needs 2 questions.
const BAR_OF_TWO: Kind = Kind::Bar {
    field: "sales.channel",
    parts_of_whole: false,
    compared: true,
};

/// A bar chart that needs 1 question.
const BAR_OF_ONE: Kind = Kind::Bar {
    field: "products.category",
    parts_of_whole: false,
    compared: false,
};

/// A pie chart, which needs 2 questions.
const PIE: Kind = Kind::Pie {
    field: "customers.segment",
};

/// The panels of a dashboard, in groups: how many of each kind.
type Groups = &'static [(usize, Kind)];

/// Dashboard A: 4 cards of 3 questions, 4 lines of 2, bars of 3, 3 and 2, and a pie of 2, 30.
const PANELS_OF_A: Groups = &[
    (4, Kind::Kpi),
    (4, Kind::Line),
    (2, BAR_OF_THREE),
    (1, BAR_OF_TWO),
    (1, PIE),
];

/// Dashboard B: 6 cards of 3 questions, 6 lines of 2, 4 bars of 2 and 2 of 1, 3 pies of 2 and 4
/// tables of 1, 50.
const PANELS_OF_B: Groups = &[
    (6, Kind::Kpi),
    (6, Kind::Line),
    (4, BAR_OF_TWO),
    (2, BAR_OF_ONE),
    (3, PIE),
    (
        2,
        Kind::Table {
            fields: ["stores.region", "sales.channel"],
        },
    ),
    (
        2,
        Kind::Table {
            fields: ["stores.city", "customers.segment"],
        },
    ),
];

/// A dashboard of the fixtures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dashboard {
    /// 12 panels and 30 questions (PRF-2.7).
    A,
    /// 25 panels and 50 questions, with 3 filters and cross-filter (PRF-2.8).
    B,
}

/// A panel: its identifier, its kind and the place of its metric.
struct Panel {
    /// The identifier.
    id: String,
    /// The kind.
    kind: Kind,
    /// The place of its metric: one of its own, so that no two questions of a dashboard are one.
    metric: usize,
}

impl Dashboard {
    /// The panels, in the order they are placed.
    fn panels(self) -> Vec<Panel> {
        let groups = match self {
            Self::A => PANELS_OF_A,
            Self::B => PANELS_OF_B,
        };
        groups
            .iter()
            .flat_map(|(count, kind)| std::iter::repeat_n(*kind, *count))
            .enumerate()
            .map(|(place, kind)| Panel {
                id: format!("p_{}_{:02}", type_of(kind), place + 1),
                kind,
                metric: place,
            })
            .collect()
    }

    /// The questions its default view needs.
    #[must_use]
    pub fn questions(self) -> Vec<Question> {
        self.panels()
            .iter()
            .flat_map(|panel| questions(&panel.id, panel.kind, panel.metric))
            .collect()
    }

    /// Its definition, a document `ceyx.dashboard`.
    #[must_use]
    pub fn definition(self) -> Value {
        let panels = self.panels();
        let (id, name) = match self {
            Self::A => ("d_dashboard_a", "Dashboard A"),
            Self::B => ("d_dashboard_b", "Dashboard B"),
        };
        let mut definition = json!({
            "contract": "ceyx.dashboard",
            "contract_version": CONTRACT_VERSION,
            "id": id,
            "name": name,
            "language": "en",
            "design_defaults": 1,
            "structure": [{"tab": "t_sales"}],
            "tabs": [{"id": "t_sales", "name": "Sales", "placements": placements(&panels)}],
            "panels": panels.iter().map(definition_of).collect::<Vec<_>>(),
        });
        if self == Self::B {
            let filters = ["stores.region", "sales.channel", "products.category"];
            definition["filters"] = filters.iter().map(|field| filter(field)).collect();
            definition["interactions"] = json!({"cross_filter_mode": "filter"});
        }
        definition
    }
}

/// The type of a panel of `kind`, as `ceyx.panel` names it.
const fn type_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Kpi => "kpi",
        Kind::Line => "line",
        Kind::Bar { .. } => "bar",
        Kind::Pie { .. } => "pie",
        Kind::Table { .. } => "table",
    }
}

/// The filter of the whole dashboard on the field `reference`, without a value.
fn filter(reference: &str) -> Value {
    json!({
        "id": format!("f_{}", reference.replace('.', "_")),
        "fields": [{"reference": reference}],
        "control": "list",
        "scope": {"level": "dashboard"},
    })
}

/// The columns of the grid of a tab.
const GRID: usize = 24;

/// The places of `panels`: the cards four in a row and 4 rows high, then the others four in a row
/// and 10 rows high, so that the first screen of the reference computer shows the first 8 of
/// Dashboard A.
fn placements(panels: &[Panel]) -> Vec<Value> {
    let cards = panels
        .iter()
        .filter(|panel| panel.kind == Kind::Kpi)
        .count();
    let rows_of_cards = cards.div_ceil(4) * 4;
    panels
        .iter()
        .enumerate()
        .map(|(place, panel)| {
            let (in_row, height, place, above) = if place < cards {
                (4, 4, place, 0)
            } else {
                (4, 10, place - cards, rows_of_cards)
            };
            let width = GRID / in_row;
            json!({
                "panel": panel.id,
                "column": place % in_row * width + 1,
                "columns": width,
                "row": above + place / in_row * height + 1,
                "rows": height,
            })
        })
        .collect()
}

/// The definition of `panel`, a document `ceyx.panel`.
fn definition_of(panel: &Panel) -> Value {
    let value = |place: usize| json!({"metric": {"reference": model::metric_name(place)}});
    let field = |reference: &str| json!([{"field": {"reference": reference}}]);
    let by_month = json!([{"field": {"reference": ORDER_DATE}, "date_level": "month"}]);
    let metric = json!([value(panel.metric)]);
    let compared = json!([{"id": "c_year_before", "kind": "same_period_last_year"}]);
    let mut data = json!({
        "date_range": {"field": {"reference": ORDER_DATE}, "from": HALF_YEAR.0, "to": HALF_YEAR.1},
    });
    match panel.kind {
        Kind::Kpi => {
            data["places"] = json!({"value": metric, "trend_by": by_month});
            data["comparisons"] = compared;
        }
        Kind::Line => {
            data["places"] = json!({"value": metric, "by": by_month});
            data["comparisons"] = compared;
        }
        Kind::Bar {
            field: reference,
            parts_of_whole,
            compared: is_compared,
        } => {
            data["places"] = json!({"value": metric, "by": field(reference)});
            data["parts_of_whole"] = json!(parts_of_whole);
            if is_compared {
                data["comparisons"] = compared;
            }
        }
        Kind::Pie { field: reference } => {
            data["places"] = json!({"value": metric, "by": field(reference)});
        }
        Kind::Table { fields } => {
            data["places"] = json!({
                "columns": fields.map(|reference| json!({"field": {"reference": reference}})),
                "values": [value(panel.metric), value(panel.metric + 1)],
            });
        }
    }
    json!({
        "contract": "ceyx.panel",
        "contract_version": CONTRACT_VERSION,
        "id": panel.id,
        "type": type_of(panel.kind),
        "title": format!("Panel {}", panel.id.replace('_', " ")),
        "data": data,
    })
}
