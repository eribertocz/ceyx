//! What holds for any input (ENG-5.6). The cases come from a seed that a failure prints.

use std::fmt::Write as _;

use super::{Call, call, queries, query_at};
use crate::AskPlan;

/// How many cases each property has (ENG-5.6).
const CASES: u64 = 10_000;

/// The numbers of a case, all from its seed (`SplitMix64`).
struct Numbers(u64);

impl Numbers {
    /// The next number, below `end`.
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((mixed ^ (mixed >> 31)) % u64::try_from(end).unwrap()).unwrap()
    }

    /// One of `items`.
    fn one<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// What a hostile value is made of.
const PIECES: [&str; 18] = [
    "'", "''", "\"", "\\", "--", "/*", "*/", ";", "%", "_", "\n", "\t", "\u{0}", " OR ", "1=1",
    "é", "\u{202e}", ")",
];

/// `text` as JSON writes it.
fn json(text: &str) -> String {
    let mut written = String::from("\"");
    for character in text.chars() {
        match character {
            '"' | '\\' => written.extend(['\\', character]),
            control if control < ' ' => {
                write!(written, "\\u{:04x}", u32::from(control)).unwrap();
            }
            other => written.push(other),
        }
    }
    written.push('"');
    written
}

/// The value of the only literal of `text`, read as Menura reads one (E0F-9.3), and the rest of
/// `text` with a mark in its place.
fn literal(text: &str) -> (String, String) {
    let start = text.find('\'').unwrap();
    let mut value = String::new();
    let mut rest = text[start + 1..].char_indices().peekable();
    while let Some((at, character)) = rest.next() {
        if character != '\'' {
            value.push(character);
        } else if rest.next_if(|(_, next)| *next == '\'').is_some() {
            value.push('\'');
        } else {
            let after = &text[start + 1 + at + 1..];
            return (value, format!("{}#{after}", &text[..start]));
        }
    }
    panic!("the literal does not end");
}

/// The text of the only filter of the only query of `plan`.
fn filter_of(plan: &crate::Plan) -> String {
    let crate::PlannedRequest::Query(query) = &plan.queries[0].request else {
        panic!("a query");
    };
    let query = super::member(&query.body, "query").unwrap();
    match &crate::nodes::items(query, "filters")[0] {
        super::Node::Text(text) => text.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn eng_5_6_filter_writer_any_text_stays_one_value_and_changes_nothing_else() {
    let data = r#"{"places":{"value":[{"metric":{"reference":"NET"}}]},"filters":[{"field":{"reference":"STORES.REGION"},"operator":"is","values":["plain"]}]}"#;
    let mut call = call(&[("p1", "kpi", data)]);
    let plain = call.panels.clone();
    for operator in ["is", "contains", "starts_with", "ends_with"] {
        call.panels = plain.replace(r#""is""#, &format!(r#""{operator}""#));
        let expected = literal(&filter_of(&call.plan())).1;
        let of_operator = call.panels.clone();
        for seed in 0..CASES / 4 {
            let mut numbers = Numbers(seed);
            let count = 1 + numbers.below(8);
            let value: String = (0..count).map(|_| *numbers.one(&PIECES)).collect();
            call.panels = of_operator.replace(r#""plain""#, &json(&value));
            let found = literal(&filter_of(&call.plan()));
            assert_eq!(found, (value, expected.clone()), "seed {seed}");
        }
    }
}

/// A dashboard made from the numbers of a case, with its panels and its asks.
fn any_call(numbers: &mut Numbers) -> Call {
    let metrics = ["NET", "COST", "ORDERS", "MARGIN", "RATE", "STOCK"];
    let fields = [
        "STORES.REGION",
        "SALES.CHANNEL",
        "PRODUCTS.NAME",
        "STORES.NAME",
    ];
    let kinds = ["kpi", "bar", "line", "pie", "table"];
    let mut panels = Vec::new();
    for position in 0..=numbers.below(4) {
        let kind = *numbers.one(&kinds);
        let metric = format!(
            r#"{{"metric":{{"reference":"{}"}}}}"#,
            numbers.one(&metrics)
        );
        let field = format!(r#"{{"field":{{"reference":"{}"}}}}"#, numbers.one(&fields));
        let places = match kind {
            "kpi" => format!(r#""value":[{metric}],"ranking_by":[{field}]"#),
            "table" => format!(r#""values":[{metric}],"columns":[{field}]"#),
            _ => format!(r#""value":[{metric}],"by":[{field}]"#),
        };
        let unit = numbers.one(&["day", "week", "month", "quarter", "year"]);
        let count = 1 + numbers.below(40);
        let data = format!(
            r#"{{"places":{{{places}}},"date_range":{{"field":{{"reference":"SALES.DAY"}},"relative":{{"unit":"{unit}","count":{count},"include_current":{}}}}},"comparisons":[{{"id":"c1","kind":"previous_period"}}]}}"#,
            numbers.below(2) == 0
        );
        panels.push((format!("p{position}"), kind, data));
    }
    let panels: Vec<(&str, &str, &str)> = panels
        .iter()
        .map(|(id, kind, data)| (id.as_str(), *kind, data.as_str()))
        .collect();
    let mut call = call(&panels);
    call.now = numbers.one(&[
        "2026-12-31T23:30:00Z",
        "2028-02-29T12:00:00Z",
        "2026-03-29T00:30:00Z",
    ]);
    call.zone = numbers.one(&["UTC", "Europe/Madrid", "America/La_Paz"]);
    call
}

#[test]
fn eng_5_6_planner_the_same_input_gives_the_same_queries_and_none_twice() {
    for seed in 0..CASES {
        let call = any_call(&mut Numbers(seed));
        let documents = call.documents();
        let plan = documents.plan();
        assert_eq!(documents.plan(), plan, "seed {seed}");
        let mut written = queries(&plan);
        let count = written.len();
        written.sort_unstable();
        written.dedup();
        assert_eq!(written.len(), count, "seed {seed}");
        for ask in &plan.asks {
            let AskPlan::Answered { parts, .. } = ask else {
                panic!("seed {seed}: {ask:?}");
            };
            assert!(parts.iter().all(|part| part.query.0 < count), "seed {seed}");
        }
    }
}

#[test]
fn eng_4_1_the_order_of_the_members_of_a_document_changes_no_byte() {
    let one = r#"{"places":{"value":[{"metric":{"reference":"NET"}}]},"filters":[{"field":{"reference":"STORES.REGION"},"operator":"is","values":["x"]}]}"#;
    let other = r#"{"filters":[{"values":["x"],"operator":"is","field":{"reference":"STORES.REGION"}}],"places":{"value":[{"metric":{"reference":"NET"}}]}}"#;
    let of = |data: &str| query_at(&call(&[("p1", "kpi", data)]).plan(), 0);
    assert_eq!(of(one), of(other));
}
